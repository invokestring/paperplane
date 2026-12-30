use std::collections::HashMap;

use serde_json::{Map, Value, json};

use super::{Answer, answer};

pub(crate) type Parameters = Map<String, Value>;

const DATE: i64 = 1_700_000_000;
const FIRST_PUBLIC_CHAT_ID: i64 = -1_000_000_000_001;
const CAPTION: [&str; 2] = ["caption", "caption_entities"];
const TEXT: [&str; 2] = ["text", "entities"];
const ENVELOPE: [&str; 9] = [
    "message_id",
    "date",
    "chat",
    "from",
    "edit_date",
    "reply_markup",
    "reply_to_message",
    "message_thread_id",
    "business_connection_id",
];

pub(crate) fn bot_user(id: i64, username: &str) -> Value {
    json!({"id": id, "is_bot": true, "first_name": "Test Bot", "username": username})
}

#[derive(Debug)]
pub(crate) struct Refusal {
    pub(crate) code: u16,
    pub(crate) description: String,
}

impl Refusal {
    fn bad_request(description: &str) -> Self {
        Self {
            code: 400,
            description: format!("Bad Request: {description}"),
        }
    }

    fn unsupported(method: &str) -> Self {
        Self {
            code: 501,
            description: format!(
                "Not Implemented: the fake Telegram has no built-in answer for {method}; script one with FakeTelegram::script"
            ),
        }
    }
}

struct Attachment {
    method: &'static str,
    field: &'static str,
    details: fn(&Parameters) -> Value,
}

const ATTACHMENTS: [Attachment; 8] = [
    Attachment {
        method: "sendPhoto",
        field: "photo",
        details: picture,
    },
    Attachment {
        method: "sendDocument",
        field: "document",
        details: plain,
    },
    Attachment {
        method: "sendVideo",
        field: "video",
        details: clip,
    },
    Attachment {
        method: "sendAnimation",
        field: "animation",
        details: clip,
    },
    Attachment {
        method: "sendAudio",
        field: "audio",
        details: sound,
    },
    Attachment {
        method: "sendVoice",
        field: "voice",
        details: sound,
    },
    Attachment {
        method: "sendVideoNote",
        field: "video_note",
        details: round_clip,
    },
    Attachment {
        method: "sendSticker",
        field: "sticker",
        details: sticker,
    },
];

fn given(parameters: &Parameters, name: &str, default: impl Into<Value>) -> Value {
    parameters
        .get(name)
        .cloned()
        .unwrap_or_else(|| default.into())
}

fn plain(_: &Parameters) -> Value {
    json!({})
}

fn picture(parameters: &Parameters) -> Value {
    json!({
        "width": given(parameters, "width", 1280),
        "height": given(parameters, "height", 720),
    })
}

fn sound(parameters: &Parameters) -> Value {
    json!({"duration": given(parameters, "duration", 0)})
}

fn clip(parameters: &Parameters) -> Value {
    merged(picture(parameters), sound(parameters))
}

fn round_clip(parameters: &Parameters) -> Value {
    json!({
        "length": given(parameters, "length", 240),
        "duration": given(parameters, "duration", 0),
    })
}

fn sticker(_: &Parameters) -> Value {
    json!({"type": "regular", "width": 512, "height": 512, "is_animated": false, "is_video": false})
}

fn integer(parameters: &Parameters, name: &str) -> Option<i64> {
    parameters.get(name)?.as_i64()
}

fn integers(parameters: &Parameters, name: &str) -> Vec<i64> {
    parameters
        .get(name)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_i64)
        .collect()
}

fn copied(parameters: &Parameters, names: &[&str]) -> Parameters {
    names
        .iter()
        .filter_map(|name| Some(((*name).to_owned(), parameters.get(*name)?.clone())))
        .collect()
}

fn merged(mut base: Value, extra: Value) -> Value {
    if let (Value::Object(base), Value::Object(extra)) = (&mut base, extra) {
        base.extend(extra);
    }
    base
}

