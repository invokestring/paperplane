use paperplane_types::UpdateKind;

use crate::{Context, HandlerError, HandlerResult, Middleware, Next};

#[derive(Debug, Clone, Copy, Default)]
pub struct CallbackAnswerMiddleware;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CallbackAnswerError {
    #[error("callback auto-answer failed: {source}")]
    Request {
        handler: Option<HandlerError>,
        #[source]
        source: paperplane_client::Error,
    },
    #[error("callback auto-answer was not confirmed")]
    NotConfirmed { handler: Option<HandlerError> },
}

impl Middleware for CallbackAnswerMiddleware {
    async fn handle(&self, context: Context, next: Next) -> HandlerResult {
        let UpdateKind::CallbackQuery(query) = &context.update().kind else {
            return next.run(context).await;
        };
        let bot = context.bot().clone();
        let callback_query_id = query.id.clone();
        let watch = bot.watch_callback_answer(callback_query_id.clone());
        let result = next.run(context).await;
        if watch.is_answered() {
            return result;
        }
        match bot.answer_callback_query(callback_query_id).await {
            Ok(true) => result,
            Ok(false) => Err(CallbackAnswerError::NotConfirmed {
                handler: result.err(),
            }
            .into()),
            Err(source) => Err(CallbackAnswerError::Request {
                handler: result.err(),
                source,
            }
            .into()),
        }
    }
}
