impl crate::Ctx<paperplane_types::CallbackQuery> {
    /// Use this method to send answers to callback queries sent from [inline keyboards](https://core.telegram.org/bots/features#inline-keyboards) or [rich messages](https://core.telegram.org/bots/api#richmessage). The answer will be displayed to the user as a notification at the top of the chat screen or as an alert. On success, _True_ is returned.
    ///
    /// > Alternatively, the user can be redirected to the specified Game URL. For this option to work, you must first create a game for your bot via [@BotFather](https://t.me/botfather) and accept the terms. Otherwise, you may use links like `t.me/your_bot?start=XXXX` that open your bot with a parameter.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answercallbackquery)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer(&self) -> paperplane_client::Request<paperplane_client::AnswerCallbackQuery> {
        self.bot().answer_callback_query(self.id.clone())
    }
    /// Use this method to send text messages. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral(
        &self,
        text: impl Into<paperplane_types::FormattedText>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendMessage>, crate::Rejection> {
        Ok({
            if self.inline_message_id.is_some() && self.message.is_none() {
                let parameters = paperplane_types::EphemeralMessageParameters::new()
                    .callback_query_id(self.id.clone());
                let payload = paperplane_client::SendMessage::new(text)
                    .ephemeral_message_parameters(parameters);
                return Ok(paperplane_client::Request::new(self.bot().clone(), payload));
            }
            let mut request = self.bot().send_message(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                text,
            );
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.business_connection_id.clone()
                    }
                    _ => None,
                })
            {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.message_thread_id
                    }
                    _ => None,
                })
            {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => value
                        .direct_messages_topic
                        .as_ref()
                        .map(|value| value.topic_id),
                    _ => None,
                })
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new()
                    .receiver_user_id(self.from.id)
                    .callback_query_id(self.id.clone()),
            );
            request
        })
    }
    /// Use this method to send animation files (GIF or H.264/MPEG-4 AVC video without sound). On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send animation files of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_animation(
        &self,
        animation: impl Into<paperplane_types::InputFile>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendAnimation>, crate::Rejection>
    {
        Ok({
            if self.inline_message_id.is_some() && self.message.is_none() {
                let parameters = paperplane_types::EphemeralMessageParameters::new()
                    .callback_query_id(self.id.clone());
                let payload = paperplane_client::SendAnimation::new(animation)
                    .ephemeral_message_parameters(parameters);
                return Ok(paperplane_client::Request::new(self.bot().clone(), payload));
            }
            let mut request = self.bot().send_animation(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                animation,
            );
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.business_connection_id.clone()
                    }
                    _ => None,
                })
            {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.message_thread_id
                    }
                    _ => None,
                })
            {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => value
                        .direct_messages_topic
                        .as_ref()
                        .map(|value| value.topic_id),
                    _ => None,
                })
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new()
                    .receiver_user_id(self.from.id)
                    .callback_query_id(self.id.clone()),
            );
            request
        })
    }
    /// Use this method to send audio files, if you want Telegram clients to display them in the music player. Your audio must be in the .MP3 or .M4A format. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send audio files of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// For sending voice messages, use the [sendVoice](https://core.telegram.org/bots/api#sendvoice) method instead.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_audio(
        &self,
        audio: impl Into<paperplane_types::InputFile>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendAudio>, crate::Rejection> {
        Ok({
            if self.inline_message_id.is_some() && self.message.is_none() {
                let parameters = paperplane_types::EphemeralMessageParameters::new()
                    .callback_query_id(self.id.clone());
                let payload = paperplane_client::SendAudio::new(audio)
                    .ephemeral_message_parameters(parameters);
                return Ok(paperplane_client::Request::new(self.bot().clone(), payload));
            }
            let mut request = self.bot().send_audio(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                audio,
            );
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.business_connection_id.clone()
                    }
                    _ => None,
                })
            {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.message_thread_id
                    }
                    _ => None,
                })
            {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => value
                        .direct_messages_topic
                        .as_ref()
                        .map(|value| value.topic_id),
                    _ => None,
                })
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new()
                    .receiver_user_id(self.from.id)
                    .callback_query_id(self.id.clone()),
            );
            request
        })
    }
    /// Use this method to send phone contacts. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_contact(
        &self,
        phone_number: impl Into<String>,
        first_name: impl Into<String>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendContact>, crate::Rejection> {
        Ok({
            if self.inline_message_id.is_some() && self.message.is_none() {
                let parameters = paperplane_types::EphemeralMessageParameters::new()
                    .callback_query_id(self.id.clone());
                let payload = paperplane_client::SendContact::new(phone_number, first_name)
                    .ephemeral_message_parameters(parameters);
                return Ok(paperplane_client::Request::new(self.bot().clone(), payload));
            }
            let mut request = self.bot().send_contact(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                phone_number,
                first_name,
            );
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.business_connection_id.clone()
                    }
                    _ => None,
                })
            {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.message_thread_id
                    }
                    _ => None,
                })
            {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => value
                        .direct_messages_topic
                        .as_ref()
                        .map(|value| value.topic_id),
                    _ => None,
                })
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new()
                    .receiver_user_id(self.from.id)
                    .callback_query_id(self.id.clone()),
            );
            request
        })
    }
    /// Use this method to send general files. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send files of any type of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_document(
        &self,
        document: impl Into<paperplane_types::InputFile>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendDocument>, crate::Rejection> {
        Ok({
            if self.inline_message_id.is_some() && self.message.is_none() {
                let parameters = paperplane_types::EphemeralMessageParameters::new()
                    .callback_query_id(self.id.clone());
                let payload = paperplane_client::SendDocument::new(document)
                    .ephemeral_message_parameters(parameters);
                return Ok(paperplane_client::Request::new(self.bot().clone(), payload));
            }
            let mut request = self.bot().send_document(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                document,
            );
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.business_connection_id.clone()
                    }
                    _ => None,
                })
            {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.message_thread_id
                    }
                    _ => None,
                })
            {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => value
                        .direct_messages_topic
                        .as_ref()
                        .map(|value| value.topic_id),
                    _ => None,
                })
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new()
                    .receiver_user_id(self.from.id)
                    .callback_query_id(self.id.clone()),
            );
            request
        })
    }
    /// Use this method to send live photos. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_live_photo(
        &self,
        live_photo: impl Into<paperplane_types::InputFile>,
        photo: impl Into<paperplane_types::InputFile>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendLivePhoto>, crate::Rejection>
    {
        Ok({
            if self.inline_message_id.is_some() && self.message.is_none() {
                let parameters = paperplane_types::EphemeralMessageParameters::new()
                    .callback_query_id(self.id.clone());
                let payload = paperplane_client::SendLivePhoto::new(live_photo, photo)
                    .ephemeral_message_parameters(parameters);
                return Ok(paperplane_client::Request::new(self.bot().clone(), payload));
            }
            let mut request = self.bot().send_live_photo(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                live_photo,
                photo,
            );
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.business_connection_id.clone()
                    }
                    _ => None,
                })
            {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.message_thread_id
                    }
                    _ => None,
                })
            {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => value
                        .direct_messages_topic
                        .as_ref()
                        .map(|value| value.topic_id),
                    _ => None,
                })
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new()
                    .receiver_user_id(self.from.id)
                    .callback_query_id(self.id.clone()),
            );
            request
        })
    }
    /// Use this method to send a point on the map. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_location(
        &self,
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendLocation>, crate::Rejection> {
        Ok({
            if self.inline_message_id.is_some() && self.message.is_none() {
                let parameters = paperplane_types::EphemeralMessageParameters::new()
                    .callback_query_id(self.id.clone());
                let payload = paperplane_client::SendLocation::new(latitude, longitude)
                    .ephemeral_message_parameters(parameters);
                return Ok(paperplane_client::Request::new(self.bot().clone(), payload));
            }
            let mut request = self.bot().send_location(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                latitude,
                longitude,
            );
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.business_connection_id.clone()
                    }
                    _ => None,
                })
            {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.message_thread_id
                    }
                    _ => None,
                })
            {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => value
                        .direct_messages_topic
                        .as_ref()
                        .map(|value| value.topic_id),
                    _ => None,
                })
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new()
                    .receiver_user_id(self.from.id)
                    .callback_query_id(self.id.clone()),
            );
            request
        })
    }
    /// Use this method to send photos. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_photo(
        &self,
        photo: impl Into<paperplane_types::InputFile>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendPhoto>, crate::Rejection> {
        Ok({
            if self.inline_message_id.is_some() && self.message.is_none() {
                let parameters = paperplane_types::EphemeralMessageParameters::new()
                    .callback_query_id(self.id.clone());
                let payload = paperplane_client::SendPhoto::new(photo)
                    .ephemeral_message_parameters(parameters);
                return Ok(paperplane_client::Request::new(self.bot().clone(), payload));
            }
            let mut request = self.bot().send_photo(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                photo,
            );
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.business_connection_id.clone()
                    }
                    _ => None,
                })
            {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.message_thread_id
                    }
                    _ => None,
                })
            {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => value
                        .direct_messages_topic
                        .as_ref()
                        .map(|value| value.topic_id),
                    _ => None,
                })
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new()
                    .receiver_user_id(self.from.id)
                    .callback_query_id(self.id.clone()),
            );
            request
        })
    }
    /// Use this method to send rich messages. If the message contains a block with a media element, then the bot must have the right to send the media to the chat. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_rich_message(
        &self,
        rich_message: impl Into<paperplane_types::InputRichMessage>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendRichMessage>, crate::Rejection>
    {
        Ok({
            if self.inline_message_id.is_some() && self.message.is_none() {
                let parameters = paperplane_types::EphemeralMessageParameters::new()
                    .callback_query_id(self.id.clone());
                let payload = paperplane_client::SendRichMessage::new(rich_message)
                    .ephemeral_message_parameters(parameters);
                return Ok(paperplane_client::Request::new(self.bot().clone(), payload));
            }
            let mut request = self.bot().send_rich_message(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                rich_message,
            );
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.business_connection_id.clone()
                    }
                    _ => None,
                })
            {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.message_thread_id
                    }
                    _ => None,
                })
            {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => value
                        .direct_messages_topic
                        .as_ref()
                        .map(|value| value.topic_id),
                    _ => None,
                })
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new()
                    .receiver_user_id(self.from.id)
                    .callback_query_id(self.id.clone()),
            );
            request
        })
    }
    /// Use this method to send static .WEBP, [animated](https://telegram.org/blog/animated-stickers) .TGS, or [video](https://telegram.org/blog/video-stickers-better-reactions) .WEBM stickers. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_sticker(
        &self,
        sticker: impl Into<paperplane_types::InputFile>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendSticker>, crate::Rejection> {
        Ok({
            if self.inline_message_id.is_some() && self.message.is_none() {
                let parameters = paperplane_types::EphemeralMessageParameters::new()
                    .callback_query_id(self.id.clone());
                let payload = paperplane_client::SendSticker::new(sticker)
                    .ephemeral_message_parameters(parameters);
                return Ok(paperplane_client::Request::new(self.bot().clone(), payload));
            }
            let mut request = self.bot().send_sticker(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                sticker,
            );
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.business_connection_id.clone()
                    }
                    _ => None,
                })
            {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.message_thread_id
                    }
                    _ => None,
                })
            {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => value
                        .direct_messages_topic
                        .as_ref()
                        .map(|value| value.topic_id),
                    _ => None,
                })
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new()
                    .receiver_user_id(self.from.id)
                    .callback_query_id(self.id.clone()),
            );
            request
        })
    }
    /// Use this method to send information about a venue. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_venue(
        &self,
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendVenue>, crate::Rejection> {
        Ok({
            if self.inline_message_id.is_some() && self.message.is_none() {
                let parameters = paperplane_types::EphemeralMessageParameters::new()
                    .callback_query_id(self.id.clone());
                let payload =
                    paperplane_client::SendVenue::new(latitude, longitude, title, address)
                        .ephemeral_message_parameters(parameters);
                return Ok(paperplane_client::Request::new(self.bot().clone(), payload));
            }
            let mut request = self.bot().send_venue(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                latitude,
                longitude,
                title,
                address,
            );
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.business_connection_id.clone()
                    }
                    _ => None,
                })
            {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.message_thread_id
                    }
                    _ => None,
                })
            {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => value
                        .direct_messages_topic
                        .as_ref()
                        .map(|value| value.topic_id),
                    _ => None,
                })
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new()
                    .receiver_user_id(self.from.id)
                    .callback_query_id(self.id.clone()),
            );
            request
        })
    }
    /// Use this method to send video files; Telegram clients support MPEG4 videos (other formats may be sent as [Document](https://core.telegram.org/bots/api#document)). On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send video files of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_video(
        &self,
        video: impl Into<paperplane_types::InputFile>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendVideo>, crate::Rejection> {
        Ok({
            if self.inline_message_id.is_some() && self.message.is_none() {
                let parameters = paperplane_types::EphemeralMessageParameters::new()
                    .callback_query_id(self.id.clone());
                let payload = paperplane_client::SendVideo::new(video)
                    .ephemeral_message_parameters(parameters);
                return Ok(paperplane_client::Request::new(self.bot().clone(), payload));
            }
            let mut request = self.bot().send_video(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                video,
            );
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.business_connection_id.clone()
                    }
                    _ => None,
                })
            {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.message_thread_id
                    }
                    _ => None,
                })
            {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => value
                        .direct_messages_topic
                        .as_ref()
                        .map(|value| value.topic_id),
                    _ => None,
                })
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new()
                    .receiver_user_id(self.from.id)
                    .callback_query_id(self.id.clone()),
            );
            request
        })
    }
    /// Use this method to send a rounded square MPEG4 video up to 1 minute long. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_video_note(
        &self,
        video_note: impl Into<paperplane_types::InputFile>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendVideoNote>, crate::Rejection>
    {
        Ok({
            if self.inline_message_id.is_some() && self.message.is_none() {
                let parameters = paperplane_types::EphemeralMessageParameters::new()
                    .callback_query_id(self.id.clone());
                let payload = paperplane_client::SendVideoNote::new(video_note)
                    .ephemeral_message_parameters(parameters);
                return Ok(paperplane_client::Request::new(self.bot().clone(), payload));
            }
            let mut request = self.bot().send_video_note(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                video_note,
            );
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.business_connection_id.clone()
                    }
                    _ => None,
                })
            {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.message_thread_id
                    }
                    _ => None,
                })
            {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => value
                        .direct_messages_topic
                        .as_ref()
                        .map(|value| value.topic_id),
                    _ => None,
                })
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new()
                    .receiver_user_id(self.from.id)
                    .callback_query_id(self.id.clone()),
            );
            request
        })
    }
    /// Use this method to send audio files, if you want Telegram clients to display the file as a playable voice message. For this to work, your audio must be in an .OGG file encoded with OPUS, or in .MP3 format, or in .M4A format (other formats may be sent as [Audio](https://core.telegram.org/bots/api#audio) or [Document](https://core.telegram.org/bots/api#document)). On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send voice messages of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_voice(
        &self,
        voice: impl Into<paperplane_types::InputFile>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendVoice>, crate::Rejection> {
        Ok({
            if self.inline_message_id.is_some() && self.message.is_none() {
                let parameters = paperplane_types::EphemeralMessageParameters::new()
                    .callback_query_id(self.id.clone());
                let payload = paperplane_client::SendVoice::new(voice)
                    .ephemeral_message_parameters(parameters);
                return Ok(paperplane_client::Request::new(self.bot().clone(), payload));
            }
            let mut request = self.bot().send_voice(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                voice,
            );
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.business_connection_id.clone()
                    }
                    _ => None,
                })
            {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                        value.message_thread_id
                    }
                    _ => None,
                })
            {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .message
                .as_ref()
                .filter(|_| self.inline_message_id.is_none())
                .and_then(|value| match value {
                    paperplane_types::MaybeInaccessibleMessage::Message(value) => value
                        .direct_messages_topic
                        .as_ref()
                        .map(|value| value.topic_id),
                    _ => None,
                })
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new()
                    .receiver_user_id(self.from.id)
                    .callback_query_id(self.id.clone()),
            );
            request
        })
    }
    /// Use this method to delete an ephemeral message. Note that it is not guaranteed that the user will receive the message deletion event, especially if they are offline. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deleteephemeralmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn delete_ephemeral(
        &self,
    ) -> Result<
        paperplane_client::Request<paperplane_client::DeleteEphemeralMessage>,
        crate::Rejection,
    > {
        Ok({
            self.bot().delete_ephemeral_message(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                self.from.id,
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            value.ephemeral_message_id
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.ephemeral_message_id",
                })?,
            )
        })
    }
    /// Use this method to edit captions of messages. On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned. Note that business messages that were not sent by the bot and do not contain an inline keyboard can only be edited within **48 hours** from the time they were sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagecaption)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_caption(
        &self,
        caption: impl Into<paperplane_types::FormattedText>,
    ) -> paperplane_client::Request<paperplane_client::EditMessageCaption> {
        let mut request = self.bot().edit_message_caption();
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                    value.business_connection_id.clone()
                }
                _ => None,
            })
        {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => Some(value.chat.id),
                paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                    Some(value.chat.id)
                }
                _ => None,
            })
        {
            request = request.chat_id(value);
        }
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                    Some(value.message_id)
                }
                paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                    Some(value.message_id)
                }
                _ => None,
            })
        {
            request = request.message_id(value);
        }
        if let Some(value) = self.inline_message_id.clone() {
            request = request.inline_message_id(value);
        }
        request = request.caption(caption);
        request
    }
    /// Use this method to edit a checklist on behalf of a connected business account. On success, the edited [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagechecklist)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_checklist(
        &self,
        checklist: impl Into<paperplane_types::InputChecklist>,
    ) -> Result<paperplane_client::Request<paperplane_client::EditMessageChecklist>, crate::Rejection>
    {
        Ok({
            self.bot().edit_message_checklist(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            value.business_connection_id.clone()
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.business_connection_id",
                })?,
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.message_id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.message_id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.message_id",
                })?,
                checklist,
            )
        })
    }
    /// Use this method to edit the caption of an ephemeral message. Note that it is not guaranteed that the user will receive the message edit event, especially if they are offline. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagecaption)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_ephemeral_caption(
        &self,
        caption: impl Into<paperplane_types::FormattedText>,
    ) -> Result<
        paperplane_client::Request<paperplane_client::EditEphemeralMessageCaption>,
        crate::Rejection,
    > {
        Ok({
            let mut request = self.bot().edit_ephemeral_message_caption(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                self.from.id,
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            value.ephemeral_message_id
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.ephemeral_message_id",
                })?,
            );
            request = request.caption(caption);
            request
        })
    }
    /// Use this method to edit the media of an ephemeral message. Note that it is not guaranteed that the user will receive the message edit event, especially if they are offline. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagemedia)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_ephemeral_media(
        &self,
        media: impl Into<paperplane_types::InputMedia>,
    ) -> Result<
        paperplane_client::Request<paperplane_client::EditEphemeralMessageMedia>,
        crate::Rejection,
    > {
        Ok({
            self.bot().edit_ephemeral_message_media(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                self.from.id,
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            value.ephemeral_message_id
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.ephemeral_message_id",
                })?,
                media,
            )
        })
    }
    /// Use this method to edit only the reply markup of an ephemeral message. Note that it is not guaranteed that the user will receive the message edit event, especially if they are offline. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagereplymarkup)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_ephemeral_reply_markup(
        &self,
    ) -> Result<
        paperplane_client::Request<paperplane_client::EditEphemeralMessageReplyMarkup>,
        crate::Rejection,
    > {
        Ok({
            self.bot().edit_ephemeral_message_reply_markup(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                self.from.id,
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            value.ephemeral_message_id
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.ephemeral_message_id",
                })?,
            )
        })
    }
    /// Use this method to edit an ephemeral text or rich message. Note that it is not guaranteed that the user will receive the message edit event, especially if they are offline. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagetext)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_ephemeral_rich_message(
        &self,
        rich_message: impl Into<paperplane_types::InputRichMessage>,
    ) -> Result<
        paperplane_client::Request<paperplane_client::EditEphemeralMessageText>,
        crate::Rejection,
    > {
        Ok({
            let mut request = self.bot().edit_ephemeral_message_text(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                self.from.id,
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            value.ephemeral_message_id
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.ephemeral_message_id",
                })?,
            );
            request = request.rich_message(rich_message);
            request
        })
    }
    /// Use this method to edit an ephemeral text or rich message. Note that it is not guaranteed that the user will receive the message edit event, especially if they are offline. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagetext)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_ephemeral_text(
        &self,
        text: impl Into<paperplane_types::FormattedText>,
    ) -> Result<
        paperplane_client::Request<paperplane_client::EditEphemeralMessageText>,
        crate::Rejection,
    > {
        Ok({
            let mut request = self.bot().edit_ephemeral_message_text(
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            Some(value.chat.id)
                        }
                        paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                            Some(value.chat.id)
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.chat.id",
                })?,
                self.from.id,
                (self
                    .message
                    .as_ref()
                    .filter(|_| self.inline_message_id.is_none())
                    .and_then(|value| match value {
                        paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                            value.ephemeral_message_id
                        }
                        _ => None,
                    }))
                .ok_or(crate::Rejection::MissingField {
                    field: "CallbackQuery.message.ephemeral_message_id",
                })?,
            );
            request = request.text(text);
            request
        })
    }
    /// Use this method to edit live location messages. A location can be edited until its _`live_period`_ expires or editing is explicitly disabled by a call to [stopMessageLiveLocation](https://core.telegram.org/bots/api#stopmessagelivelocation). On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagelivelocation)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_live_location(
        &self,
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
    ) -> paperplane_client::Request<paperplane_client::EditMessageLiveLocation> {
        let mut request = self.bot().edit_message_live_location(latitude, longitude);
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                    value.business_connection_id.clone()
                }
                _ => None,
            })
        {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => Some(value.chat.id),
                paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                    Some(value.chat.id)
                }
                _ => None,
            })
        {
            request = request.chat_id(value);
        }
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                    Some(value.message_id)
                }
                paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                    Some(value.message_id)
                }
                _ => None,
            })
        {
            request = request.message_id(value);
        }
        if let Some(value) = self.inline_message_id.clone() {
            request = request.inline_message_id(value);
        }
        request
    }
    /// Use this method to edit animation, audio, document, live photo, photo, or video messages, or to replace a text or a rich message with media. If a message is part of a message album, then it can be edited only to an audio for audio albums, only to a document for document albums and to a photo, a live photo, or a video otherwise. When an inline message is edited, a new file can't be uploaded; use a previously uploaded file via its `file_id` or specify a URL. On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned. Note that business messages that were not sent by the bot and do not contain an inline keyboard can only be edited within **48 hours** from the time they were sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagemedia)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_media(
        &self,
        media: impl Into<paperplane_types::InputMedia>,
    ) -> paperplane_client::Request<paperplane_client::EditMessageMedia> {
        let mut request = self.bot().edit_message_media(media);
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                    value.business_connection_id.clone()
                }
                _ => None,
            })
        {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => Some(value.chat.id),
                paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                    Some(value.chat.id)
                }
                _ => None,
            })
        {
            request = request.chat_id(value);
        }
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                    Some(value.message_id)
                }
                paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                    Some(value.message_id)
                }
                _ => None,
            })
        {
            request = request.message_id(value);
        }
        if let Some(value) = self.inline_message_id.clone() {
            request = request.inline_message_id(value);
        }
        request
    }
    /// Use this method to edit only the reply markup of messages. On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned. Note that business messages that were not sent by the bot and do not contain an inline keyboard can only be edited within **48 hours** from the time they were sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagereplymarkup)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_reply_markup(
        &self,
    ) -> paperplane_client::Request<paperplane_client::EditMessageReplyMarkup> {
        let mut request = self.bot().edit_message_reply_markup();
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                    value.business_connection_id.clone()
                }
                _ => None,
            })
        {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => Some(value.chat.id),
                paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                    Some(value.chat.id)
                }
                _ => None,
            })
        {
            request = request.chat_id(value);
        }
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                    Some(value.message_id)
                }
                paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                    Some(value.message_id)
                }
                _ => None,
            })
        {
            request = request.message_id(value);
        }
        if let Some(value) = self.inline_message_id.clone() {
            request = request.inline_message_id(value);
        }
        request
    }
    /// Use this method to edit text, rich and [game](https://core.telegram.org/bots/api#games) messages. On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned. Note that business messages that were not sent by the bot and do not contain an inline keyboard can only be edited within **48 hours** from the time they were sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagetext)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_text(
        &self,
        text: impl Into<paperplane_types::FormattedText>,
    ) -> paperplane_client::Request<paperplane_client::EditMessageText> {
        let mut request = self.bot().edit_message_text();
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                    value.business_connection_id.clone()
                }
                _ => None,
            })
        {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => Some(value.chat.id),
                paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                    Some(value.chat.id)
                }
                _ => None,
            })
        {
            request = request.chat_id(value);
        }
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                    Some(value.message_id)
                }
                paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                    Some(value.message_id)
                }
                _ => None,
            })
        {
            request = request.message_id(value);
        }
        if let Some(value) = self.inline_message_id.clone() {
            request = request.inline_message_id(value);
        }
        request = request.text(text);
        request
    }
    /// Use this method to edit data of a widget in a message sent by the bot or via the bot (for inline bots). Public data of a shared widget can be changed at most once per second. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagewidgetdata)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_widget_data(
        &self,
    ) -> paperplane_client::Request<paperplane_client::EditMessageWidgetData> {
        let mut request = self.bot().edit_message_widget_data();
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => Some(value.chat.id),
                paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                    Some(value.chat.id)
                }
                _ => None,
            })
        {
            request = request.chat_id(value);
        }
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                    Some(value.message_id)
                }
                paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                    Some(value.message_id)
                }
                _ => None,
            })
        {
            request = request.message_id(value);
        }
        if let Some(value) = self.inline_message_id.clone() {
            request = request.inline_message_id(value);
        }
        request
    }
    /// Use this method to stop updating a live location message before _`live_period`_ expires. On success, if the message is not an inline message, the edited [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#stopmessagelivelocation)
    #[must_use = "requests do nothing until awaited"]
    pub fn stop_live_location(
        &self,
    ) -> paperplane_client::Request<paperplane_client::StopMessageLiveLocation> {
        let mut request = self.bot().stop_message_live_location();
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                    value.business_connection_id.clone()
                }
                _ => None,
            })
        {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => Some(value.chat.id),
                paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                    Some(value.chat.id)
                }
                _ => None,
            })
        {
            request = request.chat_id(value);
        }
        if let Some(value) = self
            .message
            .as_ref()
            .filter(|_| self.inline_message_id.is_none())
            .and_then(|value| match value {
                paperplane_types::MaybeInaccessibleMessage::Message(value) => {
                    Some(value.message_id)
                }
                paperplane_types::MaybeInaccessibleMessage::InaccessibleMessage(value) => {
                    Some(value.message_id)
                }
                _ => None,
            })
        {
            request = request.message_id(value);
        }
        if let Some(value) = self.inline_message_id.clone() {
            request = request.inline_message_id(value);
        }
        request
    }
}
impl crate::Ctx<paperplane_types::ChatJoinRequest> {
    /// Use this method to approve a chat join request. The bot must be an administrator in the chat for this to work and must have the _`can_invite_users`_ administrator right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#approvechatjoinrequest)
    #[must_use = "requests do nothing until awaited"]
    pub fn approve(&self) -> paperplane_client::Request<paperplane_client::ApproveChatJoinRequest> {
        self.bot()
            .approve_chat_join_request(self.chat.id, self.from.id)
    }
    /// Use this method to decline a chat join request. The bot must be an administrator in the chat for this to work and must have the _`can_invite_users`_ administrator right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#declinechatjoinrequest)
    #[must_use = "requests do nothing until awaited"]
    pub fn decline(&self) -> paperplane_client::Request<paperplane_client::DeclineChatJoinRequest> {
        self.bot()
            .decline_chat_join_request(self.chat.id, self.from.id)
    }
}
impl crate::Ctx<paperplane_types::InlineQuery> {
    /// Use this method to send answers to an inline query. On success, _True_ is returned.
    /// No more than **50** results per query are allowed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerinlinequery)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer(
        &self,
        results: impl IntoIterator<Item = impl Into<paperplane_types::InlineQueryResult>>,
    ) -> paperplane_client::Request<paperplane_client::AnswerInlineQuery> {
        self.bot().answer_inline_query(self.id.clone(), results)
    }
}
impl crate::Ctx<paperplane_types::Message> {
    /// Use this method to send text messages. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer(
        &self,
        text: impl Into<paperplane_types::FormattedText>,
    ) -> paperplane_client::Request<paperplane_client::SendMessage> {
        let mut request = self.bot().send_message(self.chat.id, text);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request
    }
    /// Use this method to send animation files (GIF or H.264/MPEG-4 AVC video without sound). On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send animation files of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_animation(
        &self,
        animation: impl Into<paperplane_types::InputFile>,
    ) -> paperplane_client::Request<paperplane_client::SendAnimation> {
        let mut request = self.bot().send_animation(self.chat.id, animation);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request
    }
    /// Use this method to send audio files, if you want Telegram clients to display them in the music player. Your audio must be in the .MP3 or .M4A format. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send audio files of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// For sending voice messages, use the [sendVoice](https://core.telegram.org/bots/api#sendvoice) method instead.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_audio(
        &self,
        audio: impl Into<paperplane_types::InputFile>,
    ) -> paperplane_client::Request<paperplane_client::SendAudio> {
        let mut request = self.bot().send_audio(self.chat.id, audio);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request
    }
    /// Use this method to send a checklist on behalf of a connected business account. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchecklist)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_checklist(
        &self,
        checklist: impl Into<paperplane_types::InputChecklist>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendChecklist>, crate::Rejection>
    {
        Ok({
            self.bot().send_checklist(
                (self.business_connection_id.clone()).ok_or(crate::Rejection::MissingField {
                    field: "Message.business_connection_id",
                })?,
                self.chat.id,
                checklist,
            )
        })
    }
    /// Use this method to send phone contacts. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_contact(
        &self,
        phone_number: impl Into<String>,
        first_name: impl Into<String>,
    ) -> paperplane_client::Request<paperplane_client::SendContact> {
        let mut request = self
            .bot()
            .send_contact(self.chat.id, phone_number, first_name);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request
    }
    /// Use this method to send an animated emoji that will display a random value. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddice)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_dice(&self) -> paperplane_client::Request<paperplane_client::SendDice> {
        let mut request = self.bot().send_dice(self.chat.id);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request
    }
    /// Use this method to send general files. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send files of any type of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_document(
        &self,
        document: impl Into<paperplane_types::InputFile>,
    ) -> paperplane_client::Request<paperplane_client::SendDocument> {
        let mut request = self.bot().send_document(self.chat.id, document);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request
    }
    /// Use this method to send text messages. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral(
        &self,
        text: impl Into<paperplane_types::FormattedText>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendMessage>, crate::Rejection> {
        Ok({
            let mut request = self.bot().send_message(self.chat.id, text);
            if let Some(value) = self.business_connection_id.clone() {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self.message_thread_id {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .direct_messages_topic
                .as_ref()
                .map(|value| value.topic_id)
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new().receiver_user_id(
                    (self.from.as_ref().map(|value| value.id)).ok_or(
                        crate::Rejection::MissingField {
                            field: "Message.from.id",
                        },
                    )?,
                ),
            );
            request
        })
    }
    /// Use this method to send animation files (GIF or H.264/MPEG-4 AVC video without sound). On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send animation files of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_animation(
        &self,
        animation: impl Into<paperplane_types::InputFile>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendAnimation>, crate::Rejection>
    {
        Ok({
            let mut request = self.bot().send_animation(self.chat.id, animation);
            if let Some(value) = self.business_connection_id.clone() {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self.message_thread_id {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .direct_messages_topic
                .as_ref()
                .map(|value| value.topic_id)
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new().receiver_user_id(
                    (self.from.as_ref().map(|value| value.id)).ok_or(
                        crate::Rejection::MissingField {
                            field: "Message.from.id",
                        },
                    )?,
                ),
            );
            request
        })
    }
    /// Use this method to send audio files, if you want Telegram clients to display them in the music player. Your audio must be in the .MP3 or .M4A format. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send audio files of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// For sending voice messages, use the [sendVoice](https://core.telegram.org/bots/api#sendvoice) method instead.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_audio(
        &self,
        audio: impl Into<paperplane_types::InputFile>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendAudio>, crate::Rejection> {
        Ok({
            let mut request = self.bot().send_audio(self.chat.id, audio);
            if let Some(value) = self.business_connection_id.clone() {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self.message_thread_id {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .direct_messages_topic
                .as_ref()
                .map(|value| value.topic_id)
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new().receiver_user_id(
                    (self.from.as_ref().map(|value| value.id)).ok_or(
                        crate::Rejection::MissingField {
                            field: "Message.from.id",
                        },
                    )?,
                ),
            );
            request
        })
    }
    /// Use this method to send phone contacts. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_contact(
        &self,
        phone_number: impl Into<String>,
        first_name: impl Into<String>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendContact>, crate::Rejection> {
        Ok({
            let mut request = self
                .bot()
                .send_contact(self.chat.id, phone_number, first_name);
            if let Some(value) = self.business_connection_id.clone() {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self.message_thread_id {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .direct_messages_topic
                .as_ref()
                .map(|value| value.topic_id)
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new().receiver_user_id(
                    (self.from.as_ref().map(|value| value.id)).ok_or(
                        crate::Rejection::MissingField {
                            field: "Message.from.id",
                        },
                    )?,
                ),
            );
            request
        })
    }
    /// Use this method to send general files. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send files of any type of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_document(
        &self,
        document: impl Into<paperplane_types::InputFile>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendDocument>, crate::Rejection> {
        Ok({
            let mut request = self.bot().send_document(self.chat.id, document);
            if let Some(value) = self.business_connection_id.clone() {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self.message_thread_id {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .direct_messages_topic
                .as_ref()
                .map(|value| value.topic_id)
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new().receiver_user_id(
                    (self.from.as_ref().map(|value| value.id)).ok_or(
                        crate::Rejection::MissingField {
                            field: "Message.from.id",
                        },
                    )?,
                ),
            );
            request
        })
    }
    /// Use this method to send live photos. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_live_photo(
        &self,
        live_photo: impl Into<paperplane_types::InputFile>,
        photo: impl Into<paperplane_types::InputFile>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendLivePhoto>, crate::Rejection>
    {
        Ok({
            let mut request = self.bot().send_live_photo(self.chat.id, live_photo, photo);
            if let Some(value) = self.business_connection_id.clone() {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self.message_thread_id {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .direct_messages_topic
                .as_ref()
                .map(|value| value.topic_id)
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new().receiver_user_id(
                    (self.from.as_ref().map(|value| value.id)).ok_or(
                        crate::Rejection::MissingField {
                            field: "Message.from.id",
                        },
                    )?,
                ),
            );
            request
        })
    }
    /// Use this method to send a point on the map. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_location(
        &self,
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendLocation>, crate::Rejection> {
        Ok({
            let mut request = self.bot().send_location(self.chat.id, latitude, longitude);
            if let Some(value) = self.business_connection_id.clone() {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self.message_thread_id {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .direct_messages_topic
                .as_ref()
                .map(|value| value.topic_id)
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new().receiver_user_id(
                    (self.from.as_ref().map(|value| value.id)).ok_or(
                        crate::Rejection::MissingField {
                            field: "Message.from.id",
                        },
                    )?,
                ),
            );
            request
        })
    }
    /// Use this method to send photos. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_photo(
        &self,
        photo: impl Into<paperplane_types::InputFile>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendPhoto>, crate::Rejection> {
        Ok({
            let mut request = self.bot().send_photo(self.chat.id, photo);
            if let Some(value) = self.business_connection_id.clone() {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self.message_thread_id {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .direct_messages_topic
                .as_ref()
                .map(|value| value.topic_id)
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new().receiver_user_id(
                    (self.from.as_ref().map(|value| value.id)).ok_or(
                        crate::Rejection::MissingField {
                            field: "Message.from.id",
                        },
                    )?,
                ),
            );
            request
        })
    }
    /// Use this method to send rich messages. If the message contains a block with a media element, then the bot must have the right to send the media to the chat. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_rich_message(
        &self,
        rich_message: impl Into<paperplane_types::InputRichMessage>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendRichMessage>, crate::Rejection>
    {
        Ok({
            let mut request = self.bot().send_rich_message(self.chat.id, rich_message);
            if let Some(value) = self.business_connection_id.clone() {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self.message_thread_id {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .direct_messages_topic
                .as_ref()
                .map(|value| value.topic_id)
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new().receiver_user_id(
                    (self.from.as_ref().map(|value| value.id)).ok_or(
                        crate::Rejection::MissingField {
                            field: "Message.from.id",
                        },
                    )?,
                ),
            );
            request
        })
    }
    /// Use this method to send static .WEBP, [animated](https://telegram.org/blog/animated-stickers) .TGS, or [video](https://telegram.org/blog/video-stickers-better-reactions) .WEBM stickers. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_sticker(
        &self,
        sticker: impl Into<paperplane_types::InputFile>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendSticker>, crate::Rejection> {
        Ok({
            let mut request = self.bot().send_sticker(self.chat.id, sticker);
            if let Some(value) = self.business_connection_id.clone() {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self.message_thread_id {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .direct_messages_topic
                .as_ref()
                .map(|value| value.topic_id)
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new().receiver_user_id(
                    (self.from.as_ref().map(|value| value.id)).ok_or(
                        crate::Rejection::MissingField {
                            field: "Message.from.id",
                        },
                    )?,
                ),
            );
            request
        })
    }
    /// Use this method to send information about a venue. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_venue(
        &self,
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendVenue>, crate::Rejection> {
        Ok({
            let mut request =
                self.bot()
                    .send_venue(self.chat.id, latitude, longitude, title, address);
            if let Some(value) = self.business_connection_id.clone() {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self.message_thread_id {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .direct_messages_topic
                .as_ref()
                .map(|value| value.topic_id)
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new().receiver_user_id(
                    (self.from.as_ref().map(|value| value.id)).ok_or(
                        crate::Rejection::MissingField {
                            field: "Message.from.id",
                        },
                    )?,
                ),
            );
            request
        })
    }
    /// Use this method to send video files; Telegram clients support MPEG4 videos (other formats may be sent as [Document](https://core.telegram.org/bots/api#document)). On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send video files of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_video(
        &self,
        video: impl Into<paperplane_types::InputFile>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendVideo>, crate::Rejection> {
        Ok({
            let mut request = self.bot().send_video(self.chat.id, video);
            if let Some(value) = self.business_connection_id.clone() {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self.message_thread_id {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .direct_messages_topic
                .as_ref()
                .map(|value| value.topic_id)
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new().receiver_user_id(
                    (self.from.as_ref().map(|value| value.id)).ok_or(
                        crate::Rejection::MissingField {
                            field: "Message.from.id",
                        },
                    )?,
                ),
            );
            request
        })
    }
    /// Use this method to send a rounded square MPEG4 video up to 1 minute long. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_video_note(
        &self,
        video_note: impl Into<paperplane_types::InputFile>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendVideoNote>, crate::Rejection>
    {
        Ok({
            let mut request = self.bot().send_video_note(self.chat.id, video_note);
            if let Some(value) = self.business_connection_id.clone() {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self.message_thread_id {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .direct_messages_topic
                .as_ref()
                .map(|value| value.topic_id)
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new().receiver_user_id(
                    (self.from.as_ref().map(|value| value.id)).ok_or(
                        crate::Rejection::MissingField {
                            field: "Message.from.id",
                        },
                    )?,
                ),
            );
            request
        })
    }
    /// Use this method to send audio files, if you want Telegram clients to display the file as a playable voice message. For this to work, your audio must be in an .OGG file encoded with OPUS, or in .MP3 format, or in .M4A format (other formats may be sent as [Audio](https://core.telegram.org/bots/api#audio) or [Document](https://core.telegram.org/bots/api#document)). On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send voice messages of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_ephemeral_voice(
        &self,
        voice: impl Into<paperplane_types::InputFile>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendVoice>, crate::Rejection> {
        Ok({
            let mut request = self.bot().send_voice(self.chat.id, voice);
            if let Some(value) = self.business_connection_id.clone() {
                request = request.business_connection_id(value);
            }
            if let Some(value) = self.message_thread_id {
                request = request.message_thread_id(value);
            }
            if let Some(value) = self
                .direct_messages_topic
                .as_ref()
                .map(|value| value.topic_id)
            {
                request = request.direct_messages_topic_id(value);
            }
            request = request.ephemeral_message_parameters(
                paperplane_types::EphemeralMessageParameters::new().receiver_user_id(
                    (self.from.as_ref().map(|value| value.id)).ok_or(
                        crate::Rejection::MissingField {
                            field: "Message.from.id",
                        },
                    )?,
                ),
            );
            request
        })
    }
    /// Use this method to send a game. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgame)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_game(
        &self,
        game_short_name: impl Into<String>,
    ) -> paperplane_client::Request<paperplane_client::SendGame> {
        let mut request = self.bot().send_game(self.chat.id, game_short_name);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        request
    }
    /// Use this method to reply to a received guest message. On success, a [SentGuestMessage](https://core.telegram.org/bots/api#sentguestmessage) object is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerguestquery)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_guest(
        &self,
        result: impl Into<paperplane_types::InlineQueryResult>,
    ) -> Result<paperplane_client::Request<paperplane_client::AnswerGuestQuery>, crate::Rejection>
    {
        Ok({
            self.bot().answer_guest_query(
                (self.guest_query_id.clone()).ok_or(crate::Rejection::MissingField {
                    field: "Message.guest_query_id",
                })?,
                result,
            )
        })
    }
    /// Use this method to send invoices. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_invoice(
        &self,
        title: impl Into<String>,
        description: impl Into<String>,
        payload: impl Into<String>,
        currency: impl Into<String>,
        prices: impl IntoIterator<Item = impl Into<paperplane_types::LabeledPrice>>,
    ) -> paperplane_client::Request<paperplane_client::SendInvoice> {
        let mut request =
            self.bot()
                .send_invoice(self.chat.id, title, description, payload, currency, prices);
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request
    }
    /// Use this method to send live photos. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_live_photo(
        &self,
        live_photo: impl Into<paperplane_types::InputFile>,
        photo: impl Into<paperplane_types::InputFile>,
    ) -> paperplane_client::Request<paperplane_client::SendLivePhoto> {
        let mut request = self.bot().send_live_photo(self.chat.id, live_photo, photo);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request
    }
    /// Use this method to send a point on the map. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_location(
        &self,
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
    ) -> paperplane_client::Request<paperplane_client::SendLocation> {
        let mut request = self.bot().send_location(self.chat.id, latitude, longitude);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request
    }
    /// Use this method to send a group of photos, live photos, videos, documents or audios as an album. Documents and audio files can only be grouped in an album with messages of the same type. On success, an Array of [Message](https://core.telegram.org/bots/api#message) objects that were sent is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmediagroup)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_media_group(
        &self,
        media: impl IntoIterator<Item = impl Into<paperplane_client::SendMediaGroupMedia>>,
    ) -> paperplane_client::Request<paperplane_client::SendMediaGroup> {
        let mut request = self.bot().send_media_group(self.chat.id, media);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request
    }
    /// Use this method to send paid media. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_paid_media(
        &self,
        star_count: impl Into<i64>,
        media: impl IntoIterator<Item = impl Into<paperplane_types::InputPaidMedia>>,
    ) -> paperplane_client::Request<paperplane_client::SendPaidMedia> {
        let mut request = self.bot().send_paid_media(self.chat.id, star_count, media);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request
    }
    /// Use this method to send photos. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_photo(
        &self,
        photo: impl Into<paperplane_types::InputFile>,
    ) -> paperplane_client::Request<paperplane_client::SendPhoto> {
        let mut request = self.bot().send_photo(self.chat.id, photo);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request
    }
    /// Use this method to send a native poll. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_poll(
        &self,
        question: impl Into<paperplane_types::FormattedText>,
        options: impl IntoIterator<Item = impl Into<paperplane_types::InputPollOption>>,
    ) -> paperplane_client::Request<paperplane_client::SendPoll> {
        let mut request = self.bot().send_poll(self.chat.id, question, options);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        request
    }
    /// Use this method to send rich messages. If the message contains a block with a media element, then the bot must have the right to send the media to the chat. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_rich_message(
        &self,
        rich_message: impl Into<paperplane_types::InputRichMessage>,
    ) -> paperplane_client::Request<paperplane_client::SendRichMessage> {
        let mut request = self.bot().send_rich_message(self.chat.id, rich_message);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request
    }
    /// Use this method to resend a shared widget created by the bot. Currently, in the production environment, widgets can be sent only to private chats, and sent widgets automatically have protected content and therefore can't be forwarded. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsharedwidget)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_shared_widget(
        &self,
        widget_id: impl Into<String>,
    ) -> paperplane_client::Request<paperplane_client::SendSharedWidget> {
        let mut request = self.bot().send_shared_widget(self.chat.id, widget_id);
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        request
    }
    /// Use this method to send static .WEBP, [animated](https://telegram.org/blog/animated-stickers) .TGS, or [video](https://telegram.org/blog/video-stickers-better-reactions) .WEBM stickers. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_sticker(
        &self,
        sticker: impl Into<paperplane_types::InputFile>,
    ) -> paperplane_client::Request<paperplane_client::SendSticker> {
        let mut request = self.bot().send_sticker(self.chat.id, sticker);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request
    }
    /// Use this method to send information about a venue. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_venue(
        &self,
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> paperplane_client::Request<paperplane_client::SendVenue> {
        let mut request = self
            .bot()
            .send_venue(self.chat.id, latitude, longitude, title, address);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request
    }
    /// Use this method to send video files; Telegram clients support MPEG4 videos (other formats may be sent as [Document](https://core.telegram.org/bots/api#document)). On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send video files of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_video(
        &self,
        video: impl Into<paperplane_types::InputFile>,
    ) -> paperplane_client::Request<paperplane_client::SendVideo> {
        let mut request = self.bot().send_video(self.chat.id, video);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request
    }
    /// Use this method to send a rounded square MPEG4 video up to 1 minute long. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_video_note(
        &self,
        video_note: impl Into<paperplane_types::InputFile>,
    ) -> paperplane_client::Request<paperplane_client::SendVideoNote> {
        let mut request = self.bot().send_video_note(self.chat.id, video_note);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request
    }
    /// Use this method to send audio files, if you want Telegram clients to display the file as a playable voice message. For this to work, your audio must be in an .OGG file encoded with OPUS, or in .MP3 format, or in .M4A format (other formats may be sent as [Audio](https://core.telegram.org/bots/api#audio) or [Document](https://core.telegram.org/bots/api#document)). On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send voice messages of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_voice(
        &self,
        voice: impl Into<paperplane_types::InputFile>,
    ) -> paperplane_client::Request<paperplane_client::SendVoice> {
        let mut request = self.bot().send_voice(self.chat.id, voice);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request
    }
    /// Use this method to send a message with an [HTML widget](https://core.telegram.org/bots/widgets). Currently, in the production environment, widgets can be sent only to private chats, and sent widgets automatically have protected content and therefore can't be forwarded. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_widget(
        &self,
        html: impl Into<String>,
    ) -> paperplane_client::Request<paperplane_client::SendWidget> {
        let mut request = self.bot().send_widget(self.chat.id, html);
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        request
    }
    /// Use this method to copy messages of any kind. Service messages, paid media messages, giveaway messages, giveaway winners messages, invoice messages, and widget messages can't be copied. A quiz [poll](https://core.telegram.org/bots/api#poll) can be copied only if the value of the field _`correct_option_ids`_ is known to the bot. The method is analogous to the method [forwardMessage](https://core.telegram.org/bots/api#forwardmessage), but the copied message doesn't have a link to the original message. Returns the [MessageId](https://core.telegram.org/bots/api#messageid) of the sent message on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn copy_to(
        &self,
        chat_id: impl Into<paperplane_types::Recipient>,
    ) -> paperplane_client::Request<paperplane_client::CopyMessage> {
        self.bot()
            .copy_message(chat_id, self.chat.id, self.message_id)
    }
    /// Use this method to delete a message, including service messages, with the following limitations:
    /// - A message can only be deleted if it was sent less than 48 hours ago.
    /// - Service messages about a supergroup, channel, or forum topic creation can't be deleted.
    /// - A dice message in a private chat can only be deleted if it was sent more than 24 hours ago.
    /// - Bots can delete outgoing messages in private chats, groups, and supergroups.
    /// - Bots can delete incoming messages in private chats.
    /// - Bots granted _`can_post_messages`_ permissions can delete outgoing messages in channels.
    /// - If the bot is an administrator of a group, it can delete any message there.
    /// - If the bot has the _`can_delete_messages`_ administrator right in a supergroup or a channel, it can delete any message there.
    /// - If the bot has the _`can_manage_direct_messages`_ administrator right in a channel, it can delete any message in the corresponding direct messages chat.
    ///
    /// Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletemessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn delete(&self) -> paperplane_client::Request<paperplane_client::DeleteMessage> {
        self.bot().delete_message(self.chat.id, self.message_id)
    }
    /// Use this method to delete an ephemeral message. Note that it is not guaranteed that the user will receive the message deletion event, especially if they are offline. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deleteephemeralmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn delete_ephemeral(
        &self,
        receiver_user_id: impl Into<paperplane_types::UserId>,
    ) -> Result<
        paperplane_client::Request<paperplane_client::DeleteEphemeralMessage>,
        crate::Rejection,
    > {
        Ok({
            self.bot().delete_ephemeral_message(
                self.chat.id,
                receiver_user_id,
                (self.ephemeral_message_id).ok_or(crate::Rejection::MissingField {
                    field: "Message.ephemeral_message_id",
                })?,
            )
        })
    }
    /// Use this method to edit captions of messages. On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned. Note that business messages that were not sent by the bot and do not contain an inline keyboard can only be edited within **48 hours** from the time they were sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagecaption)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_caption(
        &self,
        caption: impl Into<paperplane_types::FormattedText>,
    ) -> paperplane_client::Request<paperplane_client::EditMessageCaption> {
        let mut request = self.bot().edit_message_caption();
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        request = request.chat_id(self.chat.id);
        request = request.message_id(self.message_id);
        request = request.caption(caption);
        request
    }
    /// Use this method to edit a checklist on behalf of a connected business account. On success, the edited [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagechecklist)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_checklist(
        &self,
        checklist: impl Into<paperplane_types::InputChecklist>,
    ) -> Result<paperplane_client::Request<paperplane_client::EditMessageChecklist>, crate::Rejection>
    {
        Ok({
            self.bot().edit_message_checklist(
                (self.business_connection_id.clone()).ok_or(crate::Rejection::MissingField {
                    field: "Message.business_connection_id",
                })?,
                self.chat.id,
                self.message_id,
                checklist,
            )
        })
    }
    /// Use this method to edit the caption of an ephemeral message. Note that it is not guaranteed that the user will receive the message edit event, especially if they are offline. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagecaption)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_ephemeral_caption(
        &self,
        receiver_user_id: impl Into<paperplane_types::UserId>,
        caption: impl Into<paperplane_types::FormattedText>,
    ) -> Result<
        paperplane_client::Request<paperplane_client::EditEphemeralMessageCaption>,
        crate::Rejection,
    > {
        Ok({
            let mut request = self.bot().edit_ephemeral_message_caption(
                self.chat.id,
                receiver_user_id,
                (self.ephemeral_message_id).ok_or(crate::Rejection::MissingField {
                    field: "Message.ephemeral_message_id",
                })?,
            );
            request = request.caption(caption);
            request
        })
    }
    /// Use this method to edit the media of an ephemeral message. Note that it is not guaranteed that the user will receive the message edit event, especially if they are offline. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagemedia)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_ephemeral_media(
        &self,
        receiver_user_id: impl Into<paperplane_types::UserId>,
        media: impl Into<paperplane_types::InputMedia>,
    ) -> Result<
        paperplane_client::Request<paperplane_client::EditEphemeralMessageMedia>,
        crate::Rejection,
    > {
        Ok({
            self.bot().edit_ephemeral_message_media(
                self.chat.id,
                receiver_user_id,
                (self.ephemeral_message_id).ok_or(crate::Rejection::MissingField {
                    field: "Message.ephemeral_message_id",
                })?,
                media,
            )
        })
    }
    /// Use this method to edit only the reply markup of an ephemeral message. Note that it is not guaranteed that the user will receive the message edit event, especially if they are offline. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagereplymarkup)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_ephemeral_reply_markup(
        &self,
        receiver_user_id: impl Into<paperplane_types::UserId>,
    ) -> Result<
        paperplane_client::Request<paperplane_client::EditEphemeralMessageReplyMarkup>,
        crate::Rejection,
    > {
        Ok({
            self.bot().edit_ephemeral_message_reply_markup(
                self.chat.id,
                receiver_user_id,
                (self.ephemeral_message_id).ok_or(crate::Rejection::MissingField {
                    field: "Message.ephemeral_message_id",
                })?,
            )
        })
    }
    /// Use this method to edit an ephemeral text or rich message. Note that it is not guaranteed that the user will receive the message edit event, especially if they are offline. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagetext)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_ephemeral_rich_message(
        &self,
        receiver_user_id: impl Into<paperplane_types::UserId>,
        rich_message: impl Into<paperplane_types::InputRichMessage>,
    ) -> Result<
        paperplane_client::Request<paperplane_client::EditEphemeralMessageText>,
        crate::Rejection,
    > {
        Ok({
            let mut request = self.bot().edit_ephemeral_message_text(
                self.chat.id,
                receiver_user_id,
                (self.ephemeral_message_id).ok_or(crate::Rejection::MissingField {
                    field: "Message.ephemeral_message_id",
                })?,
            );
            request = request.rich_message(rich_message);
            request
        })
    }
    /// Use this method to edit an ephemeral text or rich message. Note that it is not guaranteed that the user will receive the message edit event, especially if they are offline. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagetext)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_ephemeral_text(
        &self,
        receiver_user_id: impl Into<paperplane_types::UserId>,
        text: impl Into<paperplane_types::FormattedText>,
    ) -> Result<
        paperplane_client::Request<paperplane_client::EditEphemeralMessageText>,
        crate::Rejection,
    > {
        Ok({
            let mut request = self.bot().edit_ephemeral_message_text(
                self.chat.id,
                receiver_user_id,
                (self.ephemeral_message_id).ok_or(crate::Rejection::MissingField {
                    field: "Message.ephemeral_message_id",
                })?,
            );
            request = request.text(text);
            request
        })
    }
    /// Use this method to edit live location messages. A location can be edited until its _`live_period`_ expires or editing is explicitly disabled by a call to [stopMessageLiveLocation](https://core.telegram.org/bots/api#stopmessagelivelocation). On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagelivelocation)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_live_location(
        &self,
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
    ) -> paperplane_client::Request<paperplane_client::EditMessageLiveLocation> {
        let mut request = self.bot().edit_message_live_location(latitude, longitude);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        request = request.chat_id(self.chat.id);
        request = request.message_id(self.message_id);
        request
    }
    /// Use this method to edit animation, audio, document, live photo, photo, or video messages, or to replace a text or a rich message with media. If a message is part of a message album, then it can be edited only to an audio for audio albums, only to a document for document albums and to a photo, a live photo, or a video otherwise. When an inline message is edited, a new file can't be uploaded; use a previously uploaded file via its `file_id` or specify a URL. On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned. Note that business messages that were not sent by the bot and do not contain an inline keyboard can only be edited within **48 hours** from the time they were sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagemedia)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_media(
        &self,
        media: impl Into<paperplane_types::InputMedia>,
    ) -> paperplane_client::Request<paperplane_client::EditMessageMedia> {
        let mut request = self.bot().edit_message_media(media);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        request = request.chat_id(self.chat.id);
        request = request.message_id(self.message_id);
        request
    }
    /// Use this method to edit only the reply markup of messages. On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned. Note that business messages that were not sent by the bot and do not contain an inline keyboard can only be edited within **48 hours** from the time they were sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagereplymarkup)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_reply_markup(
        &self,
    ) -> paperplane_client::Request<paperplane_client::EditMessageReplyMarkup> {
        let mut request = self.bot().edit_message_reply_markup();
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        request = request.chat_id(self.chat.id);
        request = request.message_id(self.message_id);
        request
    }
    /// Use this method to edit text, rich and [game](https://core.telegram.org/bots/api#games) messages. On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned. Note that business messages that were not sent by the bot and do not contain an inline keyboard can only be edited within **48 hours** from the time they were sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagetext)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_text(
        &self,
        text: impl Into<paperplane_types::FormattedText>,
    ) -> paperplane_client::Request<paperplane_client::EditMessageText> {
        let mut request = self.bot().edit_message_text();
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        request = request.chat_id(self.chat.id);
        request = request.message_id(self.message_id);
        request = request.text(text);
        request
    }
    /// Use this method to edit data of a widget in a message sent by the bot or via the bot (for inline bots). Public data of a shared widget can be changed at most once per second. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagewidgetdata)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_widget_data(
        &self,
    ) -> paperplane_client::Request<paperplane_client::EditMessageWidgetData> {
        let mut request = self.bot().edit_message_widget_data();
        request = request.chat_id(self.chat.id);
        request = request.message_id(self.message_id);
        request
    }
    /// Use this method to forward messages of any kind. Service messages and messages with protected content can't be forwarded. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn forward(
        &self,
        chat_id: impl Into<paperplane_types::Recipient>,
    ) -> paperplane_client::Request<paperplane_client::ForwardMessage> {
        self.bot()
            .forward_message(chat_id, self.chat.id, self.message_id)
    }
    /// Use this method to add a message to the list of pinned messages in a chat. In private chats and channel direct messages chats, all non-service messages can be pinned. Conversely, the bot must be an administrator with the '`can_pin_messages`' right or the '`can_edit_messages`' right to pin messages in groups and channels respectively. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pinchatmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn pin(&self) -> paperplane_client::Request<paperplane_client::PinChatMessage> {
        let mut request = self.bot().pin_chat_message(self.chat.id, self.message_id);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        request
    }
    /// Use this method to change the chosen reactions on a message. Service messages of some types can't be reacted to. Automatically forwarded messages from a channel to its discussion group have the same available reactions as messages in the channel. Bots can't use paid reactions. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmessagereaction)
    #[must_use = "requests do nothing until awaited"]
    pub fn react(&self) -> paperplane_client::Request<paperplane_client::SetMessageReaction> {
        self.bot()
            .set_message_reaction(self.chat.id, self.message_id)
    }
    /// Use this method to send text messages. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply(
        &self,
        text: impl Into<paperplane_types::FormattedText>,
    ) -> paperplane_client::Request<paperplane_client::SendMessage> {
        let mut request = self.bot().send_message(self.chat.id, text);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send animation files (GIF or H.264/MPEG-4 AVC video without sound). On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send animation files of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_animation(
        &self,
        animation: impl Into<paperplane_types::InputFile>,
    ) -> paperplane_client::Request<paperplane_client::SendAnimation> {
        let mut request = self.bot().send_animation(self.chat.id, animation);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send audio files, if you want Telegram clients to display them in the music player. Your audio must be in the .MP3 or .M4A format. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send audio files of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// For sending voice messages, use the [sendVoice](https://core.telegram.org/bots/api#sendvoice) method instead.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_audio(
        &self,
        audio: impl Into<paperplane_types::InputFile>,
    ) -> paperplane_client::Request<paperplane_client::SendAudio> {
        let mut request = self.bot().send_audio(self.chat.id, audio);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send a checklist on behalf of a connected business account. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchecklist)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_checklist(
        &self,
        checklist: impl Into<paperplane_types::InputChecklist>,
    ) -> Result<paperplane_client::Request<paperplane_client::SendChecklist>, crate::Rejection>
    {
        Ok({
            let mut request = self.bot().send_checklist(
                (self.business_connection_id.clone()).ok_or(crate::Rejection::MissingField {
                    field: "Message.business_connection_id",
                })?,
                self.chat.id,
                checklist,
            );
            request = request.reply_parameters(
                paperplane_types::ReplyParameters::new().message_id(self.message_id),
            );
            request
        })
    }
    /// Use this method to send phone contacts. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_contact(
        &self,
        phone_number: impl Into<String>,
        first_name: impl Into<String>,
    ) -> paperplane_client::Request<paperplane_client::SendContact> {
        let mut request = self
            .bot()
            .send_contact(self.chat.id, phone_number, first_name);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send an animated emoji that will display a random value. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddice)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_dice(&self) -> paperplane_client::Request<paperplane_client::SendDice> {
        let mut request = self.bot().send_dice(self.chat.id);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send general files. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send files of any type of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_document(
        &self,
        document: impl Into<paperplane_types::InputFile>,
    ) -> paperplane_client::Request<paperplane_client::SendDocument> {
        let mut request = self.bot().send_document(self.chat.id, document);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send a game. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgame)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_game(
        &self,
        game_short_name: impl Into<String>,
    ) -> paperplane_client::Request<paperplane_client::SendGame> {
        let mut request = self.bot().send_game(self.chat.id, game_short_name);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send invoices. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_invoice(
        &self,
        title: impl Into<String>,
        description: impl Into<String>,
        payload: impl Into<String>,
        currency: impl Into<String>,
        prices: impl IntoIterator<Item = impl Into<paperplane_types::LabeledPrice>>,
    ) -> paperplane_client::Request<paperplane_client::SendInvoice> {
        let mut request =
            self.bot()
                .send_invoice(self.chat.id, title, description, payload, currency, prices);
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send live photos. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_live_photo(
        &self,
        live_photo: impl Into<paperplane_types::InputFile>,
        photo: impl Into<paperplane_types::InputFile>,
    ) -> paperplane_client::Request<paperplane_client::SendLivePhoto> {
        let mut request = self.bot().send_live_photo(self.chat.id, live_photo, photo);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send a point on the map. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_location(
        &self,
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
    ) -> paperplane_client::Request<paperplane_client::SendLocation> {
        let mut request = self.bot().send_location(self.chat.id, latitude, longitude);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send a group of photos, live photos, videos, documents or audios as an album. Documents and audio files can only be grouped in an album with messages of the same type. On success, an Array of [Message](https://core.telegram.org/bots/api#message) objects that were sent is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmediagroup)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_media_group(
        &self,
        media: impl IntoIterator<Item = impl Into<paperplane_client::SendMediaGroupMedia>>,
    ) -> paperplane_client::Request<paperplane_client::SendMediaGroup> {
        let mut request = self.bot().send_media_group(self.chat.id, media);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send paid media. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_paid_media(
        &self,
        star_count: impl Into<i64>,
        media: impl IntoIterator<Item = impl Into<paperplane_types::InputPaidMedia>>,
    ) -> paperplane_client::Request<paperplane_client::SendPaidMedia> {
        let mut request = self.bot().send_paid_media(self.chat.id, star_count, media);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send photos. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_photo(
        &self,
        photo: impl Into<paperplane_types::InputFile>,
    ) -> paperplane_client::Request<paperplane_client::SendPhoto> {
        let mut request = self.bot().send_photo(self.chat.id, photo);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send a native poll. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_poll(
        &self,
        question: impl Into<paperplane_types::FormattedText>,
        options: impl IntoIterator<Item = impl Into<paperplane_types::InputPollOption>>,
    ) -> paperplane_client::Request<paperplane_client::SendPoll> {
        let mut request = self.bot().send_poll(self.chat.id, question, options);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send rich messages. If the message contains a block with a media element, then the bot must have the right to send the media to the chat. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_rich_message(
        &self,
        rich_message: impl Into<paperplane_types::InputRichMessage>,
    ) -> paperplane_client::Request<paperplane_client::SendRichMessage> {
        let mut request = self.bot().send_rich_message(self.chat.id, rich_message);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to resend a shared widget created by the bot. Currently, in the production environment, widgets can be sent only to private chats, and sent widgets automatically have protected content and therefore can't be forwarded. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsharedwidget)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_shared_widget(
        &self,
        widget_id: impl Into<String>,
    ) -> paperplane_client::Request<paperplane_client::SendSharedWidget> {
        let mut request = self.bot().send_shared_widget(self.chat.id, widget_id);
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send static .WEBP, [animated](https://telegram.org/blog/animated-stickers) .TGS, or [video](https://telegram.org/blog/video-stickers-better-reactions) .WEBM stickers. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_sticker(
        &self,
        sticker: impl Into<paperplane_types::InputFile>,
    ) -> paperplane_client::Request<paperplane_client::SendSticker> {
        let mut request = self.bot().send_sticker(self.chat.id, sticker);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send information about a venue. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_venue(
        &self,
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> paperplane_client::Request<paperplane_client::SendVenue> {
        let mut request = self
            .bot()
            .send_venue(self.chat.id, latitude, longitude, title, address);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send video files; Telegram clients support MPEG4 videos (other formats may be sent as [Document](https://core.telegram.org/bots/api#document)). On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send video files of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_video(
        &self,
        video: impl Into<paperplane_types::InputFile>,
    ) -> paperplane_client::Request<paperplane_client::SendVideo> {
        let mut request = self.bot().send_video(self.chat.id, video);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send a rounded square MPEG4 video up to 1 minute long. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_video_note(
        &self,
        video_note: impl Into<paperplane_types::InputFile>,
    ) -> paperplane_client::Request<paperplane_client::SendVideoNote> {
        let mut request = self.bot().send_video_note(self.chat.id, video_note);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send audio files, if you want Telegram clients to display the file as a playable voice message. For this to work, your audio must be in an .OGG file encoded with OPUS, or in .MP3 format, or in .M4A format (other formats may be sent as [Audio](https://core.telegram.org/bots/api#audio) or [Document](https://core.telegram.org/bots/api#document)). On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send voice messages of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_voice(
        &self,
        voice: impl Into<paperplane_types::InputFile>,
    ) -> paperplane_client::Request<paperplane_client::SendVoice> {
        let mut request = self.bot().send_voice(self.chat.id, voice);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        if let Some(value) = self
            .direct_messages_topic
            .as_ref()
            .map(|value| value.topic_id)
        {
            request = request.direct_messages_topic_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to send a message with an [HTML widget](https://core.telegram.org/bots/widgets). Currently, in the production environment, widgets can be sent only to private chats, and sent widgets automatically have protected content and therefore can't be forwarded. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "requests do nothing until awaited"]
    pub fn reply_widget(
        &self,
        html: impl Into<String>,
    ) -> paperplane_client::Request<paperplane_client::SendWidget> {
        let mut request = self.bot().send_widget(self.chat.id, html);
        if let Some(value) = self.message_thread_id {
            request = request.message_thread_id(value);
        }
        request = request
            .reply_parameters(paperplane_types::ReplyParameters::new().message_id(self.message_id));
        request
    }
    /// Use this method to stop updating a live location message before _`live_period`_ expires. On success, if the message is not an inline message, the edited [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#stopmessagelivelocation)
    #[must_use = "requests do nothing until awaited"]
    pub fn stop_live_location(
        &self,
    ) -> paperplane_client::Request<paperplane_client::StopMessageLiveLocation> {
        let mut request = self.bot().stop_message_live_location();
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        request = request.chat_id(self.chat.id);
        request = request.message_id(self.message_id);
        request
    }
    /// Use this method to remove a message from the list of pinned messages in a chat. In private chats and channel direct messages chats, all messages can be unpinned. Conversely, the bot must be an administrator with the '`can_pin_messages`' right or the '`can_edit_messages`' right to unpin messages in groups and channels respectively. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unpinchatmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn unpin(&self) -> paperplane_client::Request<paperplane_client::UnpinChatMessage> {
        let mut request = self.bot().unpin_chat_message(self.chat.id);
        if let Some(value) = self.business_connection_id.clone() {
            request = request.business_connection_id(value);
        }
        request = request.message_id(self.message_id);
        request
    }
}
impl crate::Ctx<paperplane_types::PreCheckoutQuery> {
    /// Once the user has confirmed their payment and shipping details, the Bot API sends the final confirmation in the form of an [Update](https://core.telegram.org/bots/api#update) with the field _`pre_checkout_query`_. Use this method to respond to such pre-checkout queries. On success, _True_ is returned. **Note:** The Bot API must receive an answer within 10 seconds after the pre-checkout query was sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerprecheckoutquery)
    #[must_use = "requests do nothing until awaited"]
    pub fn approve(&self) -> paperplane_client::Request<paperplane_client::AnswerPreCheckoutQuery> {
        self.bot().answer_pre_checkout_query(self.id.clone(), true)
    }
    /// Once the user has confirmed their payment and shipping details, the Bot API sends the final confirmation in the form of an [Update](https://core.telegram.org/bots/api#update) with the field _`pre_checkout_query`_. Use this method to respond to such pre-checkout queries. On success, _True_ is returned. **Note:** The Bot API must receive an answer within 10 seconds after the pre-checkout query was sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerprecheckoutquery)
    #[must_use = "requests do nothing until awaited"]
    pub fn reject(
        &self,
        error_message: impl Into<String>,
    ) -> paperplane_client::Request<paperplane_client::AnswerPreCheckoutQuery> {
        let mut request = self.bot().answer_pre_checkout_query(self.id.clone(), false);
        request = request.error_message(error_message);
        request
    }
}
impl crate::Ctx<paperplane_types::SharedWidgetQuery> {
    /// Use this method to send an answer to a query from a widget. The query must be answered within 15 seconds. The answer is received only by the widget that sent the query and doesn't change data of the widget; use [editMessageWidgetData](https://core.telegram.org/bots/api#editmessagewidgetdata) or [editSharedWidgetData](https://core.telegram.org/bots/api#editsharedwidgetdata) to change it. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerwidgetquery)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer(&self) -> paperplane_client::Request<paperplane_client::AnswerWidgetQuery> {
        self.bot().answer_widget_query(self.id.clone())
    }
}
impl crate::Ctx<paperplane_types::ShippingQuery> {
    /// If you sent an invoice requesting a shipping address and the parameter _`is_flexible`_ was specified, the Bot API will send an [Update](https://core.telegram.org/bots/api#update) with a _`shipping_query`_ field to the bot. Use this method to reply to shipping queries. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answershippingquery)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer(
        &self,
        ok: impl Into<bool>,
    ) -> paperplane_client::Request<paperplane_client::AnswerShippingQuery> {
        self.bot().answer_shipping_query(self.id.clone(), ok)
    }
}
impl crate::Ctx<paperplane_types::WidgetQuery> {
    /// Use this method to send an answer to a query from a widget. The query must be answered within 15 seconds. The answer is received only by the widget that sent the query and doesn't change data of the widget; use [editMessageWidgetData](https://core.telegram.org/bots/api#editmessagewidgetdata) or [editSharedWidgetData](https://core.telegram.org/bots/api#editsharedwidgetdata) to change it. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerwidgetquery)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer(&self) -> paperplane_client::Request<paperplane_client::AnswerWidgetQuery> {
        self.bot().answer_widget_query(self.id.clone())
    }
}