fn deleted(method: &str, parameters: &Parameters) -> Vec<i64> {
    match method {
        "deleteMessage" => integer(parameters, "message_id").into_iter().collect(),
        "deleteMessages" => integers(parameters, "message_ids"),
        _ => Vec::new(),
    }
}

fn invoice(parameters: &Parameters) -> Value {
    let total: i64 = parameters
        .get("prices")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|price| price["amount"].as_i64())
        .sum();
    let mut invoice = copied(parameters, &["title", "description", "currency"]);
    invoice.insert("start_parameter".to_owned(), json!(""));
    invoice.insert("total_amount".to_owned(), json!(total));
    json!({"invoice": invoice})
}

fn venue(parameters: &Parameters) -> Value {
    let mut venue = copied(parameters, &["title", "address"]);
    venue.insert(
        "location".to_owned(),
        Value::Object(copied(parameters, &["latitude", "longitude"])),
    );
    json!({"venue": venue})
}

struct Room {
    id: i64,
    chat: Value,
}

struct EphemeralRecipient {
    id: i64,
    user: Option<Value>,
}

struct Revision {
    removed: Vec<&'static str>,
    inserted: Parameters,
    must_differ: bool,
}

impl Revision {
    fn content(removed: &[&'static str], inserted: Parameters) -> Self {
        Self {
            removed: removed.to_vec(),
            inserted,
            must_differ: true,
        }
    }

    fn markup_only(must_differ: bool) -> Self {
        Self {
            removed: Vec::new(),
            inserted: Parameters::new(),
            must_differ,
        }
    }

    fn apply(self, message: &mut Parameters, parameters: &Parameters) -> Result<(), Refusal> {
        let before = message.clone();
        for name in self.removed.iter().chain(&["reply_markup"]) {
            message.remove(*name);
        }
        message.extend(self.inserted);
        message.extend(copied(parameters, &["reply_markup"]));
        if self.must_differ && *message == before {
            return Err(Refusal::bad_request(
                "message is not modified: specified new message content and reply markup are exactly the same as a current content and reply markup of the message",
            ));
        }
        message.insert("edit_date".to_owned(), json!(DATE));
        Ok(())
    }
}

pub(crate) struct World {
    me: Value,
    settings: Parameters,
    chats: HashMap<i64, Value>,
    last_message: HashMap<i64, i64>,
    messages: HashMap<(i64, i64), Value>,
    ephemeral_messages: HashMap<(i64, i64, i64), Value>,
    callbacks: HashMap<String, Value>,
    inline_messages: HashMap<String, (i64, i64)>,
    public_chats: i64,
    files: u64,
    albums: u64,
    polls: u64,
}

#[cfg(feature = "dispatch")]
pub(crate) fn attachment_fields() -> impl Iterator<Item = &'static str> {
    ATTACHMENTS.iter().map(|attachment| attachment.field)
}

#[cfg(feature = "dispatch")]
impl World {
    pub(crate) fn inline_message_id(&mut self, chat_id: i64, message_id: i64) -> Option<String> {
        if self.settings.get("callback_query_mode")?.as_str()? != "inline" {
            return None;
        }
        let id = format!("inline-{chat_id}-{message_id}");
        self.inline_messages
            .insert(id.clone(), (chat_id, message_id));
        Some(id)
    }

    pub(crate) fn inline_chat_id(&self, id: &str) -> Option<i64> {
        self.inline_messages.get(id).map(|(chat, _)| *chat)
    }

    pub(crate) fn observe_callback(&mut self, id: String, callback: Value) {
        let chat = &callback["message"]["chat"];
        if let Some(chat_id) = chat["id"].as_i64() {
            self.chats.insert(chat_id, chat.clone());
        }
        self.callbacks.insert(id, callback);
    }

    pub(crate) fn admit(&mut self, chat_id: i64, chat: Value) {
        self.chats.insert(chat_id, chat);
    }

