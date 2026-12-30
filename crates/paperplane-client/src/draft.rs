use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use paperplane_types::ChatId;
use tokio_util::sync::CancellationToken;

type DraftKey = (ChatId, i64);

struct Watched {
    serial: u64,
    stopped: CancellationToken,
}

#[derive(Default)]
struct Registry {
    watched: HashMap<DraftKey, Watched>,
    watches: u64,
}

#[derive(Default)]
pub(crate) struct Drafts {
    registry: Mutex<Registry>,
}

impl fmt::Debug for Drafts {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Drafts").finish_non_exhaustive()
    }
}

pub struct DraftWatch {
    drafts: Arc<Drafts>,
    key: DraftKey,
    serial: u64,
    stopped: CancellationToken,
}

impl fmt::Debug for DraftWatch {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DraftWatch")
            .field("chat_id", &self.key.0)
            .field("draft_id", &self.key.1)
            .field("stopped", &self.is_stopped())
            .finish_non_exhaustive()
    }
}

impl DraftWatch {
    pub fn draft_id(&self) -> i64 {
        self.key.1
    }

    pub fn is_stopped(&self) -> bool {
        self.stopped.is_cancelled()
    }

    pub async fn stopped(&self) {
        self.stopped.cancelled().await;
    }
}

impl Drafts {
    fn registry(&self) -> MutexGuard<'_, Registry> {
        self.registry.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn watch(self: &Arc<Self>, chat_id: ChatId, draft_id: i64) -> DraftWatch {
        let key = (chat_id, draft_id);
        let stopped = CancellationToken::new();
        let mut registry = self.registry();
        registry.watches += 1;
        let serial = registry.watches;
        registry.watched.insert(
            key,
            Watched {
                serial,
                stopped: stopped.clone(),
            },
        );
        DraftWatch {
            drafts: Arc::clone(self),
            key,
            serial,
            stopped,
        }
    }

    pub(crate) fn stop(&self, chat_id: ChatId, draft_id: i64) -> bool {
        match self.registry().watched.get(&(chat_id, draft_id)) {
            Some(watched) => {
                watched.stopped.cancel();
                true
            }
            None => false,
        }
    }
}

impl Drop for DraftWatch {
    fn drop(&mut self) {
        let mut registry = self.drafts.registry();
        if registry
            .watched
            .get(&self.key)
            .is_some_and(|watched| watched.serial == self.serial)
        {
            registry.watched.remove(&self.key);
        }
    }
}
