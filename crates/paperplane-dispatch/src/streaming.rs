use std::fmt;
use std::future::{Future, IntoFuture, pending};
use std::pin::{Pin, pin};
use std::time::Duration;

use futures_util::stream::{Stream, StreamExt};
use paperplane_client::{
    Bot, DraftWatch, Error as ClientError, Request, SendMessage, SendRichMessage,
};
use paperplane_types::{
    ChatId, FormattedText, InputRichMessage, Message, MessageEntity, ParseMode, Update, UpdateKind,
};
use tokio::time::{Instant, sleep_until};

use crate::Ctx;

const DEFAULT_INTERVAL: Duration = Duration::from_millis(500);
const MESSAGE_LIMIT: usize = 4096;

pub(crate) const STOPPED_MESSAGE_GENERATION: &str = "stopped_message_generation";

pub(crate) fn stop_watched_draft(bot: &Bot, update: &Update) {
    if let UpdateKind::StoppedMessageGeneration(stopped) = &update.kind {
        let _ = bot.stop_draft(stopped.chat.id, stopped.draft_id);
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum StreamingError {
    #[error("failed to update the message draft: {source}")]
    Draft {
        #[source]
        source: ClientError,
    },
    #[error("failed to send the streamed message: {source}")]
    Message {
        #[source]
        source: ClientError,
    },
}

#[derive(Debug, Clone, Default, PartialEq)]
#[non_exhaustive]
pub struct StreamedAnswer {
    pub text: String,
    pub messages: Vec<Message>,
    pub stopped: bool,
}

#[derive(Debug, Clone)]
enum Format {
    Plain,
    Parsed(ParseMode),
    RichMarkdown,
    RichHtml,
}

impl Format {
    fn rich(&self, text: &str) -> Option<InputRichMessage> {
        match self {
            Self::RichMarkdown => Some(InputRichMessage::new().markdown(text)),
            Self::RichHtml => Some(InputRichMessage::new().html(text)),
            Self::Plain | Self::Parsed(_) => None,
        }
    }

    fn is_rich(&self) -> bool {
        matches!(self, Self::RichMarkdown | Self::RichHtml)
    }
}

#[derive(Debug, Clone)]
struct Target {
    bot: Bot,
    chat_id: ChatId,
    business_connection_id: Option<String>,
    message_thread_id: Option<i64>,
    direct_messages_topic_id: Option<i64>,
    can_stop: bool,
    keep_on_stop: bool,
    format: Format,
}

trait Addressed: Sized {
    fn business_connection(self, id: String) -> Self;

    fn thread(self, id: i64) -> Self;

    fn direct_messages_topic(self, id: i64) -> Self;
}

macro_rules! addressed {
    ($($method:ident),+) => {
        $(
            impl Addressed for Request<$method> {
                fn business_connection(self, id: String) -> Self {
                    self.business_connection_id(id)
                }

                fn thread(self, id: i64) -> Self {
                    self.message_thread_id(id)
                }

                fn direct_messages_topic(self, id: i64) -> Self {
                    self.direct_messages_topic_id(id)
                }
            }
        )+
    };
}

addressed!(SendMessage, SendRichMessage);

fn draft_failed(source: ClientError) -> StreamingError {
    StreamingError::Draft { source }
}

fn message_failed(source: ClientError) -> StreamingError {
    StreamingError::Message { source }
}

impl Target {
    fn address<R: Addressed>(&self, mut request: R) -> R {
        if let Some(id) = self.business_connection_id.clone() {
            request = request.business_connection(id);
        }
        if let Some(id) = self.message_thread_id {
            request = request.thread(id);
        }
        if let Some(id) = self.direct_messages_topic_id {
            request = request.direct_messages_topic(id);
        }
        request
    }

    async fn show(&self, draft_id: i64, text: &str) -> Result<(), StreamingError> {
        match self.format.rich(text) {
            Some(rich) => self.show_rich(draft_id, rich).await,
            None => self.show_text(draft_id, text).await,
        }
    }

    async fn show_text(&self, draft_id: i64, text: &str) -> Result<(), StreamingError> {
        let mut request = self
            .bot
            .send_message_draft(self.chat_id, draft_id)
            .text(text);
        request = match &self.format {
            Format::Parsed(parse_mode) => request.parse_mode(parse_mode.clone()),
            _ => request.entities(Vec::<MessageEntity>::new()),
        };
        if let Some(thread) = self.message_thread_id {
            request = request.message_thread_id(thread);
        }
        if self.can_stop {
            request = request.can_stop(true);
        }
        if self.keep_on_stop {
            request = request.keep_on_stop(true);
        }
        request.await.map(drop).map_err(draft_failed)
    }

    async fn show_rich(&self, draft_id: i64, rich: InputRichMessage) -> Result<(), StreamingError> {
        let mut request = self
            .bot
            .send_rich_message_draft(self.chat_id, draft_id, rich);
        if let Some(thread) = self.message_thread_id {
            request = request.message_thread_id(thread);
        }
        if self.can_stop {
            request = request.can_stop(true);
        }
        if self.keep_on_stop {
            request = request.keep_on_stop(true);
        }
        request.await.map(drop).map_err(draft_failed)
    }

    async fn send(&self, text: &str) -> Result<Message, StreamingError> {
        if let Some(rich) = self.format.rich(text) {
            let request = self.bot.send_rich_message(self.chat_id, rich);
            return self.address(request).await.map_err(message_failed);
        }
        let request = match &self.format {
            Format::Parsed(parse_mode) => self
                .bot
                .send_message(self.chat_id, text)
                .parse_mode(parse_mode.clone()),
            _ => self.bot.send_message(
                self.chat_id,
                FormattedText::with_entities(text, Vec::<MessageEntity>::new()),
            ),
        };
        self.address(request).await.map_err(message_failed)
    }

    fn overflow(&self, text: &str) -> Option<usize> {
        if self.format.is_rich() {
            return None;
        }
        overflow(text)
    }
}

struct Draft {
    watch: DraftWatch,
    text: String,
    shown_at: Option<Instant>,
    shown: bool,
}

impl Draft {
    fn open(target: &Target, text: String) -> Self {
        let draft_id = fastrand::i64(1..=i64::MAX);
        Self {
            watch: target.bot.watch_draft(target.chat_id, draft_id),
            shown: text.is_empty(),
            text,
            shown_at: None,
        }
    }

    async fn show(&mut self, target: &Target) -> Result<(), StreamingError> {
        target.show(self.watch.draft_id(), &self.text).await?;
        self.shown_at = Some(Instant::now());
        self.shown = true;
        Ok(())
    }

    async fn due(&self, interval: Duration) {
        if self.shown {
            return pending().await;
        }
        if let Some(shown_at) = self.shown_at {
            sleep_until(shown_at + interval).await;
        }
    }
}

fn overflow(text: &str) -> Option<usize> {
    let mut units = 0;
    for (index, character) in text.char_indices() {
        units += character.len_utf16();
        if units > MESSAGE_LIMIT {
            return Some(index);
        }
    }
    None
}

#[must_use = "a streaming answer does nothing until awaited"]
pub struct StreamingAnswer<S> {
    target: Target,
    stream: S,
    interval: Duration,
}

impl<S> fmt::Debug for StreamingAnswer<S> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StreamingAnswer")
            .field("target", &self.target)
            .field("interval", &self.interval)
            .finish_non_exhaustive()
    }
}