    pub(crate) fn remember(&mut self, chat_id: i64, message_id: i64, message: Value) {
        self.messages.insert((chat_id, message_id), message);
    }

    pub(crate) fn history(&self, chat_id: i64, user_id: Option<i64>) -> Vec<Value> {
        let mut history: Vec<(i64, &Value)> = self
            .messages
            .iter()
            .filter(|((chat, _), _)| *chat == chat_id)
            .map(|((_, message_id), message)| (*message_id, message))
            .chain(
                self.ephemeral_messages
                    .iter()
                    .filter(|((chat, receiver, _), _)| {
                        *chat == chat_id && Some(*receiver) == user_id
                    })
                    .map(|((_, _, message_id), message)| (*message_id, message)),
            )
            .collect();
        history.sort_by_key(|(message_id, _)| std::cmp::Reverse(*message_id));
        history
            .into_iter()
            .map(|(_, message)| message.clone())
            .collect()
    }
}

impl World {
    pub(crate) fn new(me: Value) -> Self {
        Self {
            me,
            settings: Parameters::new(),
            chats: HashMap::new(),
            last_message: HashMap::new(),
            messages: HashMap::new(),
            ephemeral_messages: HashMap::new(),
            callbacks: HashMap::new(),
            inline_messages: HashMap::new(),
            public_chats: 0,
            files: 0,
            albums: 0,
            polls: 0,
        }
    }

    pub(crate) fn respond(
        &mut self,
        method: &str,
        parameters: &Parameters,
    ) -> Result<Value, Refusal> {
        if matches!(
            method,
            "sendWidget"
                | "sendSharedWidget"
                | "editMessageWidgetData"
                | "editSharedWidgetData"
                | "deleteBusinessAccountGift"
        ) {
            return Err(Refusal::unsupported(method));
        }
        match answer(method) {
            Some(Answer::True) if method == "setMySettings" => self.set_my_settings(parameters),
            Some(Answer::True) if method.starts_with("editEphemeralMessage") => {
                self.edited_ephemeral(method, parameters)
            }
            Some(Answer::True) if method == "deleteEphemeralMessage" => {
                self.deleted_ephemeral(parameters)
            }
            Some(Answer::True) => Ok(self.acknowledged(method, parameters)),
            Some(Answer::User) => Ok(self.bot_info()),
            Some(Answer::Message) => self.sent(method, parameters),
            Some(Answer::MessageOrTrue) => self.edited(method, parameters),
            Some(Answer::Messages) => self.album(parameters),
            Some(Answer::MessageId) => self.copy(parameters),
            Some(Answer::MessageIds) => self.copies(parameters),
            Some(Answer::Other) | None => Err(Refusal::unsupported(method)),
        }
    }

    fn set_my_settings(&mut self, parameters: &Parameters) -> Result<Value, Refusal> {
        if let Some(value) = parameters.get("inline_feedback_share_denominator")
            && !matches!(value.as_i64(), Some(0 | 1 | 10 | 100 | 1000))
        {
            return Err(Refusal::bad_request(
                "invalid inline_feedback_share_denominator",
            ));
        }
        if let Some(mode) = parameters.get("callback_query_mode")
            && !matches!(mode.as_str(), Some("default" | "auto" | "inline"))
        {
            return Err(Refusal::bad_request("invalid callback_query_mode"));
        }
        self.settings.extend(parameters.clone());
        if self
            .settings
            .get("inline_query_placeholder")
            .is_some_and(|text| text == "")
        {
            self.settings.remove("inline_query_placeholder");
        }
        Ok(Value::Bool(true))
    }

    fn bot_info(&self) -> Value {
        let defaults = crate::fake::bot_full_info().can_join_groups(true).build();
        let mut info = merged(json!(defaults), self.me.clone());
        info["active_usernames"] = json!([self.me["username"]]);
        for (name, value) in &self.settings {
            if info.get(name).is_some() || name == "inline_query_placeholder" {
                info[name] = value.clone();
            }
        }
        info
    }

