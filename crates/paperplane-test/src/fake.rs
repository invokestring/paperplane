use std::ops::{Deref, DerefMut};

use paperplane_types::{Update, UpdateKind};
use serde::de::DeserializeOwned;

pub use crate::generated::fake::*;

#[derive(Debug, Clone)]
pub struct Fake<T, K = ()> {
    pub(crate) inner: Box<T>,
    make_update: K,
}

pub type Event<T> = Fake<T, fn(Box<T>) -> UpdateKind>;

impl<T> Fake<T> {
    #[must_use]
    pub fn new(value: T) -> Self {
        Self {
            inner: Box::new(value),
            make_update: (),
        }
    }
}

impl<T, K> Fake<T, K> {
    pub fn build(self) -> T {
        *self.inner
    }

    pub fn boxed(self) -> Box<T> {
        self.inner
    }
}

impl<T> Event<T> {
    pub fn update(self, update_id: impl Into<i64>) -> Update {
        Update::new(update_id, (self.make_update)(self.inner))
    }
}

impl<T, K> Deref for Fake<T, K> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl<T, K> DerefMut for Fake<T, K> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.inner
    }
}

pub(crate) fn from_json<T: DeserializeOwned, K>(source: &str, make_update: K) -> Fake<T, K> {
    Fake {
        inner: serde_json::from_str(source).expect(
            "generated factory fixture matches its Bot API type and is verified by codegen and runtime tests",
        ),
        make_update,
    }
}