impl<S> StreamingAnswer<S> {
    #[must_use = "use the returned streaming answer to apply this configuration"]
    pub fn can_stop(mut self, can_stop: impl Into<bool>) -> Self {
        self.target.can_stop = can_stop.into();
        self
    }

    #[must_use = "use the returned streaming answer to apply this configuration"]
    pub fn keep_on_stop(mut self, keep_on_stop: impl Into<bool>) -> Self {
        self.target.keep_on_stop = keep_on_stop.into();
        self
    }

    #[must_use = "use the returned streaming answer to apply this configuration"]
    pub fn interval(mut self, interval: impl Into<Duration>) -> Self {
        self.interval = interval.into();
        self
    }

    #[must_use = "use the returned streaming answer to apply this configuration"]
    pub fn parse_mode(mut self, parse_mode: impl Into<ParseMode>) -> Self {
        self.target.format = Format::Parsed(parse_mode.into());
        self
    }

    #[must_use = "use the returned streaming answer to apply this configuration"]
    pub fn rich_markdown(mut self) -> Self {
        self.target.format = Format::RichMarkdown;
        self
    }

    #[must_use = "use the returned streaming answer to apply this configuration"]
    pub fn rich_html(mut self) -> Self {
        self.target.format = Format::RichHtml;
        self
    }
}