    fn room(&mut self, parameters: &Parameters) -> Result<Room, Refusal> {
        match parameters.get("chat_id") {
            Some(Value::Number(id)) => {
                let id = id
                    .as_i64()
                    .ok_or_else(|| Refusal::bad_request("chat not found"))?;
                let kind = if id < 0 { "supergroup" } else { "private" };
                let chat = self
                    .chats
                    .entry(id)
                    .or_insert_with(|| json!({"id": id, "type": kind}))
                    .clone();
                Ok(Room { id, chat })
            }
            Some(Value::String(username)) => Ok(self.channel(username.trim_start_matches('@'))),
            _ => Err(Refusal::bad_request("chat not found")),
        }
    }

    fn channel(&mut self, username: &str) -> Room {
        if let Some((id, chat)) = self
            .chats
            .iter()
            .find(|(_, chat)| chat["username"] == username)
        {
            return Room {
                id: *id,
                chat: chat.clone(),
            };
        }
        let id = self.allocate_chat_id();
        let chat = json!({"id": id, "type": "channel", "title": username, "username": username});
        self.chats.insert(id, chat.clone());
        Room { id, chat }
    }

    fn callback(&self, parameters: &Parameters) -> Result<Option<&Value>, Refusal> {
        let Some(ephemeral) = parameters.get("ephemeral_message_parameters") else {
            return Ok(None);
        };
        let receiver = ephemeral.get("receiver_user_id").and_then(Value::as_i64);
        let Some(id) = ephemeral.get("callback_query_id").and_then(Value::as_str) else {
            return receiver.map(|_| None).ok_or_else(|| {
                Refusal::bad_request("receiver_user_id or callback_query_id is required")
            });
        };
        let callback = self
            .callbacks
            .get(id)
            .ok_or_else(|| Refusal::bad_request("callback query not found"))?;
        if receiver.is_some_and(|receiver| callback["from"]["id"].as_i64() != Some(receiver)) {
            return Err(Refusal::bad_request(
                "receiver_user_id must identify the user who pressed the button",
            ));
        }
        Ok(Some(callback))
    }

    fn callback_room(&self, callback: &Value) -> Result<Room, Refusal> {
        let chat = callback["inline_message_id"]
            .as_str()
            .and_then(|id| self.inline_messages.get(id))
            .and_then(|(chat, _)| self.chats.get(chat))
            .unwrap_or(&callback["message"]["chat"]);
        let id = chat["id"].as_i64().ok_or_else(|| {
            Refusal::bad_request("the fake Telegram needs a callback message with a known chat to emulate an ephemeral reply")
        })?;
        Ok(Room {
            id,
            chat: chat.clone(),
        })
    }

    pub(crate) fn allocate_chat_id(&mut self) -> i64 {
        let id = FIRST_PUBLIC_CHAT_ID - self.public_chats;
        self.public_chats += 1;
        id
    }

    pub(crate) fn next_message_id(&mut self, chat_id: i64) -> i64 {
        let last = self.last_message.entry(chat_id).or_insert(0);
        *last += 1;
        *last
    }

    fn file(&mut self, source: Option<&Value>) -> Value {
        let id = match source {
            Some(Value::String(id)) if !id.starts_with("attach://") => id.clone(),
            _ => {
                self.files += 1;
                format!("fake-file-{}", self.files)
            }
        };
        json!({"file_id": id, "file_unique_id": format!("unique-{id}")})
    }

    fn attached(
        &mut self,
        attachment: &Attachment,
        source: Option<&Value>,
        owner: &Parameters,
    ) -> Parameters {
        let file = merged(self.file(source), (attachment.details)(owner));
        let media = if attachment.field == "photo" {
            json!([file])
        } else {
            file
        };
        let mut content = copied(owner, &CAPTION);
        content.insert(attachment.field.to_owned(), media);
        content
    }

