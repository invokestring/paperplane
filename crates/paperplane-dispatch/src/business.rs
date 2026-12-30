use std::collections::HashMap;
use std::sync::{Arc, PoisonError, RwLock};

use paperplane_client::{Bot, DeleteBusinessMessages, Error, ReadBusinessMessage, Request};
use paperplane_types::{
    BusinessBotRights, BusinessConnection, Message, Update, UpdateKind, User, UserId,
};

use crate::filters::any;
use crate::{
    Context, Extension, Extensions, FromContext, HandlerResult, Middleware, Next, Rejection,
    Router, Skip,
};

type ConnectionKey = (UserId, String);

#[derive(Debug, Clone, Default)]
pub struct BusinessConnections {
    known: Arc<RwLock<HashMap<ConnectionKey, BusinessConnection>>>,
}

impl BusinessConnections {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, bot_id: UserId, connection_id: &str) -> Option<BusinessConnection> {
        self.known
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&(bot_id, connection_id.to_owned()))
            .cloned()
    }

    fn remember(&self, bot_id: UserId, connection: BusinessConnection) {
        self.known
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert((bot_id, connection.id.clone()), connection);
    }

    async fn resolve(&self, bot: &Bot, connection_id: &str) -> Result<BusinessConnection, Error> {
        if let Some(known) = self.get(bot.id(), connection_id) {
            return Ok(known);
        }
        let connection = bot.get_business_connection(connection_id).await?;
        self.remember(bot.id(), connection.clone());
        Ok(connection)
    }
}

struct RememberConnections(BusinessConnections);

impl Middleware for RememberConnections {
    async fn handle(&self, context: Context, next: Next) -> HandlerResult {
        if let UpdateKind::BusinessConnection(connection) = &context.update().kind {
            self.0
                .remember(context.bot().id(), connection.as_ref().clone());
        }
        next.run(context).await
    }
}

async fn pass() -> HandlerResult {
    Err(Skip.into())
}

impl Extension for BusinessConnections {
    fn register(self, router: Router, data: &mut Extensions) -> Router {
        data.insert(self.clone());
        router
            .layer(RememberConnections(self))
            .business_connection(any(), pass)
    }
}

fn connection_id(update: &Update) -> Option<&str> {
    match &update.kind {
        UpdateKind::BusinessMessage(message) | UpdateKind::EditedBusinessMessage(message) => {
            message.business_connection_id.as_deref()
        }
        UpdateKind::DeletedBusinessMessages(deleted) => Some(&deleted.business_connection_id),
        UpdateKind::BusinessConnection(connection) => Some(&connection.id),
        _ => None,
    }
}

#[derive(Debug, Clone)]
pub struct Business {
    bot: Bot,
    connection: BusinessConnection,
}

impl Business {
    pub fn id(&self) -> &str {
        &self.connection.id
    }

    pub fn connection(&self) -> &BusinessConnection {
        &self.connection
    }

    pub fn owner(&self) -> &User {
        &self.connection.user
    }

    pub fn is_owner(&self, user: Option<&User>) -> bool {
        user.is_some_and(|user| user.id == self.connection.user.id)
    }

    pub fn can(&self, right: impl FnOnce(&BusinessBotRights) -> bool) -> bool {
        self.connection.is_enabled && self.connection.rights.as_ref().is_some_and(right)
    }

    pub fn read(&self, message: &Message) -> Request<ReadBusinessMessage> {
        self.bot
            .read_business_message(self.id(), message.chat.id, message.message_id)
    }

    pub fn delete(
        &self,
        message_ids: impl IntoIterator<Item = impl Into<i64>>,
    ) -> Request<DeleteBusinessMessages> {
        self.bot.delete_business_messages(self.id(), message_ids)
    }
}

async fn lookup(context: &Context, connection_id: &str) -> Result<BusinessConnection, Error> {
    if let UpdateKind::BusinessConnection(connection) = &context.update().kind {
        return Ok(connection.as_ref().clone());
    }
    let bot = context.bot();
    match context.extensions().get::<BusinessConnections>() {
        Some(connections) => connections.resolve(bot, connection_id).await,
        None => bot.get_business_connection(connection_id).await,
    }
}

impl FromContext for Business {
    async fn from_context(context: &Context) -> Result<Self, Rejection> {
        let connection_id = connection_id(context.update()).ok_or(Rejection::MissingField {
            field: "business_connection_id",
        })?;
        let connection =
            lookup(context, connection_id)
                .await
                .map_err(|source| Rejection::Invalid {
                    extractor: "Business",
                    source: Box::new(source),
                })?;
        Ok(Self {
            bot: context.bot().clone(),
            connection,
        })
    }
}
