use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use serde::Serialize;
use sysinfo::{Pid, Process, ProcessRefreshKind, ProcessesToUpdate, System};

const SAMPLE_INTERVAL: Duration = Duration::from_millis(100);
const MEBIBYTE: u64 = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct MemoryProfile {
    pub idle_mib: u64,
    pub peak_mib: u64,
    pub final_mib: u64,
    pub samples: u64,
}

fn resident(system: &mut System, pid: Pid) -> Option<u64> {
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing().with_memory(),
    );
    system.process(pid).map(Process::memory)
}

#[derive(Debug)]
pub struct Sampler {
    stop: Arc<AtomicBool>,
    thread: std::thread::JoinHandle<Option<MemoryProfile>>,
}

impl Sampler {
    pub fn start(pid: u32) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = Arc::clone(&stop);
        let thread = std::thread::spawn(move || sample(Pid::from_u32(pid), &stopping));
        Self { stop, thread }
    }

    pub fn finish(self) -> Option<MemoryProfile> {
        self.stop.store(true, Ordering::Release);
        self.thread.join().ok().flatten()
    }
}

fn sample(pid: Pid, stop: &AtomicBool) -> Option<MemoryProfile> {
    let mut system = System::new();
    let idle = resident(&mut system, pid)?;
    let mut profile = MemoryProfile {
        idle_mib: idle / MEBIBYTE,
        peak_mib: idle / MEBIBYTE,
        final_mib: idle / MEBIBYTE,
        samples: 1,
    };
    while !stop.load(Ordering::Acquire) {
        std::thread::sleep(SAMPLE_INTERVAL);
        let Some(bytes) = resident(&mut system, pid) else {
            break;
        };
        profile.peak_mib = profile.peak_mib.max(bytes / MEBIBYTE);
        profile.final_mib = bytes / MEBIBYTE;
        profile.samples += 1;
    }
    Some(profile)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_running_process_has_a_resident_size_that_never_exceeds_its_peak() {
        let sampler = Sampler::start(std::process::id());
        std::thread::sleep(SAMPLE_INTERVAL * 3);
        let profile = sampler.finish().unwrap();
        assert!(profile.samples >= 2, "{profile:?}");
        assert!(profile.peak_mib >= profile.idle_mib);
        assert!(profile.peak_mib >= profile.final_mib);
        assert!(profile.peak_mib > 0);
    }

    #[test]
    fn a_process_that_does_not_exist_has_no_profile() {
        let sampler = Sampler::start(u32::MAX);
        assert_eq!(sampler.finish(), None);
    }
}