    fn media_item(&mut self, item: &Value) -> Parameters {
        let item = item.as_object().cloned().unwrap_or_default();
        let kind = item.get("type").and_then(Value::as_str);
        let attachment = ATTACHMENTS
            .iter()
            .find(|attachment| Some(attachment.field) == kind)
            .unwrap_or(&ATTACHMENTS[1]);
        self.attached(attachment, item.get("media"), &item)
    }

    fn content(&mut self, method: &str, parameters: &Parameters) -> Value {
        if let Some(attachment) = ATTACHMENTS
            .iter()
            .find(|attachment| attachment.method == method)
        {
            let source = parameters.get(attachment.field);
            return Value::Object(self.attached(attachment, source, parameters));
        }
        match method {
            "sendMessage" => Value::Object(copied(parameters, &TEXT)),
            "sendDice" => {
                json!({"dice": {"emoji": parameters.get("emoji").cloned().unwrap_or(json!("🎲")), "value": 1}})
            }
            "sendLocation" => json!({"location": copied(parameters, &["latitude", "longitude"])}),
            "sendVenue" => venue(parameters),
            "sendContact" => {
                json!({"contact": copied(parameters, &["phone_number", "first_name", "last_name"])})
            }
            "sendInvoice" => invoice(parameters),
            "sendPoll" => self.poll(parameters),
            "forwardMessage" => self.carried(parameters, integer(parameters, "message_id")),
            _ => json!({}),
        }
    }

    fn poll(&mut self, parameters: &Parameters) -> Value {
        self.polls += 1;
        let options: Vec<Value> = parameters
            .get("options")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
            .map(|(index, option)| {
                json!({"persistent_id": index.to_string(), "text": option["text"], "voter_count": 0})
            })
            .collect();
        json!({"poll": {
            "id": format!("fake-poll-{}", self.polls),
            "question": given(parameters, "question", ""),
            "options": options,
            "total_voter_count": 0,
            "is_closed": given(parameters, "is_closed", false),
            "is_anonymous": given(parameters, "is_anonymous", true),
            "type": given(parameters, "type", "regular"),
            "allows_multiple_answers": given(parameters, "allows_multiple_answers", false),
            "allows_revoting": given(parameters, "allows_revoting", false),
            "members_only": given(parameters, "members_only", false),
            "correct_option_ids": given(parameters, "correct_option_ids", Vec::<Value>::new()),
        }})
    }

    fn carried(&self, parameters: &Parameters, message_id: Option<i64>) -> Value {
        let original = integer(parameters, "from_chat_id")
            .zip(message_id)
            .and_then(|key| self.messages.get(&key));
        let Some(Value::Object(original)) = original else {
            return json!({});
        };
        let mut content = original.clone();
        for name in ENVELOPE {
            content.remove(name);
        }
        Value::Object(content)
    }

    fn message(
        &mut self,
        room: &Room,
        parameters: &Parameters,
        content: Value,
        ephemeral: Option<EphemeralRecipient>,
    ) -> Value {
        let message_id = self.next_message_id(room.id);
        let mut message = json!({
            "message_id": message_id,
            "date": DATE,
            "chat": room.chat,
            "from": self.me,
        });
        if let Some(markup) = parameters
            .get("reply_markup")
            .filter(|markup| markup.get("inline_keyboard").is_some())
        {
            message["reply_markup"] = markup.clone();
        }
        if let Some(original) = self.replied(room, parameters) {
            message["reply_to_message"] = original;
        }
        let threading = copied(parameters, &["message_thread_id", "business_connection_id"]);
        let mut message = merged(merged(message, Value::Object(threading)), content);
        if let Some(ephemeral) = ephemeral {
            message["message_id"] = json!(0);
            message["ephemeral_message_id"] = json!(message_id);
            if let Some(user) = ephemeral.user {
                message["receiver_user"] = user;
            }
            self.ephemeral_messages
                .insert((room.id, ephemeral.id, message_id), message.clone());
        } else {
            self.messages.insert((room.id, message_id), message.clone());
        }
        message
    }

