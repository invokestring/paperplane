use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use paperplane_client::Bot;
use paperplane_types::{Chat, MaybeInaccessibleMessage, Message, Update, UpdateKind, User};

#[derive(Clone, Default)]
pub struct Extensions {
    values: HashMap<TypeId, Arc<dyn Any + Send + Sync>>,
}

impl Extensions {
    pub fn len(&self) -> usize {
        self.values.len()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    pub fn insert<T: Send + Sync + 'static>(&mut self, value: T) -> Option<Arc<T>> {
        self.values
            .insert(TypeId::of::<T>(), Arc::new(value))
            .map(|value| {
                value
                    .downcast()
                    .expect("type map keys match their stored types")
            })
    }

    pub fn get<T: Send + Sync + 'static>(&self) -> Option<&T> {
        self.values.get(&TypeId::of::<T>()).map(|value| {
            value
                .downcast_ref()
                .expect("type map keys match their stored types")
        })
    }

    pub fn get_arc<T: Send + Sync + 'static>(&self) -> Option<Arc<T>> {
        self.values.get(&TypeId::of::<T>()).cloned().map(|value| {
            value
                .downcast()
                .expect("type map keys match their stored types")
        })
    }

    pub fn remove<T: Send + Sync + 'static>(&mut self) -> Option<Arc<T>> {
        self.values.remove(&TypeId::of::<T>()).map(|value| {
            value
                .downcast()
                .expect("type map keys match their stored types")
        })
    }

    pub fn extend(&mut self, other: Self) {
        self.values.extend(other.values);
    }
}

impl fmt::Debug for Extensions {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Extensions")
            .field("len", &self.len())
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct Context {
    bot: Bot,
    update: Arc<Update>,
    extensions: Extensions,
}

impl Context {
    #[must_use]
    pub fn new(bot: Bot, update: Update) -> Self {
        Self {
            bot,
            update: Arc::new(update),
            extensions: Extensions::default(),
        }
    }

    pub fn bot(&self) -> &Bot {
        &self.bot
    }

    pub fn update(&self) -> &Update {
        &self.update
    }

    pub fn sender(&self) -> Option<&User> {
        crate::generated::user_event(self)
    }

    pub fn chat(&self) -> Option<&Chat> {
        crate::generated::chat_event(self)
    }

    pub fn origin_message(&self) -> Option<&Message> {
        crate::generated::message_event(self).or_else(|| {
            let UpdateKind::CallbackQuery(query) = &self.update.kind else {
                return None;
            };
            match query.message.as_ref()? {
                MaybeInaccessibleMessage::Message(message) => Some(message.as_ref()),
                _ => None,
            }
        })
    }

    pub fn extensions(&self) -> &Extensions {
        &self.extensions
    }

    pub fn extensions_mut(&mut self) -> &mut Extensions {
        &mut self.extensions
    }
}
