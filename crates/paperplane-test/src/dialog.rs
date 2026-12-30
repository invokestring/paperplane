mod expectation;
mod markup;
mod outgoing;
mod transcript;

use futures_util::future::join_all;
use paperplane_client::Method;
use paperplane_dispatch::RouteOutcome;
use paperplane_types::{
    Chat, ChatId, ChatType, Message, MessageEntity, MessageEntityType, PhotoSize, Update,
    UpdateKind, User,
};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

pub use self::expectation::{ExpectedCallbackAnswer, ExpectedMessage};
use self::markup::inline_buttons;
pub(crate) use self::outgoing::Outgoing;
pub(crate) use self::transcript::{Incoming, render};
use crate::TestBot;
use crate::fake::{self, Fake};

const DATE: i64 = 1_700_000_000;

fn command_entity(text: &str) -> Option<MessageEntity> {
    let command = text
        .split_whitespace()
        .next()
        .filter(|word| text.starts_with('/') && word.len() > 1)?;
    let length = i64::try_from(command.encode_utf16().count()).ok()?;
    Some(MessageEntity::new(MessageEntityType::BotCommand, 0, length))
}

fn photo(number: u32) -> PhotoSize {
    serde_json::from_value(json!({
        "file_id": format!("photo-{number}"),
        "file_unique_id": format!("unique-photo-{number}"),
        "width": 1280,
        "height": 720,
    }))
    .expect("the built-in photo carries every required field of a Bot API photo size")
}

fn public_chat(id: ChatId, kind: ChatType, title: &str) -> Chat {
    fake::chat().id(id).kind(kind).title(title).build()
}

impl TestBot {
    pub fn private_chat(&self, user: impl Into<User>) -> Dialog<'_> {
        let user = user.into();
        let mut chat = fake::chat()
            .id(ChatId(user.id.0))
            .kind(ChatType::Private)
            .first_name(&user.first_name)
            .build();
        chat.last_name.clone_from(&user.last_name);
        chat.username.clone_from(&user.username);
        Dialog::open(self, chat, Some(user))
    }

    pub fn group(&self, user: impl Into<User>) -> Dialog<'_> {
        let id = self.telegram().allocate_chat_id();
        let chat = public_chat(id, ChatType::Supergroup, "Test Group");
        Dialog::open(self, chat, Some(user.into()))
    }

    pub fn channel(&self) -> Dialog<'_> {
        let id = self.telegram().allocate_chat_id();
        let chat = public_chat(id, ChatType::Channel, "Test Channel");
        Dialog::open(self, chat, None)
    }
}

#[derive(Debug)]
pub struct Dialog<'a> {
    bot: &'a TestBot,
    chat: Chat,
    user: Option<User>,
    turn: usize,
    last_sent: Option<i64>,
    last_click: Option<String>,
    clicks: u32,
    photos: u32,
    albums: u32,
}

impl<'a> Dialog<'a> {
    fn open(bot: &'a TestBot, chat: Chat, user: Option<User>) -> Self {
        bot.telegram().admit(&chat);
        Self {
            bot,
            chat,
            user,
            turn: bot.request_count(),
            last_sent: None,
            last_click: None,
            clicks: 0,
            photos: 0,
            albums: 0,
        }
    }

    pub fn chat(&self) -> &Chat {
        &self.chat
    }

    pub fn user(&self) -> Option<&User> {
        self.user.as_ref()
    }