    fn replied(&self, room: &Room, parameters: &Parameters) -> Option<Value> {
        let replied = parameters
            .get("reply_parameters")?
            .get("message_id")?
            .as_i64()?;
        let mut original = self.messages.get(&(room.id, replied))?.clone();
        if let Some(fields) = original.as_object_mut() {
            fields.remove("reply_to_message");
        }
        Some(original)
    }

    fn sent(&mut self, method: &str, parameters: &Parameters) -> Result<Value, Refusal> {
        let callback = self.callback(parameters)?;
        let receiver = parameters
            .get("ephemeral_message_parameters")
            .and_then(|ephemeral| ephemeral.get("receiver_user_id"));
        let ephemeral = parameters
            .get("ephemeral_message_parameters")
            .map(|parameters| {
                let user = callback.map(|callback| callback["from"].clone());
                let id = parameters
                    .get("receiver_user_id")
                    .and_then(Value::as_i64)
                    .or_else(|| user.as_ref().and_then(|user| user["id"].as_i64()))
                    .ok_or_else(|| Refusal::bad_request("receiver_user_id is required"))?;
                Ok(EphemeralRecipient { id, user })
            })
            .transpose()?;
        let room = match callback.filter(|_| receiver.is_none()) {
            Some(callback) => self.callback_room(callback)?,
            None => self.room(parameters)?,
        };
        let content = self.content(method, parameters);
        Ok(self.message(&room, parameters, content, ephemeral))
    }

    fn album(&mut self, parameters: &Parameters) -> Result<Value, Refusal> {
        let room = self.room(parameters)?;
        self.albums += 1;
        let group = format!("fake-album-{}", self.albums);
        let items = parameters
            .get("media")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let messages = items
            .iter()
            .map(|item| {
                let mut content = self.media_item(item);
                content.insert("media_group_id".to_owned(), json!(group));
                self.message(&room, parameters, Value::Object(content), None)
            })
            .collect();
        Ok(Value::Array(messages))
    }

    fn copied_message(
        &mut self,
        room: &Room,
        parameters: &Parameters,
        message_id: Option<i64>,
    ) -> Value {
        let content = self.carried(parameters, message_id);
        let message = self.message(room, parameters, content, None);
        json!({"message_id": message["message_id"]})
    }

    fn copy(&mut self, parameters: &Parameters) -> Result<Value, Refusal> {
        let room = self.room(parameters)?;
        Ok(self.copied_message(&room, parameters, integer(parameters, "message_id")))
    }

    fn copies(&mut self, parameters: &Parameters) -> Result<Value, Refusal> {
        let room = self.room(parameters)?;
        let copies = integers(parameters, "message_ids")
            .into_iter()
            .map(|message_id| self.copied_message(&room, parameters, Some(message_id)))
            .collect();
        Ok(Value::Array(copies))
    }

    fn revision(&mut self, method: &str, parameters: &Parameters) -> Revision {
        match method {
            "editMessageText" | "editEphemeralMessageText" => {
                Revision::content(&TEXT, copied(parameters, &TEXT))
            }
            "editMessageCaption" | "editEphemeralMessageCaption" => {
                Revision::content(&CAPTION, copied(parameters, &CAPTION))
            }
            "editMessageMedia" | "editEphemeralMessageMedia" => {
                let removed: Vec<&'static str> = ATTACHMENTS
                    .iter()
                    .map(|attachment| attachment.field)
                    .chain(CAPTION)
                    .collect();
                let media = parameters.get("media").cloned().unwrap_or_default();
                Revision::content(&removed, self.media_item(&media))
            }
            "editMessageReplyMarkup" | "editEphemeralMessageReplyMarkup" => {
                Revision::markup_only(true)
            }
            _ => Revision::markup_only(false),
        }
    }

