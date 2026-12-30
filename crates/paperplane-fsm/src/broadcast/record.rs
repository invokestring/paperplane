use std::collections::BTreeSet;

use paperplane_types::ChatId;
use serde::{Deserialize, Serialize};

use super::BroadcastReport;

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Fingerprint {
    count: usize,
    hash: u64,
}

impl Fingerprint {
    pub(super) fn of(recipients: &[ChatId]) -> Self {
        let hash = recipients
            .iter()
            .flat_map(|chat| chat.0.to_le_bytes())
            .fold(FNV_OFFSET, |hash, byte| {
                (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME)
            });
        Self {
            count: recipients.len(),
            hash,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Record {
    recipients: Fingerprint,
    next: usize,
    ahead: BTreeSet<usize>,
    report: BroadcastReport,
    finished: bool,
}

impl Record {
    pub(super) fn new(recipients: Fingerprint) -> Self {
        Self {
            recipients,
            next: 0,
            ahead: BTreeSet::new(),
            report: BroadcastReport::default(),
            finished: false,
        }
    }

    pub(super) fn fingerprint(&self) -> Fingerprint {
        self.recipients
    }

    pub(super) fn is_finished(&self) -> bool {
        self.finished
    }

    pub(super) fn cursor(&self) -> usize {
        self.next
    }

    pub(super) fn take_next(&self, cursor: &mut usize, total: usize) -> Option<usize> {
        while *cursor < total && self.ahead.contains(cursor) {
            *cursor += 1;
        }
        (*cursor < total).then(|| {
            *cursor += 1;
            *cursor - 1
        })
    }

    pub(super) fn complete(&mut self, index: usize, outcome: impl FnOnce(&mut BroadcastReport)) {
        outcome(&mut self.report);
        if index != self.next {
            self.ahead.insert(index);
            return;
        }
        self.next += 1;
        while self.ahead.remove(&self.next) {
            self.next += 1;
        }
    }

    pub(super) fn finish(&mut self) {
        self.finished = true;
    }

    pub(super) fn into_report(self) -> BroadcastReport {
        self.report
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn issued(record: &Record, cursor: &mut usize, total: usize) -> Vec<usize> {
        std::iter::from_fn(|| record.take_next(cursor, total)).collect()
    }

    #[test]
    fn completions_out_of_order_advance_the_watermark_only_when_the_gap_closes() {
        let mut record = Record::new(Fingerprint::of(&[]));
        record.complete(2, |_| {});
        record.complete(0, |_| {});
        assert_eq!(record.next, 1);
        assert_eq!(record.ahead, BTreeSet::from([2]));
        record.complete(1, |_| {});
        assert_eq!(record.next, 3);
        assert!(record.ahead.is_empty());
    }

    #[test]
    fn a_resumed_record_skips_recipients_finished_ahead_of_the_watermark() {
        let mut record = Record::new(Fingerprint::of(&[]));
        record.complete(0, |_| {});
        record.complete(2, |_| {});
        record.complete(4, |_| {});
        let mut cursor = record.cursor();
        assert_eq!(issued(&record, &mut cursor, 6), [1, 3, 5]);
        assert_eq!(record.take_next(&mut cursor, 6), None);
    }

    #[test]
    fn the_fingerprint_depends_on_every_recipient_and_their_order() {
        let base = Fingerprint::of(&[ChatId(1), ChatId(2)]);
        assert_eq!(base, Fingerprint::of(&[ChatId(1), ChatId(2)]));
        for other in [
            vec![ChatId(2), ChatId(1)],
            vec![ChatId(1)],
            vec![ChatId(1), ChatId(3)],
            vec![ChatId(1), ChatId(2), ChatId(2)],
        ] {
            assert_ne!(base, Fingerprint::of(&other), "{other:?}");
        }
        assert_eq!(
            Fingerprint::of(&[ChatId(1)]),
            Fingerprint {
                count: 1,
                hash: 0x89cd_3129_1d2a_efa4
            }
        );
    }
}