    #[must_use]
    pub fn with_user(&self, user: impl Into<User>) -> Dialog<'a> {
        Dialog::open(self.bot, self.chat.clone(), Some(user.into()))
    }

    pub async fn send(&mut self, text: impl Into<String>) -> RouteOutcome {
        let text = text.into();
        let message = fake::message().entities(command_entity(&text)).text(text);
        self.send_message(message).await
    }

    pub async fn send_photo(&mut self) -> RouteOutcome {
        let photo = self.next_photo();
        self.send_message(photo).await
    }

    pub async fn send_message<K>(&mut self, message: Fake<Message, K>) -> RouteOutcome {
        let update = self.incoming(message);
        self.act(update).await
    }

    pub async fn send_photos(&mut self, count: usize) -> Vec<RouteOutcome> {
        let photos: Vec<_> = (0..count).map(|_| self.next_photo()).collect();
        self.send_album(photos).await
    }

    pub async fn send_album<K>(
        &mut self,
        parts: impl IntoIterator<Item = Fake<Message, K>>,
    ) -> Vec<RouteOutcome> {
        self.albums += 1;
        let sender = self.user.as_ref().map_or(0, |user| user.id.0);
        let media_group_id = format!("album-{}-{sender}-{}", self.chat.id.0, self.albums);
        let updates: Vec<Update> = parts
            .into_iter()
            .map(|part| self.incoming(part.media_group_id(media_group_id.clone())))
            .collect();
        self.turn = self.bot.request_count();
        join_all(updates.into_iter().map(|update| self.bot.deliver(update))).await
    }

    pub async fn click(&mut self, text: impl AsRef<str>) -> RouteOutcome {
        let update = self.callback_update(text.as_ref());
        self.act(update).await
    }

    fn callback_update(&mut self, text: &str) -> Update {
        let Some(user) = self.user.clone() else {
            panic!(
                "this channel dialog has no user to click buttons; pick one with Dialog::with_user"
            );
        };
        let (message, data) = self.pressed(text);
        self.clicks += 1;
        let id = format!("callback-{}-{}-{}", self.chat.id.0, user.id.0, self.clicks);
        let query = fake::callback_query().id(id.clone()).from(user).data(data);
        let query = if let Some(inline) = self.bot.telegram().inline_message_id(&message) {
            query.inline_message_id(inline)
        } else {
            query.message(message)
        };
        self.last_click = Some(id);
        query.update(self.bot.next_update_id())
    }

    #[track_caller]
    pub fn expect_message(&self) -> ExpectedMessage {
        let request = self.claim("a new message", |request| {
            request.creates_message() && self.addressed_here(request)
        });
        ExpectedMessage::new(request, self.last_sent)
    }

    #[track_caller]
    pub fn expect_edit(&self) -> ExpectedMessage {
        let request = self.claim("a message edit", |request| {
            request.edits_message() && self.addressed_here(request)
        });
        ExpectedMessage::new(request, self.last_sent)
    }

    #[track_caller]
    pub fn expect_callback_answer(&self) -> ExpectedCallbackAnswer {
        let Some(clicked) = self.last_click.as_deref() else {
            panic!("no button was clicked in this dialog, so there is no callback to answer");
        };
        let request = self.claim("an answer to the clicked button", |request| {
            request.method() == "answerCallbackQuery"
                && request.text("callback_query_id") == Some(clicked)
        });
        ExpectedCallbackAnswer::new(request)
    }

    #[track_caller]
    pub fn expect<M: Method + DeserializeOwned>(&self) -> M {
        let request = self.claim(M::NAME, |request| request.method() == M::NAME);
        match request.request.payload::<M>() {
            Ok(payload) => payload,
            Err(error) => panic!("{error}"),
        }
    }

    #[track_caller]
    pub fn expect_no_more_requests(&self) {
        let unchecked = self.unchecked_methods();
        assert!(
            unchecked.is_empty(),
            "expected no more requests after the last action in chat {}, but the bot also made: {unchecked:?}",
            self.chat.id.0
        );
    }

    fn addressed<K>(&self, message: Fake<Message, K>, message_id: i64) -> Message {
        let message = message
            .message_id(message_id)
            .date(DATE)
            .chat(self.chat.clone());
        let Some(user) = self.user.clone() else {
            let mut post = message.sender_chat(self.chat.clone());
            post.from = None;
            return post.build();
        };
        message.from(user).build()
    }

    fn next_photo(&mut self) -> Fake<Message, fn(Box<Message>) -> UpdateKind> {
        self.photos += 1;
        fake::message().photo([photo(self.photos)])
    }

    fn incoming<K>(&mut self, message: Fake<Message, K>) -> Update {
        let message = self.bot.telegram().receive(self.chat.id, |message_id| {
            self.addressed(message, message_id)
        });
        self.last_sent = Some(message.message_id);
        let message = Box::new(message);
        let kind = if self.chat.kind == ChatType::Channel {
            UpdateKind::ChannelPost(message)
        } else {
            UpdateKind::Message(message)
        };
        Update::new(self.bot.next_update_id(), kind)
    }

    async fn act(&mut self, update: Update) -> RouteOutcome {
        self.turn = self.bot.request_count();
        self.bot.deliver(update).await
    }

    fn pressed(&self, text: &str) -> (Message, String) {
        let history = self
            .bot
            .telegram()
            .history(self.chat.id, self.user.as_ref().map(|user| user.id));
        let found = history.iter().find_map(|message| {
            let button = inline_buttons(message).find(|button| button["text"] == text)?;
            Some((message, button))
        });
        let Some((message, button)) = found else {
            let visible: Vec<&str> = history
                .iter()
                .flat_map(inline_buttons)
                .filter_map(|button| button["text"].as_str())
                .collect();
            panic!(
                "no inline button {text:?} in chat {}; visible buttons: {visible:?}",
                self.chat.id.0
            );
        };
        let Some(data) = button["callback_data"].as_str() else {
            panic!(
                "the button {text:?} has no callback data, so clicking it sends nothing to the bot"
            );
        };
        match serde_json::from_value(message.clone()) {
            Ok(message) => (message, data.to_owned()),
            Err(error) => panic!("the fake Telegram stored an invalid message: {error}"),
        }
    }

    fn addressed_here(&self, request: &Outgoing) -> bool {
        if let Some(id) = request.text("inline_message_id") {
            return self.bot.telegram().inline_chat_id(id) == Some(self.chat.id);
        }
        if let Some(ephemeral) = request.parameters.get("ephemeral_message_parameters") {
            let receiver = ephemeral.get("receiver_user_id");
            if receiver.is_none() {
                return ephemeral["callback_query_id"].as_str() == self.last_click.as_deref()
                    && self.last_click.is_some();
            }
            if receiver.and_then(Value::as_i64) != self.user.as_ref().map(|user| user.id.0) {
                return false;
            }
        }
        match request.parameters.get("chat_id") {
            Some(Value::Number(id)) => id.as_i64() == Some(self.chat.id.0),
            Some(Value::String(username)) => {
                self.chat.username.as_deref() == Some(username.trim_start_matches('@'))
            }
            _ => false,
        }
    }

    fn unchecked_methods(&self) -> Vec<&'static str> {
        self.bot
            .unchecked(self.turn)
            .iter()
            .map(Outgoing::method)
            .collect()
    }

    #[track_caller]
    fn claim(&self, wanted: &str, matches: impl Fn(&Outgoing) -> bool) -> Outgoing {
        let mut unchecked = self.bot.unchecked(self.turn);
        let Some(position) = unchecked.iter().position(matches) else {
            panic!(
                "expected {wanted} after the last action in chat {}; unchecked requests: {:?}",
                self.chat.id.0,
                self.unchecked_methods()
            );
        };
        let found = unchecked.swap_remove(position);
        self.bot.check(found.index);
        found
    }
}