    fn edited(&mut self, method: &str, parameters: &Parameters) -> Result<Value, Refusal> {
        let missing = || Refusal::bad_request("message to edit not found");
        let inline = parameters.get("inline_message_id").and_then(Value::as_str);
        let key = if let Some(id) = inline {
            let Some(key) = self.inline_messages.get(id) else {
                return Ok(Value::Bool(true));
            };
            *key
        } else {
            (
                self.room(parameters)?.id,
                integer(parameters, "message_id").ok_or_else(missing)?,
            )
        };
        let revision = self.revision(method, parameters);
        let Some(Value::Object(stored)) = self.messages.get_mut(&key) else {
            return Err(missing());
        };
        revision.apply(stored, parameters)?;
        if inline.is_some() {
            Ok(Value::Bool(true))
        } else {
            Ok(Value::Object(stored.clone()))
        }
    }

    fn ephemeral_key(&mut self, parameters: &Parameters) -> Result<(i64, i64, i64), Refusal> {
        let room = self.room(parameters)?;
        let receiver = integer(parameters, "receiver_user_id");
        let message = integer(parameters, "ephemeral_message_id");
        receiver
            .zip(message)
            .map(|(receiver, message)| (room.id, receiver, message))
            .ok_or_else(|| Refusal::bad_request("ephemeral message not found"))
    }

    fn edited_ephemeral(
        &mut self,
        method: &str,
        parameters: &Parameters,
    ) -> Result<Value, Refusal> {
        let key = self.ephemeral_key(parameters)?;
        let revision = self.revision(method, parameters);
        let Some(Value::Object(stored)) = self.ephemeral_messages.get_mut(&key) else {
            return Err(Refusal::bad_request("message to edit not found"));
        };
        revision.apply(stored, parameters)?;
        Ok(Value::Bool(true))
    }

    fn deleted_ephemeral(&mut self, parameters: &Parameters) -> Result<Value, Refusal> {
        let key = self.ephemeral_key(parameters)?;
        self.ephemeral_messages
            .remove(&key)
            .map(|_| Value::Bool(true))
            .ok_or_else(|| Refusal::bad_request("message to delete not found"))
    }

    fn acknowledged(&mut self, method: &str, parameters: &Parameters) -> Value {
        if let Some(chat_id) = integer(parameters, "chat_id") {
            for message_id in deleted(method, parameters) {
                self.messages.remove(&(chat_id, message_id));
            }
        }
        Value::Bool(true)
    }
}

#[cfg(test)]
mod tests {
    use paperplane_client::{Bot, Retry};
    use paperplane_types::{
        ChatId, EphemeralMessageParameters, InlineKeyboardButton, InlineKeyboardMarkup,
        InputMediaPhoto, InputMediaVideo, UserId,
    };

    use super::super::FakeTelegram;
    use serde_json::{Value, json};

    fn bot(telegram: &FakeTelegram) -> Bot {
        Bot::with_transport(telegram.token(), telegram.clone())
            .retry(Retry::disabled())
            .build()
    }

    fn keyboard(text: &str) -> InlineKeyboardMarkup {
        InlineKeyboardMarkup::new([[InlineKeyboardButton::new(text).callback_data(text)]])
    }

    fn ephemeral(telegram: &FakeTelegram, id: i64) -> Value {
        telegram
            .world()
            .ephemeral_messages
            .values()
            .find(|message| message["ephemeral_message_id"] == id)
            .unwrap()
            .clone()
    }

