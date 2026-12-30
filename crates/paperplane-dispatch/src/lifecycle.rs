use std::future::Future;

use paperplane_client::Bot;

use crate::{Extensions, FromContext, Rejection};

#[derive(Debug, Clone)]
pub struct LifecycleContext {
    bot: Bot,
    extensions: Extensions,
}

impl LifecycleContext {
    #[must_use]
    pub fn new(bot: Bot) -> Self {
        Self {
            bot,
            extensions: Extensions::default(),
        }
    }

    pub fn bot(&self) -> &Bot {
        &self.bot
    }

    pub fn extensions(&self) -> &Extensions {
        &self.extensions
    }

    pub fn extensions_mut(&mut self) -> &mut Extensions {
        &mut self.extensions
    }
}

impl FromContext<LifecycleContext> for LifecycleContext {
    fn from_context(context: &Self) -> impl Future<Output = Result<Self, Rejection>> + Send {
        std::future::ready(Ok(context.clone()))
    }
}
