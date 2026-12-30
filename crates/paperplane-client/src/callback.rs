use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

#[derive(Default)]
pub(crate) struct CallbackAnswers {
    active: Mutex<Vec<Arc<AnswerState>>>,
}

impl fmt::Debug for CallbackAnswers {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CallbackAnswers")
            .finish_non_exhaustive()
    }
}

struct AnswerState {
    callback_query_id: String,
    answered: AtomicBool,
}

pub struct CallbackAnswerWatch {
    answers: Arc<CallbackAnswers>,
    state: Arc<AnswerState>,
}

impl fmt::Debug for CallbackAnswerWatch {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CallbackAnswerWatch")
            .field("answered", &self.is_answered())
            .finish_non_exhaustive()
    }
}

impl CallbackAnswerWatch {
    pub fn is_answered(&self) -> bool {
        self.state.answered.load(Ordering::Acquire)
    }
}

impl CallbackAnswers {
    pub(crate) fn watch(self: &Arc<Self>, callback_query_id: String) -> CallbackAnswerWatch {
        let state = Arc::new(AnswerState {
            callback_query_id,
            answered: AtomicBool::new(false),
        });
        self.active
            .lock()
            .expect("callback watch state is never accessed by user code while locked")
            .push(Arc::clone(&state));
        CallbackAnswerWatch {
            answers: Arc::clone(self),
            state,
        }
    }

    pub(crate) fn confirm(&self, callback_query_id: &str) {
        for watch in self
            .active
            .lock()
            .expect("callback watch state is never accessed by user code while locked")
            .iter()
        {
            if watch.callback_query_id == callback_query_id {
                watch.answered.store(true, Ordering::Release);
            }
        }
    }
}

impl Drop for CallbackAnswerWatch {
    fn drop(&mut self) {
        self.answers
            .active
            .lock()
            .expect("callback watch state is never accessed by user code while locked")
            .retain(|state| !Arc::ptr_eq(state, &self.state));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dropping_watches_releases_registrations_without_an_unbounded_history() {
        let answers = Arc::new(CallbackAnswers::default());
        let retained = answers.watch("retained".to_owned());
        for id in 0..1_000 {
            let watch = answers.watch(id.to_string());
            let state = Arc::downgrade(&watch.state);
            drop(watch);
            assert!(state.upgrade().is_none());
            assert_eq!(answers.active.lock().unwrap().len(), 1);
        }
        answers.confirm("retained");
        assert!(retained.is_answered());
        drop(retained);
        assert!(answers.active.lock().unwrap().is_empty());
    }
}