    #[tokio::test]
    async fn ephemeral_text_and_keyboards_are_edited_before_the_message_is_deleted() {
        let telegram = FakeTelegram::new();
        let bot = bot(&telegram);
        let sent = bot
            .send_message(ChatId(100), "черновик")
            .ephemeral_message_parameters(
                EphemeralMessageParameters::new().receiver_user_id(UserId(17)),
            )
            .await
            .unwrap();
        let id = sent.ephemeral_message_id.unwrap();
        assert!(
            bot.edit_ephemeral_message_text(ChatId(100), UserId(17), id)
                .text("готово")
                .await
                .unwrap()
        );
        assert_eq!(ephemeral(&telegram, id)["text"], "готово");
        assert!(
            bot.edit_ephemeral_message_reply_markup(ChatId(100), UserId(17), id)
                .reply_markup(keyboard("Открыть"))
                .await
                .unwrap()
        );
        assert_eq!(
            ephemeral(&telegram, id)["reply_markup"]["inline_keyboard"][0][0]["text"],
            "Открыть"
        );
        assert!(
            bot.delete_ephemeral_message(ChatId(100), UserId(17), id)
                .await
                .unwrap()
        );
        assert!(telegram.world().ephemeral_messages.is_empty());
        let error = bot
            .edit_ephemeral_message_text(ChatId(100), UserId(17), id)
            .text("поздно")
            .await
            .unwrap_err();
        assert_eq!(error.as_api().unwrap().code, 400);
    }

    #[tokio::test]
    async fn ephemeral_media_and_captions_replace_the_stored_content() {
        let telegram = FakeTelegram::new();
        let bot = bot(&telegram);
        let sent = bot
            .send_photo(ChatId(100), "photo-id")
            .caption("фото")
            .ephemeral_message_parameters(
                EphemeralMessageParameters::new().receiver_user_id(UserId(17)),
            )
            .await
            .unwrap();
        let id = sent.ephemeral_message_id.unwrap();
        bot.edit_ephemeral_message_media(
            ChatId(100),
            UserId(17),
            id,
            InputMediaVideo::new("video-id").caption("видео"),
        )
        .await
        .unwrap();
        let changed = ephemeral(&telegram, id);
        assert!(changed.get("photo").is_none());
        assert_eq!(changed["video"]["file_id"], "video-id");
        assert_eq!(changed["caption"], "видео");
        bot.edit_ephemeral_message_caption(ChatId(100), UserId(17), id)
            .caption("подпись")
            .await
            .unwrap();
        assert_eq!(ephemeral(&telegram, id)["caption"], "подпись");
        bot.edit_ephemeral_message_media(
            ChatId(100),
            UserId(17),
            id,
            InputMediaPhoto::new("another-photo"),
        )
        .await
        .unwrap();
        let changed = ephemeral(&telegram, id);
        assert!(changed.get("video").is_none());
        assert!(changed.get("caption").is_none());
        assert_eq!(changed["photo"][0]["file_id"], "another-photo");
    }

    #[tokio::test]
    async fn ephemeral_operations_refuse_unknown_messages_and_other_receivers() {
        let telegram = FakeTelegram::new();
        let bot = bot(&telegram);
        let sent = bot
            .send_message(ChatId(100), "текст")
            .ephemeral_message_parameters(
                EphemeralMessageParameters::new().receiver_user_id(UserId(17)),
            )
            .await
            .unwrap();
        let id = sent.ephemeral_message_id.unwrap();
        for (receiver, message) in [(UserId(18), id), (UserId(17), id + 1)] {
            let error = bot
                .edit_ephemeral_message_text(ChatId(100), receiver, message)
                .text("чужой текст")
                .await
                .unwrap_err();
            assert_eq!(error.as_api().unwrap().code, 400);
            let error = bot
                .delete_ephemeral_message(ChatId(100), receiver, message)
                .await
                .unwrap_err();
            assert_eq!(error.as_api().unwrap().code, 400);
        }
        assert_eq!(ephemeral(&telegram, id)["text"], "текст");
        let error = bot
            .edit_ephemeral_message_text(ChatId(100), UserId(17), id)
            .text("текст")
            .await
            .unwrap_err();
        assert_eq!(
            error.as_api().unwrap().kind(),
            paperplane_client::ApiErrorKind::MessageNotModified
        );
        assert_eq!(ephemeral(&telegram, id)["text"], json!("текст"));
    }
}