impl<S: Stream<Item = String> + Send> StreamingAnswer<S> {
    async fn run(self) -> Result<StreamedAnswer, StreamingError> {
        let Self {
            target,
            stream,
            interval,
        } = self;
        let mut stream = pin!(stream);
        let mut answer = StreamedAnswer::default();
        let mut draft = Draft::open(&target, String::new());
        if !target.format.is_rich() {
            draft.show(&target).await?;
        }
        loop {
            tokio::select! {
                biased;
                () = draft.watch.stopped() => {
                    answer.stopped = true;
                    break;
                }
                chunk = stream.next() => {
                    let Some(chunk) = chunk else { break };
                    answer.text.push_str(&chunk);
                    draft.text.push_str(&chunk);
                    draft.shown = false;
                    while let Some(end) = target.overflow(&draft.text) {
                        let rest = draft.text.split_off(end);
                        answer.messages.push(target.send(&draft.text).await?);
                        draft = Draft::open(&target, rest);
                    }
                }
                () = draft.due(interval) => draft.show(&target).await?,
            }
        }
        let finished = !answer.stopped || target.keep_on_stop;
        if finished && !draft.text.is_empty() {
            answer.messages.push(target.send(&draft.text).await?);
        }
        Ok(answer)
    }
}

impl<S: Stream<Item = String> + Send + 'static> IntoFuture for StreamingAnswer<S> {
    type Output = Result<StreamedAnswer, StreamingError>;
    type IntoFuture = Pin<Box<dyn Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.run())
    }
}

impl Ctx<Message> {
    pub fn answer_streaming<S: Stream<Item = String> + Send + 'static>(
        &self,
        stream: S,
    ) -> StreamingAnswer<S> {
        StreamingAnswer {
            target: Target {
                bot: self.bot().clone(),
                chat_id: self.chat.id,
                business_connection_id: self.business_connection_id.clone(),
                message_thread_id: self.message_thread_id,
                direct_messages_topic_id: self
                    .direct_messages_topic
                    .as_ref()
                    .map(|topic| topic.topic_id),
                can_stop: false,
                keep_on_stop: false,
                format: Format::Plain,
            },
            stream,
            interval: DEFAULT_INTERVAL,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_limit_counts_utf16_units_and_never_splits_a_character() {
        assert_eq!(overflow(&"я".repeat(MESSAGE_LIMIT)), None);
        assert_eq!(
            overflow(&"я".repeat(MESSAGE_LIMIT + 1)),
            Some(2 * MESSAGE_LIMIT)
        );
        let emoji = "😀".repeat(MESSAGE_LIMIT / 2);
        assert_eq!(overflow(&emoji), None);
        let longer = format!("{emoji}😀");
        assert_eq!(overflow(&longer), Some(emoji.len()));
        let odd = format!("a{emoji}");
        assert_eq!(overflow(&odd), Some(odd.len() - "😀".len()));
    }
}
