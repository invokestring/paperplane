use std::time::Duration;

use futures_util::stream::{self, Stream, StreamExt};
use paperplane::prelude::*;

const WORD_DELAY: Duration = Duration::from_millis(150);

struct Llm {
    word_delay: Duration,
}

impl Llm {
    fn stream(&self, question: String) -> impl Stream<Item = String> + Send + 'static + use<> {
        let delay = self.word_delay;
        let mut answer = question;
        answer.insert_str(0, "Вы спросили: «");
        answer.push_str("». Вот развёрнутый ответ по словам.");
        let words: Vec<String> = answer.split_inclusive(' ').map(str::to_owned).collect();
        stream::iter(words).then(move |word| async move {
            tokio::time::sleep(delay).await;
            word
        })
    }
}

pub fn router() -> Router {
    Router::new()
        .message(text(), ask)
        .stopped_message_generation(any(), stop)
}

async fn ask(msg: Ctx<Message>, Text(question): Text, llm: Data<Llm>) -> HandlerResult {
    msg.answer_streaming(llm.stream(question))
        .can_stop(true)
        .await?;
    Ok(())
}

async fn stop(stopped: Ctx<MessageGenerationStopped>) -> HandlerResult {
    tracing::info!(
        chat_id = stopped.chat.id.0,
        "generation stopped by the user"
    );
    Ok(())
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    Dispatcher::new(router())
        .data(Llm {
            word_delay: WORD_DELAY,
        })
        .run_polling(Bot::from_env()?)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use paperplane::client::{SendMessage, SendMessageDraft};
    use paperplane_test::{MockResponse, MockTransport, fake};
    use serde_json::json;

    #[tokio::test(start_paused = true)]
    async fn the_answer_is_drafted_while_it_streams_and_then_sent_whole() {
        let drafts = (0..3).map(|_| MockResponse::ok::<SendMessageDraft>(&true).unwrap());
        let sent = MockResponse::ok::<SendMessage>(&fake::message().build()).unwrap();
        let transport = MockTransport::new(drafts.chain([sent]));
        let bot =
            Bot::with_transport("42:stream-secret".parse().unwrap(), transport.clone()).build();
        let update: Update = serde_json::from_value(json!({
            "update_id": 1,
            "message": {
                "message_id": 1,
                "date": 1,
                "chat": {"id": 7, "type": "private"},
                "text": "почему небо синее"
            }
        }))
        .unwrap();
        Dispatcher::new(router())
            .data(Llm {
                word_delay: WORD_DELAY,
            })
            .feed(bot, update)
            .await
            .unwrap();
        let journal = transport.journal();
        let placeholder = journal.expect::<SendMessageDraft>();
        assert_eq!(placeholder.text.as_deref(), Some(""));
        assert_eq!(placeholder.can_stop, Some(true));
        let first = journal.expect::<SendMessageDraft>();
        let second = journal.expect::<SendMessageDraft>();
        assert_eq!(first.draft_id, placeholder.draft_id);
        assert!(
            second
                .text
                .unwrap()
                .starts_with(first.text.as_deref().unwrap())
        );
        assert_eq!(
            journal.expect::<SendMessage>().text,
            "Вы спросили: «почему небо синее». Вот развёрнутый ответ по словам."
        );
        transport.assert_finished();
    }
}

#[cfg(test)]
mod dialogs {
    use super::*;
    use paperplane::client::SendMessageDraft;
    use paperplane_test::prelude::*;

    #[tokio::test(start_paused = true)]
    async fn the_answer_is_drafted_and_then_arrives_as_one_message() {
        let llm = Llm {
            word_delay: WORD_DELAY,
        };
        let bot = TestBot::new(router()).data(llm);
        let mut chat = bot.private_chat(fake::user());

        chat.send("почему небо синее").await;
        let placeholder = chat.expect::<SendMessageDraft>();
        assert_eq!(placeholder.text.as_deref(), Some(""));
        chat.expect_message()
            .text("Вы спросили: «почему небо синее». Вот развёрнутый ответ по словам.");
    }
}
