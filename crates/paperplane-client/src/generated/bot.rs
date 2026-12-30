impl crate::Bot {
    /// Use this method to receive incoming updates using long polling ([wiki](https://en.wikipedia.org/wiki/Push_technology#Long_polling)). Returns an Array of [Update](https://core.telegram.org/bots/api#update) objects.
    ///
    /// > **Notes**
    /// > **1.** This method will not work if an outgoing webhook is set up.
    /// > **2.** In order to avoid getting duplicate updates, recalculate _offset_ after each server response.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getupdates)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_updates(&self) -> crate::Request<crate::GetUpdates> {
        crate::Request::new(self.clone(), crate::GetUpdates::new())
    }
    /// Use this method to specify a URL and receive incoming updates via an outgoing webhook. Whenever there is an update for the bot, we will send an HTTPS POST request to the specified URL, containing a JSON-serialized [Update](https://core.telegram.org/bots/api#update). In case of an unsuccessful request (a request with response [HTTP status code](https://en.wikipedia.org/wiki/List_of_HTTP_status_codes) different from `2XY`), we will repeat the request and give up after a reasonable number of attempts. Returns _True_ on success.
    ///
    /// If you'd like to make sure that the webhook was set by you, you can specify secret data in the parameter _`secret_token`_. If specified, the request will contain a header “X-Telegram-Bot-Api-Secret-Token” with the secret token as content.
    ///
    /// > **Notes**
    /// > **1.** You will not be able to receive updates using [getUpdates](https://core.telegram.org/bots/api#getupdates) for as long as an outgoing webhook is set up.
    /// > **2.** To use a self-signed certificate, you need to upload your [public key certificate](https://core.telegram.org/bots/self-signed) using the _certificate_ parameter. Please upload it as `InputFile`; sending a String will not work.
    /// > **3.** Ports currently supported _for webhooks_: **443, 80, 88, 8443**. If you're having any trouble setting up webhooks, please check out this [amazing guide to webhooks](https://core.telegram.org/bots/webhooks).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setwebhook)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_webhook(&self, url: impl Into<String>) -> crate::Request<crate::SetWebhook> {
        crate::Request::new(self.clone(), crate::SetWebhook::new(url))
    }
    /// Use this method to remove webhook integration if you decide to switch back to [getUpdates](https://core.telegram.org/bots/api#getupdates). Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletewebhook)
    #[must_use = "requests do nothing until awaited"]
    pub fn delete_webhook(&self) -> crate::Request<crate::DeleteWebhook> {
        crate::Request::new(self.clone(), crate::DeleteWebhook::new())
    }
    /// Use this method to get the current webhook status. Requires no parameters. On success, returns a [WebhookInfo](https://core.telegram.org/bots/api#webhookinfo) object. If the bot is using [getUpdates](https://core.telegram.org/bots/api#getupdates), it will return an object with the _url_ field empty.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getwebhookinfo)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_webhook_info(&self) -> crate::Request<crate::GetWebhookInfo> {
        crate::Request::new(self.clone(), crate::GetWebhookInfo::new())
    }
    /// A simple method for testing your bot's authentication token. Requires no parameters. Returns information about the bot in the form of a [User](https://core.telegram.org/bots/api#user) object.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getme)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_me(&self) -> crate::Request<crate::GetMe> {
        crate::Request::new(self.clone(), crate::GetMe::new())
    }
    /// Use this method to log out from the cloud Bot API server before launching the bot locally. You **must** log out the bot before running it locally; otherwise, there is no guarantee that the bot will receive updates. After a successful call, you can immediately log in on a local server, but will not be able to log back in to the cloud Bot API server for 10 minutes. Returns _True_ on success. Requires no parameters.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#logout)
    #[must_use = "requests do nothing until awaited"]
    pub fn log_out(&self) -> crate::Request<crate::LogOut> {
        crate::Request::new(self.clone(), crate::LogOut::new())
    }
    /// Use this method to close the bot instance before moving it from one local server to another. You need to delete the webhook before calling this method to ensure that the bot isn't launched again after server restart. The method will return error 429 in the first 10 minutes after the bot is launched. Returns _True_ on success. Requires no parameters.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#close)
    #[must_use = "requests do nothing until awaited"]
    pub fn close(&self) -> crate::Request<crate::Close> {
        crate::Request::new(self.clone(), crate::Close::new())
    }
    /// Use this method to send text messages. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_message(
        &self,
        chat_id: impl Into<crate::Recipient>,
        text: impl Into<crate::FormattedText>,
    ) -> crate::Request<crate::SendMessage> {
        crate::Request::new(self.clone(), crate::SendMessage::new(text).chat_id(chat_id))
    }
    /// Use this method to forward messages of any kind. Service messages and messages with protected content can't be forwarded. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn forward_message(
        &self,
        chat_id: impl Into<crate::Recipient>,
        from_chat_id: impl Into<crate::Recipient>,
        message_id: impl Into<i64>,
    ) -> crate::Request<crate::ForwardMessage> {
        crate::Request::new(
            self.clone(),
            crate::ForwardMessage::new(chat_id, from_chat_id, message_id),
        )
    }
    /// Use this method to forward multiple messages of any kind. If some of the specified messages can't be found or forwarded, they are skipped. Service messages and messages with protected content can't be forwarded. Album grouping is kept for forwarded messages. On success, an Array of [MessageId](https://core.telegram.org/bots/api#messageid) of the sent messages is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#forwardmessages)
    #[must_use = "requests do nothing until awaited"]
    pub fn forward_messages(
        &self,
        chat_id: impl Into<crate::Recipient>,
        from_chat_id: impl Into<crate::Recipient>,
        message_ids: impl IntoIterator<Item = impl Into<i64>>,
    ) -> crate::Request<crate::ForwardMessages> {
        crate::Request::new(
            self.clone(),
            crate::ForwardMessages::new(chat_id, from_chat_id, message_ids),
        )
    }
    /// Use this method to copy messages of any kind. Service messages, paid media messages, giveaway messages, giveaway winners messages, invoice messages, and widget messages can't be copied. A quiz [poll](https://core.telegram.org/bots/api#poll) can be copied only if the value of the field _`correct_option_ids`_ is known to the bot. The method is analogous to the method [forwardMessage](https://core.telegram.org/bots/api#forwardmessage), but the copied message doesn't have a link to the original message. Returns the [MessageId](https://core.telegram.org/bots/api#messageid) of the sent message on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn copy_message(
        &self,
        chat_id: impl Into<crate::Recipient>,
        from_chat_id: impl Into<crate::Recipient>,
        message_id: impl Into<i64>,
    ) -> crate::Request<crate::CopyMessage> {
        crate::Request::new(
            self.clone(),
            crate::CopyMessage::new(chat_id, from_chat_id, message_id),
        )
    }
    /// Use this method to copy messages of any kind. If some of the specified messages can't be found or copied, they are skipped. Service messages, paid media messages, giveaway messages, giveaway winners messages, invoice messages, and widget messages can't be copied. A quiz [poll](https://core.telegram.org/bots/api#poll) can be copied only if the value of the field _`correct_option_ids`_ is known to the bot. The method is analogous to the method [forwardMessages](https://core.telegram.org/bots/api#forwardmessages), but the copied messages don't have a link to the original message. Album grouping is kept for copied messages. On success, an Array of [MessageId](https://core.telegram.org/bots/api#messageid) of the sent messages is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#copymessages)
    #[must_use = "requests do nothing until awaited"]
    pub fn copy_messages(
        &self,
        chat_id: impl Into<crate::Recipient>,
        from_chat_id: impl Into<crate::Recipient>,
        message_ids: impl IntoIterator<Item = impl Into<i64>>,
    ) -> crate::Request<crate::CopyMessages> {
        crate::Request::new(
            self.clone(),
            crate::CopyMessages::new(chat_id, from_chat_id, message_ids),
        )
    }
    /// Use this method to send photos. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendphoto)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_photo(
        &self,
        chat_id: impl Into<crate::Recipient>,
        photo: impl Into<crate::InputFile>,
    ) -> crate::Request<crate::SendPhoto> {
        crate::Request::new(self.clone(), crate::SendPhoto::new(photo).chat_id(chat_id))
    }
    /// Use this method to send live photos. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlivephoto)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_live_photo(
        &self,
        chat_id: impl Into<crate::Recipient>,
        live_photo: impl Into<crate::InputFile>,
        photo: impl Into<crate::InputFile>,
    ) -> crate::Request<crate::SendLivePhoto> {
        crate::Request::new(
            self.clone(),
            crate::SendLivePhoto::new(live_photo, photo).chat_id(chat_id),
        )
    }
    /// Use this method to send audio files, if you want Telegram clients to display them in the music player. Your audio must be in the .MP3 or .M4A format. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send audio files of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// For sending voice messages, use the [sendVoice](https://core.telegram.org/bots/api#sendvoice) method instead.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendaudio)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_audio(
        &self,
        chat_id: impl Into<crate::Recipient>,
        audio: impl Into<crate::InputFile>,
    ) -> crate::Request<crate::SendAudio> {
        crate::Request::new(self.clone(), crate::SendAudio::new(audio).chat_id(chat_id))
    }
    /// Use this method to send general files. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send files of any type of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddocument)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_document(
        &self,
        chat_id: impl Into<crate::Recipient>,
        document: impl Into<crate::InputFile>,
    ) -> crate::Request<crate::SendDocument> {
        crate::Request::new(
            self.clone(),
            crate::SendDocument::new(document).chat_id(chat_id),
        )
    }
    /// Use this method to send video files; Telegram clients support MPEG4 videos (other formats may be sent as [Document](https://core.telegram.org/bots/api#document)). On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send video files of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideo)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_video(
        &self,
        chat_id: impl Into<crate::Recipient>,
        video: impl Into<crate::InputFile>,
    ) -> crate::Request<crate::SendVideo> {
        crate::Request::new(self.clone(), crate::SendVideo::new(video).chat_id(chat_id))
    }
    /// Use this method to send animation files (GIF or H.264/MPEG-4 AVC video without sound). On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send animation files of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendanimation)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_animation(
        &self,
        chat_id: impl Into<crate::Recipient>,
        animation: impl Into<crate::InputFile>,
    ) -> crate::Request<crate::SendAnimation> {
        crate::Request::new(
            self.clone(),
            crate::SendAnimation::new(animation).chat_id(chat_id),
        )
    }
    /// Use this method to send audio files, if you want Telegram clients to display the file as a playable voice message. For this to work, your audio must be in an .OGG file encoded with OPUS, or in .MP3 format, or in .M4A format (other formats may be sent as [Audio](https://core.telegram.org/bots/api#audio) or [Document](https://core.telegram.org/bots/api#document)). On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned. Bots can currently send voice messages of up to 50 MB in size; this limit may be changed in the future.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvoice)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_voice(
        &self,
        chat_id: impl Into<crate::Recipient>,
        voice: impl Into<crate::InputFile>,
    ) -> crate::Request<crate::SendVoice> {
        crate::Request::new(self.clone(), crate::SendVoice::new(voice).chat_id(chat_id))
    }
    /// Use this method to send a rounded square MPEG4 video up to 1 minute long. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvideonote)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_video_note(
        &self,
        chat_id: impl Into<crate::Recipient>,
        video_note: impl Into<crate::InputFile>,
    ) -> crate::Request<crate::SendVideoNote> {
        crate::Request::new(
            self.clone(),
            crate::SendVideoNote::new(video_note).chat_id(chat_id),
        )
    }
    /// Use this method to send a message with an [HTML widget](https://core.telegram.org/bots/widgets). Currently, in the production environment, widgets can be sent only to private chats, and sent widgets automatically have protected content and therefore can't be forwarded. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendwidget)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_widget(
        &self,
        chat_id: impl Into<crate::Recipient>,
        html: impl Into<String>,
    ) -> crate::Request<crate::SendWidget> {
        crate::Request::new(self.clone(), crate::SendWidget::new(chat_id, html))
    }
    /// Use this method to resend a shared widget created by the bot. Currently, in the production environment, widgets can be sent only to private chats, and sent widgets automatically have protected content and therefore can't be forwarded. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsharedwidget)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_shared_widget(
        &self,
        chat_id: impl Into<crate::Recipient>,
        widget_id: impl Into<String>,
    ) -> crate::Request<crate::SendSharedWidget> {
        crate::Request::new(
            self.clone(),
            crate::SendSharedWidget::new(chat_id, widget_id),
        )
    }
    /// Use this method to send paid media. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpaidmedia)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_paid_media(
        &self,
        chat_id: impl Into<crate::Recipient>,
        star_count: impl Into<i64>,
        media: impl IntoIterator<Item = impl Into<crate::InputPaidMedia>>,
    ) -> crate::Request<crate::SendPaidMedia> {
        crate::Request::new(
            self.clone(),
            crate::SendPaidMedia::new(chat_id, star_count, media),
        )
    }
    /// Use this method to send a group of photos, live photos, videos, documents or audios as an album. Documents and audio files can only be grouped in an album with messages of the same type. On success, an Array of [Message](https://core.telegram.org/bots/api#message) objects that were sent is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmediagroup)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_media_group(
        &self,
        chat_id: impl Into<crate::Recipient>,
        media: impl IntoIterator<Item = impl Into<crate::SendMediaGroupMedia>>,
    ) -> crate::Request<crate::SendMediaGroup> {
        crate::Request::new(self.clone(), crate::SendMediaGroup::new(chat_id, media))
    }
    /// Use this method to send a point on the map. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendlocation)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_location(
        &self,
        chat_id: impl Into<crate::Recipient>,
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
    ) -> crate::Request<crate::SendLocation> {
        crate::Request::new(
            self.clone(),
            crate::SendLocation::new(latitude, longitude).chat_id(chat_id),
        )
    }
    /// Use this method to send information about a venue. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendvenue)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_venue(
        &self,
        chat_id: impl Into<crate::Recipient>,
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> crate::Request<crate::SendVenue> {
        crate::Request::new(
            self.clone(),
            crate::SendVenue::new(latitude, longitude, title, address).chat_id(chat_id),
        )
    }
    /// Use this method to send phone contacts. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendcontact)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_contact(
        &self,
        chat_id: impl Into<crate::Recipient>,
        phone_number: impl Into<String>,
        first_name: impl Into<String>,
    ) -> crate::Request<crate::SendContact> {
        crate::Request::new(
            self.clone(),
            crate::SendContact::new(phone_number, first_name).chat_id(chat_id),
        )
    }
    /// Use this method to send a native poll. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendpoll)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_poll(
        &self,
        chat_id: impl Into<crate::Recipient>,
        question: impl Into<crate::FormattedText>,
        options: impl IntoIterator<Item = impl Into<crate::InputPollOption>>,
    ) -> crate::Request<crate::SendPoll> {
        crate::Request::new(
            self.clone(),
            crate::SendPoll::new(chat_id, question, options),
        )
    }
    /// Use this method to send a checklist on behalf of a connected business account. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchecklist)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_checklist(
        &self,
        business_connection_id: impl Into<String>,
        chat_id: impl Into<crate::Recipient>,
        checklist: impl Into<crate::InputChecklist>,
    ) -> crate::Request<crate::SendChecklist> {
        crate::Request::new(
            self.clone(),
            crate::SendChecklist::new(business_connection_id, chat_id, checklist),
        )
    }
    /// Use this method to send an animated emoji that will display a random value. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#senddice)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_dice(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::SendDice> {
        crate::Request::new(self.clone(), crate::SendDice::new(chat_id))
    }
    /// Use this method to stream a partial message to a user while the message is being generated. Note that the streamed draft is ephemeral and acts as a temporary 30-second preview - once the output is finalized, you **must** call [sendMessage](https://core.telegram.org/bots/api#sendmessage) with the complete message to persist it in the user's chat. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendmessagedraft)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_message_draft(
        &self,
        chat_id: impl Into<crate::ChatId>,
        draft_id: impl Into<i64>,
    ) -> crate::Request<crate::SendMessageDraft> {
        crate::Request::new(
            self.clone(),
            crate::SendMessageDraft::new(chat_id, draft_id),
        )
    }
    /// Use this method when you need to tell the user that something is happening on the bot's side. The status is set for 5 seconds or less (when a message arrives from your bot, Telegram clients clear its typing status). Returns _True_ on success.
    ///
    /// > Example: The [ImageBot](https://t.me/imagebot) needs some time to process a request and upload the image. Instead of sending a text message along the lines of “Retrieving image, please wait…”, the bot may use [sendChatAction](https://core.telegram.org/bots/api#sendchataction) with _action_ = _`upload_photo`_. The user will see a “sending photo” status for the bot.
    ///
    /// We only recommend using this method when a response from the bot will take a **noticeable** amount of time to arrive.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchataction)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_chat_action(
        &self,
        chat_id: impl Into<crate::Recipient>,
        action: impl Into<crate::ChatAction>,
    ) -> crate::Request<crate::SendChatAction> {
        crate::Request::new(self.clone(), crate::SendChatAction::new(chat_id, action))
    }
    /// Use this method to change the chosen reactions on a message. Service messages of some types can't be reacted to. Automatically forwarded messages from a channel to its discussion group have the same available reactions as messages in the channel. Bots can't use paid reactions. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmessagereaction)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_message_reaction(
        &self,
        chat_id: impl Into<crate::Recipient>,
        message_id: impl Into<i64>,
    ) -> crate::Request<crate::SetMessageReaction> {
        crate::Request::new(
            self.clone(),
            crate::SetMessageReaction::new(chat_id, message_id),
        )
    }
    /// Use this method to get a list of profile pictures for a user. Returns a [UserProfilePhotos](https://core.telegram.org/bots/api#userprofilephotos) object.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getuserprofilephotos)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_user_profile_photos(
        &self,
        user_id: impl Into<crate::UserId>,
    ) -> crate::Request<crate::GetUserProfilePhotos> {
        crate::Request::new(self.clone(), crate::GetUserProfilePhotos::new(user_id))
    }
    /// Use this method to get a list of profile audios for a user. Returns a [UserProfileAudios](https://core.telegram.org/bots/api#userprofileaudios) object.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getuserprofileaudios)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_user_profile_audios(
        &self,
        user_id: impl Into<crate::UserId>,
    ) -> crate::Request<crate::GetUserProfileAudios> {
        crate::Request::new(self.clone(), crate::GetUserProfileAudios::new(user_id))
    }
    /// Changes the emoji status for a given user that previously allowed the bot to manage their emoji status via the Mini App method [requestEmojiStatusAccess](https://core.telegram.org/bots/webapps#initializing-mini-apps). Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setuseremojistatus)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_user_emoji_status(
        &self,
        user_id: impl Into<crate::UserId>,
    ) -> crate::Request<crate::SetUserEmojiStatus> {
        crate::Request::new(self.clone(), crate::SetUserEmojiStatus::new(user_id))
    }
    /// Use this method to get basic information about a file and prepare it for downloading. For the moment, bots can download files of up to 20MB in size. On success, a [File](https://core.telegram.org/bots/api#file) object is returned. The file can then be downloaded via the link `https://api.telegram.org/file/bot<token>/<file_path>`, where `<file_path>` is taken from the response. It is guaranteed that the link will be valid for at least 1 hour. When the link expires, a new one can be requested by calling [getFile](https://core.telegram.org/bots/api#getfile) again.
    ///
    /// **Note:** This function may not preserve the original file name and MIME type. You should save the file's MIME type and name (if available) when the File object is received.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getfile)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_file(&self, file_id: impl Into<String>) -> crate::Request<crate::GetFile> {
        crate::Request::new(self.clone(), crate::GetFile::new(file_id))
    }
    /// Use this method to ban a user in a group, a supergroup or a channel. In the case of supergroups and channels, the user will not be able to return to the chat on their own using invite links, etc., unless [unbanned](https://core.telegram.org/bots/api#unbanchatmember) first. The bot must be an administrator in the chat for this to work and must have the appropriate administrator rights. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#banchatmember)
    #[must_use = "requests do nothing until awaited"]
    pub fn ban_chat_member(
        &self,
        chat_id: impl Into<crate::Recipient>,
        user_id: impl Into<crate::UserId>,
    ) -> crate::Request<crate::BanChatMember> {
        crate::Request::new(self.clone(), crate::BanChatMember::new(chat_id, user_id))
    }
    /// Use this method to unban a previously banned user in a supergroup or channel. The user will **not** return to the group or channel automatically, but will be able to join via link, etc. The bot must be an administrator for this to work. By default, this method guarantees that after the call the user is not a member of the chat, but will be able to join it. So if the user is a member of the chat they will also be **removed** from the chat. If you don't want this, use the parameter _`only_if_banned`_. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unbanchatmember)
    #[must_use = "requests do nothing until awaited"]
    pub fn unban_chat_member(
        &self,
        chat_id: impl Into<crate::Recipient>,
        user_id: impl Into<crate::UserId>,
    ) -> crate::Request<crate::UnbanChatMember> {
        crate::Request::new(self.clone(), crate::UnbanChatMember::new(chat_id, user_id))
    }
    /// Use this method to restrict a user in a supergroup. The bot must be an administrator in the supergroup for this to work and must have the appropriate administrator rights. Pass _True_ for all permissions to lift restrictions from a user. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#restrictchatmember)
    #[must_use = "requests do nothing until awaited"]
    pub fn restrict_chat_member(
        &self,
        chat_id: impl Into<crate::Recipient>,
        user_id: impl Into<crate::UserId>,
        permissions: impl Into<crate::ChatPermissions>,
    ) -> crate::Request<crate::RestrictChatMember> {
        crate::Request::new(
            self.clone(),
            crate::RestrictChatMember::new(chat_id, user_id, permissions),
        )
    }
    /// Use this method to promote or demote a user in a supergroup or a channel. The bot must be an administrator in the chat for this to work and must have the appropriate administrator rights. Pass _False_ for all boolean parameters to demote a user. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#promotechatmember)
    #[must_use = "requests do nothing until awaited"]
    pub fn promote_chat_member(
        &self,
        chat_id: impl Into<crate::Recipient>,
        user_id: impl Into<crate::UserId>,
    ) -> crate::Request<crate::PromoteChatMember> {
        crate::Request::new(
            self.clone(),
            crate::PromoteChatMember::new(chat_id, user_id),
        )
    }
    /// Use this method to set a custom title for an administrator in a supergroup promoted by the bot. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatadministratorcustomtitle)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_chat_administrator_custom_title(
        &self,
        chat_id: impl Into<crate::Recipient>,
        user_id: impl Into<crate::UserId>,
        custom_title: impl Into<String>,
    ) -> crate::Request<crate::SetChatAdministratorCustomTitle> {
        crate::Request::new(
            self.clone(),
            crate::SetChatAdministratorCustomTitle::new(chat_id, user_id, custom_title),
        )
    }
    /// Use this method to set a tag for a regular member in a group or a supergroup. The bot must be an administrator in the chat for this to work and must have the _`can_manage_tags`_ administrator right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatmembertag)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_chat_member_tag(
        &self,
        chat_id: impl Into<crate::Recipient>,
        user_id: impl Into<crate::UserId>,
    ) -> crate::Request<crate::SetChatMemberTag> {
        crate::Request::new(self.clone(), crate::SetChatMemberTag::new(chat_id, user_id))
    }
    /// Use this method to ban a channel chat in a supergroup or a channel. Until the chat is [unbanned](https://core.telegram.org/bots/api#unbanchatsenderchat), the owner of the banned chat won't be able to send messages on behalf of **any of their channels**. The bot must be an administrator in the supergroup or channel for this to work and must have the appropriate administrator rights. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#banchatsenderchat)
    #[must_use = "requests do nothing until awaited"]
    pub fn ban_chat_sender_chat(
        &self,
        chat_id: impl Into<crate::Recipient>,
        sender_chat_id: impl Into<crate::ChatId>,
    ) -> crate::Request<crate::BanChatSenderChat> {
        crate::Request::new(
            self.clone(),
            crate::BanChatSenderChat::new(chat_id, sender_chat_id),
        )
    }
    /// Use this method to unban a previously banned channel chat in a supergroup or channel. The bot must be an administrator for this to work and must have the appropriate administrator rights. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unbanchatsenderchat)
    #[must_use = "requests do nothing until awaited"]
    pub fn unban_chat_sender_chat(
        &self,
        chat_id: impl Into<crate::Recipient>,
        sender_chat_id: impl Into<crate::ChatId>,
    ) -> crate::Request<crate::UnbanChatSenderChat> {
        crate::Request::new(
            self.clone(),
            crate::UnbanChatSenderChat::new(chat_id, sender_chat_id),
        )
    }
    /// Use this method to set default chat permissions for all members. The bot must be an administrator in the group or a supergroup for this to work and must have the _`can_restrict_members`_ administrator right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatpermissions)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_chat_permissions(
        &self,
        chat_id: impl Into<crate::Recipient>,
        permissions: impl Into<crate::ChatPermissions>,
    ) -> crate::Request<crate::SetChatPermissions> {
        crate::Request::new(
            self.clone(),
            crate::SetChatPermissions::new(chat_id, permissions),
        )
    }
    /// Use this method to generate a new primary invite link for a chat; any previously generated primary link is revoked. The bot must be an administrator in the chat for this to work and must have the appropriate administrator rights. Returns the new invite link as _String_ on success.
    ///
    /// > Note: Each administrator in a chat generates their own invite links. Bots can't use invite links generated by other administrators. If you want your bot to work with invite links, it will need to generate its own link using [exportChatInviteLink](https://core.telegram.org/bots/api#exportchatinvitelink) or by calling the [getChat](https://core.telegram.org/bots/api#getchat) method. If your bot needs to generate a new primary invite link replacing its previous one, use [exportChatInviteLink](https://core.telegram.org/bots/api#exportchatinvitelink) again.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#exportchatinvitelink)
    #[must_use = "requests do nothing until awaited"]
    pub fn export_chat_invite_link(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::ExportChatInviteLink> {
        crate::Request::new(self.clone(), crate::ExportChatInviteLink::new(chat_id))
    }
    /// Use this method to create an additional invite link for a chat. The bot must be an administrator in the chat for this to work and must have the appropriate administrator rights. The link can be revoked using the method [revokeChatInviteLink](https://core.telegram.org/bots/api#revokechatinvitelink). Returns the new invite link as a [ChatInviteLink](https://core.telegram.org/bots/api#chatinvitelink) object.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createchatinvitelink)
    #[must_use = "requests do nothing until awaited"]
    pub fn create_chat_invite_link(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::CreateChatInviteLink> {
        crate::Request::new(self.clone(), crate::CreateChatInviteLink::new(chat_id))
    }
    /// Use this method to edit a non-primary invite link created by the bot. The bot must be an administrator in the chat for this to work and must have the appropriate administrator rights. Returns the edited invite link as a [ChatInviteLink](https://core.telegram.org/bots/api#chatinvitelink) object.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editchatinvitelink)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_chat_invite_link(
        &self,
        chat_id: impl Into<crate::Recipient>,
        invite_link: impl Into<String>,
    ) -> crate::Request<crate::EditChatInviteLink> {
        crate::Request::new(
            self.clone(),
            crate::EditChatInviteLink::new(chat_id, invite_link),
        )
    }
    /// Use this method to create a [subscription invite link](https://telegram.org/blog/superchannels-star-reactions-subscriptions#star-subscriptions) for a channel chat. The bot must have the _`can_invite_users`_ administrator right. The link can be edited using the method [editChatSubscriptionInviteLink](https://core.telegram.org/bots/api#editchatsubscriptioninvitelink) or revoked using the method [revokeChatInviteLink](https://core.telegram.org/bots/api#revokechatinvitelink). Returns the new invite link as a [ChatInviteLink](https://core.telegram.org/bots/api#chatinvitelink) object.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createchatsubscriptioninvitelink)
    #[must_use = "requests do nothing until awaited"]
    pub fn create_chat_subscription_invite_link(
        &self,
        chat_id: impl Into<crate::Recipient>,
        subscription_period: impl Into<i64>,
        subscription_price: impl Into<i64>,
    ) -> crate::Request<crate::CreateChatSubscriptionInviteLink> {
        crate::Request::new(
            self.clone(),
            crate::CreateChatSubscriptionInviteLink::new(
                chat_id,
                subscription_period,
                subscription_price,
            ),
        )
    }
    /// Use this method to edit a subscription invite link created by the bot. The bot must have the _`can_invite_users`_ administrator right. Returns the edited invite link as a [ChatInviteLink](https://core.telegram.org/bots/api#chatinvitelink) object.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editchatsubscriptioninvitelink)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_chat_subscription_invite_link(
        &self,
        chat_id: impl Into<crate::Recipient>,
        invite_link: impl Into<String>,
    ) -> crate::Request<crate::EditChatSubscriptionInviteLink> {
        crate::Request::new(
            self.clone(),
            crate::EditChatSubscriptionInviteLink::new(chat_id, invite_link),
        )
    }
    /// Use this method to revoke an invite link created by the bot. If the primary link is revoked, a new link is automatically generated. The bot must be an administrator in the chat for this to work and must have the appropriate administrator rights. Returns the revoked invite link as a [ChatInviteLink](https://core.telegram.org/bots/api#chatinvitelink) object.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#revokechatinvitelink)
    #[must_use = "requests do nothing until awaited"]
    pub fn revoke_chat_invite_link(
        &self,
        chat_id: impl Into<crate::Recipient>,
        invite_link: impl Into<String>,
    ) -> crate::Request<crate::RevokeChatInviteLink> {
        crate::Request::new(
            self.clone(),
            crate::RevokeChatInviteLink::new(chat_id, invite_link),
        )
    }
    /// Use this method to approve a chat join request. The bot must be an administrator in the chat for this to work and must have the _`can_invite_users`_ administrator right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#approvechatjoinrequest)
    #[must_use = "requests do nothing until awaited"]
    pub fn approve_chat_join_request(
        &self,
        chat_id: impl Into<crate::Recipient>,
        user_id: impl Into<crate::UserId>,
    ) -> crate::Request<crate::ApproveChatJoinRequest> {
        crate::Request::new(
            self.clone(),
            crate::ApproveChatJoinRequest::new(chat_id, user_id),
        )
    }
    /// Use this method to decline a chat join request. The bot must be an administrator in the chat for this to work and must have the _`can_invite_users`_ administrator right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#declinechatjoinrequest)
    #[must_use = "requests do nothing until awaited"]
    pub fn decline_chat_join_request(
        &self,
        chat_id: impl Into<crate::Recipient>,
        user_id: impl Into<crate::UserId>,
    ) -> crate::Request<crate::DeclineChatJoinRequest> {
        crate::Request::new(
            self.clone(),
            crate::DeclineChatJoinRequest::new(chat_id, user_id),
        )
    }
    /// Use this method to process a received chat join request query. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerchatjoinrequestquery)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_chat_join_request_query(
        &self,
        chat_join_request_query_id: impl Into<String>,
        result: impl Into<crate::AnswerChatJoinRequestQueryResult>,
    ) -> crate::Request<crate::AnswerChatJoinRequestQuery> {
        crate::Request::new(
            self.clone(),
            crate::AnswerChatJoinRequestQuery::new(chat_join_request_query_id, result),
        )
    }
    /// Use this method to process a received chat join request query by showing a Mini App to the user before deciding the outcome. Call [answerChatJoinRequestQuery](https://core.telegram.org/bots/api#answerchatjoinrequestquery) to resolve the join request query based on the user interaction with the Mini App. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendchatjoinrequestwebapp)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_chat_join_request_web_app(
        &self,
        chat_join_request_query_id: impl Into<String>,
        web_app_url: impl Into<String>,
    ) -> crate::Request<crate::SendChatJoinRequestWebApp> {
        crate::Request::new(
            self.clone(),
            crate::SendChatJoinRequestWebApp::new(chat_join_request_query_id, web_app_url),
        )
    }
    /// Use this method to set a new profile photo for the chat. Photos can't be changed for private chats. The bot must be an administrator in the chat for this to work and must have the appropriate administrator rights. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatphoto)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_chat_photo(
        &self,
        chat_id: impl Into<crate::Recipient>,
        photo: impl Into<crate::InputFile>,
    ) -> crate::Request<crate::SetChatPhoto> {
        crate::Request::new(self.clone(), crate::SetChatPhoto::new(chat_id, photo))
    }
    /// Use this method to delete a chat photo. Photos can't be changed for private chats. The bot must be an administrator in the chat for this to work and must have the appropriate administrator rights. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletechatphoto)
    #[must_use = "requests do nothing until awaited"]
    pub fn delete_chat_photo(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::DeleteChatPhoto> {
        crate::Request::new(self.clone(), crate::DeleteChatPhoto::new(chat_id))
    }
    /// Use this method to change the title of a chat. Titles can't be changed for private chats. The bot must be an administrator in the chat for this to work and must have the appropriate administrator rights. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchattitle)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_chat_title(
        &self,
        chat_id: impl Into<crate::Recipient>,
        title: impl Into<String>,
    ) -> crate::Request<crate::SetChatTitle> {
        crate::Request::new(self.clone(), crate::SetChatTitle::new(chat_id, title))
    }
    /// Use this method to change the description of a group, a supergroup or a channel. The bot must be an administrator in the chat for this to work and must have the appropriate administrator rights. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatdescription)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_chat_description(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::SetChatDescription> {
        crate::Request::new(self.clone(), crate::SetChatDescription::new(chat_id))
    }
    /// Use this method to add a message to the list of pinned messages in a chat. In private chats and channel direct messages chats, all non-service messages can be pinned. Conversely, the bot must be an administrator with the '`can_pin_messages`' right or the '`can_edit_messages`' right to pin messages in groups and channels respectively. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#pinchatmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn pin_chat_message(
        &self,
        chat_id: impl Into<crate::Recipient>,
        message_id: impl Into<i64>,
    ) -> crate::Request<crate::PinChatMessage> {
        crate::Request::new(
            self.clone(),
            crate::PinChatMessage::new(chat_id, message_id),
        )
    }
    /// Use this method to remove a message from the list of pinned messages in a chat. In private chats and channel direct messages chats, all messages can be unpinned. Conversely, the bot must be an administrator with the '`can_pin_messages`' right or the '`can_edit_messages`' right to unpin messages in groups and channels respectively. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unpinchatmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn unpin_chat_message(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::UnpinChatMessage> {
        crate::Request::new(self.clone(), crate::UnpinChatMessage::new(chat_id))
    }
    /// Use this method to clear the list of pinned messages in a chat. In private chats and channel direct messages chats, no additional rights are required to unpin all pinned messages. Conversely, the bot must be an administrator with the '`can_pin_messages`' right or the '`can_edit_messages`' right to unpin all pinned messages in groups and channels respectively. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unpinallchatmessages)
    #[must_use = "requests do nothing until awaited"]
    pub fn unpin_all_chat_messages(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::UnpinAllChatMessages> {
        crate::Request::new(self.clone(), crate::UnpinAllChatMessages::new(chat_id))
    }
    /// Use this method for your bot to leave a group, supergroup or channel. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#leavechat)
    #[must_use = "requests do nothing until awaited"]
    pub fn leave_chat(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::LeaveChat> {
        crate::Request::new(self.clone(), crate::LeaveChat::new(chat_id))
    }
    /// Use this method to get up-to-date information about the chat. Returns a [ChatFullInfo](https://core.telegram.org/bots/api#chatfullinfo) object on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchat)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_chat(&self, chat_id: impl Into<crate::Recipient>) -> crate::Request<crate::GetChat> {
        crate::Request::new(self.clone(), crate::GetChat::new(chat_id))
    }
    /// Use this method to get a list of administrators in a chat. Returns an Array of [ChatMember](https://core.telegram.org/bots/api#chatmember) objects.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatadministrators)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_chat_administrators(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::GetChatAdministrators> {
        crate::Request::new(self.clone(), crate::GetChatAdministrators::new(chat_id))
    }
    /// Use this method to get the number of members in a chat. Returns _Integer_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatmembercount)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_chat_member_count(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::GetChatMemberCount> {
        crate::Request::new(self.clone(), crate::GetChatMemberCount::new(chat_id))
    }
    /// Use this method to get information about a member of a chat. The method is only guaranteed to work for other users if the bot is an administrator in the chat. Returns a [ChatMember](https://core.telegram.org/bots/api#chatmember) object on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatmember)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_chat_member(
        &self,
        chat_id: impl Into<crate::Recipient>,
        user_id: impl Into<crate::UserId>,
    ) -> crate::Request<crate::GetChatMember> {
        crate::Request::new(self.clone(), crate::GetChatMember::new(chat_id, user_id))
    }
    /// Use this method to get the list of backdrops, which can be used as the background of a theme of the screen for sharing a link to a user or a chat. Requires no parameters. Returns a [ChatShareThemeBackdrops](https://core.telegram.org/bots/api#chatsharethemebackdrops) object.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatsharethemebackdrops)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_chat_share_theme_backdrops(
        &self,
    ) -> crate::Request<crate::GetChatShareThemeBackdrops> {
        crate::Request::new(self.clone(), crate::GetChatShareThemeBackdrops::new())
    }
    /// Use this method to get the last messages from the personal chat (i.e., the chat currently added to their profile) of a given user. On success, an Array of [Message](https://core.telegram.org/bots/api#message) objects is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getuserpersonalchatmessages)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_user_personal_chat_messages(
        &self,
        user_id: impl Into<crate::UserId>,
        limit: impl Into<i64>,
    ) -> crate::Request<crate::GetUserPersonalChatMessages> {
        crate::Request::new(
            self.clone(),
            crate::GetUserPersonalChatMessages::new(user_id, limit),
        )
    }
    /// Use this method to set a new group sticker set for a supergroup. The bot must be an administrator in the chat for this to work and must have the appropriate administrator rights. Use the field _`can_set_sticker_set`_ optionally returned in [getChat](https://core.telegram.org/bots/api#getchat) requests to check if the bot can use this method. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatstickerset)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_chat_sticker_set(
        &self,
        chat_id: impl Into<crate::Recipient>,
        sticker_set_name: impl Into<String>,
    ) -> crate::Request<crate::SetChatStickerSet> {
        crate::Request::new(
            self.clone(),
            crate::SetChatStickerSet::new(chat_id, sticker_set_name),
        )
    }
    /// Use this method to delete a group sticker set from a supergroup. The bot must be an administrator in the chat for this to work and must have the appropriate administrator rights. Use the field _`can_set_sticker_set`_ optionally returned in [getChat](https://core.telegram.org/bots/api#getchat) requests to check if the bot can use this method. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletechatstickerset)
    #[must_use = "requests do nothing until awaited"]
    pub fn delete_chat_sticker_set(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::DeleteChatStickerSet> {
        crate::Request::new(self.clone(), crate::DeleteChatStickerSet::new(chat_id))
    }
    /// Use this method to get custom emoji stickers, which can be used as a forum topic icon by any user. Requires no parameters. Returns an Array of [Sticker](https://core.telegram.org/bots/api#sticker) objects.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getforumtopiciconstickers)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_forum_topic_icon_stickers(
        &self,
    ) -> crate::Request<crate::GetForumTopicIconStickers> {
        crate::Request::new(self.clone(), crate::GetForumTopicIconStickers::new())
    }
    /// Use this method to create a topic in a forum supergroup chat or a private chat with a user. In the case of a supergroup chat the bot must be an administrator in the chat for this to work and must have the _`can_manage_topics`_ administrator right. In the case of a private chat, a link to the topic can be created in the format `https://t.me/<bot_username>/<message_thread_id>`; the link opens the topic only for the user. Returns information about the created topic as a [ForumTopic](https://core.telegram.org/bots/api#forumtopic) object.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createforumtopic)
    #[must_use = "requests do nothing until awaited"]
    pub fn create_forum_topic(
        &self,
        chat_id: impl Into<crate::Recipient>,
        name: impl Into<String>,
    ) -> crate::Request<crate::CreateForumTopic> {
        crate::Request::new(self.clone(), crate::CreateForumTopic::new(chat_id, name))
    }
    /// Use this method to edit the name and icon of a topic in a forum supergroup chat or a private chat with a user. In the case of a supergroup chat the bot must be an administrator in the chat for this to work and must have the _`can_manage_topics`_ administrator right, unless it is the creator of the topic. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editforumtopic)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_forum_topic(
        &self,
        chat_id: impl Into<crate::Recipient>,
        message_thread_id: impl Into<i64>,
    ) -> crate::Request<crate::EditForumTopic> {
        crate::Request::new(
            self.clone(),
            crate::EditForumTopic::new(chat_id, message_thread_id),
        )
    }
    /// Use this method to close an open topic in a forum supergroup chat. The bot must be an administrator in the chat for this to work and must have the _`can_manage_topics`_ administrator right, unless it is the creator of the topic. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#closeforumtopic)
    #[must_use = "requests do nothing until awaited"]
    pub fn close_forum_topic(
        &self,
        chat_id: impl Into<crate::Recipient>,
        message_thread_id: impl Into<i64>,
    ) -> crate::Request<crate::CloseForumTopic> {
        crate::Request::new(
            self.clone(),
            crate::CloseForumTopic::new(chat_id, message_thread_id),
        )
    }
    /// Use this method to reopen a closed topic in a forum supergroup chat. The bot must be an administrator in the chat for this to work and must have the _`can_manage_topics`_ administrator right, unless it is the creator of the topic. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reopenforumtopic)
    #[must_use = "requests do nothing until awaited"]
    pub fn reopen_forum_topic(
        &self,
        chat_id: impl Into<crate::Recipient>,
        message_thread_id: impl Into<i64>,
    ) -> crate::Request<crate::ReopenForumTopic> {
        crate::Request::new(
            self.clone(),
            crate::ReopenForumTopic::new(chat_id, message_thread_id),
        )
    }
    /// Use this method to delete a forum topic along with all its messages in a forum supergroup chat or a private chat with a user. In the case of a supergroup chat the bot must be an administrator in the chat for this to work and must have the _`can_delete_messages`_ administrator right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deleteforumtopic)
    #[must_use = "requests do nothing until awaited"]
    pub fn delete_forum_topic(
        &self,
        chat_id: impl Into<crate::Recipient>,
        message_thread_id: impl Into<i64>,
    ) -> crate::Request<crate::DeleteForumTopic> {
        crate::Request::new(
            self.clone(),
            crate::DeleteForumTopic::new(chat_id, message_thread_id),
        )
    }
    /// Use this method to clear the list of pinned messages in a forum topic in a forum supergroup chat or a private chat with a user. In the case of a supergroup chat the bot must be an administrator in the chat for this to work and must have the _`can_pin_messages`_ administrator right in the supergroup. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unpinallforumtopicmessages)
    #[must_use = "requests do nothing until awaited"]
    pub fn unpin_all_forum_topic_messages(
        &self,
        chat_id: impl Into<crate::Recipient>,
        message_thread_id: impl Into<i64>,
    ) -> crate::Request<crate::UnpinAllForumTopicMessages> {
        crate::Request::new(
            self.clone(),
            crate::UnpinAllForumTopicMessages::new(chat_id, message_thread_id),
        )
    }
    /// Use this method to edit the name of the 'General' topic in a forum supergroup chat. The bot must be an administrator in the chat for this to work and must have the _`can_manage_topics`_ administrator right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editgeneralforumtopic)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_general_forum_topic(
        &self,
        chat_id: impl Into<crate::Recipient>,
        name: impl Into<String>,
    ) -> crate::Request<crate::EditGeneralForumTopic> {
        crate::Request::new(
            self.clone(),
            crate::EditGeneralForumTopic::new(chat_id, name),
        )
    }
    /// Use this method to close an open 'General' topic in a forum supergroup chat. The bot must be an administrator in the chat for this to work and must have the _`can_manage_topics`_ administrator right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#closegeneralforumtopic)
    #[must_use = "requests do nothing until awaited"]
    pub fn close_general_forum_topic(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::CloseGeneralForumTopic> {
        crate::Request::new(self.clone(), crate::CloseGeneralForumTopic::new(chat_id))
    }
    /// Use this method to reopen a closed 'General' topic in a forum supergroup chat. The bot must be an administrator in the chat for this to work and must have the _`can_manage_topics`_ administrator right. The topic will be automatically unhidden if it was hidden. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#reopengeneralforumtopic)
    #[must_use = "requests do nothing until awaited"]
    pub fn reopen_general_forum_topic(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::ReopenGeneralForumTopic> {
        crate::Request::new(self.clone(), crate::ReopenGeneralForumTopic::new(chat_id))
    }
    /// Use this method to hide the 'General' topic in a forum supergroup chat. The bot must be an administrator in the chat for this to work and must have the _`can_manage_topics`_ administrator right. The topic will be automatically closed if it was open. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#hidegeneralforumtopic)
    #[must_use = "requests do nothing until awaited"]
    pub fn hide_general_forum_topic(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::HideGeneralForumTopic> {
        crate::Request::new(self.clone(), crate::HideGeneralForumTopic::new(chat_id))
    }
    /// Use this method to unhide the 'General' topic in a forum supergroup chat. The bot must be an administrator in the chat for this to work and must have the _`can_manage_topics`_ administrator right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unhidegeneralforumtopic)
    #[must_use = "requests do nothing until awaited"]
    pub fn unhide_general_forum_topic(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::UnhideGeneralForumTopic> {
        crate::Request::new(self.clone(), crate::UnhideGeneralForumTopic::new(chat_id))
    }
    /// Use this method to clear the list of pinned messages in a General forum topic. The bot must be an administrator in the chat for this to work and must have the _`can_pin_messages`_ administrator right in the supergroup. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#unpinallgeneralforumtopicmessages)
    #[must_use = "requests do nothing until awaited"]
    pub fn unpin_all_general_forum_topic_messages(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::UnpinAllGeneralForumTopicMessages> {
        crate::Request::new(
            self.clone(),
            crate::UnpinAllGeneralForumTopicMessages::new(chat_id),
        )
    }
    /// Use this method to send answers to callback queries sent from [inline keyboards](https://core.telegram.org/bots/features#inline-keyboards) or [rich messages](https://core.telegram.org/bots/api#richmessage). The answer will be displayed to the user as a notification at the top of the chat screen or as an alert. On success, _True_ is returned.
    ///
    /// > Alternatively, the user can be redirected to the specified Game URL. For this option to work, you must first create a game for your bot via [@BotFather](https://t.me/botfather) and accept the terms. Otherwise, you may use links like `t.me/your_bot?start=XXXX` that open your bot with a parameter.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answercallbackquery)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_callback_query(
        &self,
        callback_query_id: impl Into<String>,
    ) -> crate::Request<crate::AnswerCallbackQuery> {
        crate::Request::new(
            self.clone(),
            crate::AnswerCallbackQuery::new(callback_query_id),
        )
    }
    /// Use this method to send an answer to a query from a widget. The query must be answered within 15 seconds. The answer is received only by the widget that sent the query and doesn't change data of the widget; use [editMessageWidgetData](https://core.telegram.org/bots/api#editmessagewidgetdata) or [editSharedWidgetData](https://core.telegram.org/bots/api#editsharedwidgetdata) to change it. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerwidgetquery)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_widget_query(
        &self,
        widget_query_id: impl Into<String>,
    ) -> crate::Request<crate::AnswerWidgetQuery> {
        crate::Request::new(self.clone(), crate::AnswerWidgetQuery::new(widget_query_id))
    }
    /// Use this method to reply to a received guest message. On success, a [SentGuestMessage](https://core.telegram.org/bots/api#sentguestmessage) object is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerguestquery)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_guest_query(
        &self,
        guest_query_id: impl Into<String>,
        result: impl Into<crate::InlineQueryResult>,
    ) -> crate::Request<crate::AnswerGuestQuery> {
        crate::Request::new(
            self.clone(),
            crate::AnswerGuestQuery::new(guest_query_id, result),
        )
    }
    /// Use this method to get the list of boosts added to a chat by a user. Requires administrator rights in the chat. Returns a [UserChatBoosts](https://core.telegram.org/bots/api#userchatboosts) object.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getuserchatboosts)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_user_chat_boosts(
        &self,
        chat_id: impl Into<crate::Recipient>,
        user_id: impl Into<crate::UserId>,
    ) -> crate::Request<crate::GetUserChatBoosts> {
        crate::Request::new(
            self.clone(),
            crate::GetUserChatBoosts::new(chat_id, user_id),
        )
    }
    /// Use this method to get information about the connection of the bot with a business account. Returns a [BusinessConnection](https://core.telegram.org/bots/api#businessconnection) object on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getbusinessconnection)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_business_connection(
        &self,
        business_connection_id: impl Into<String>,
    ) -> crate::Request<crate::GetBusinessConnection> {
        crate::Request::new(
            self.clone(),
            crate::GetBusinessConnection::new(business_connection_id),
        )
    }
    /// Use this method to get the token of a managed bot. Returns the token as _String_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getmanagedbottoken)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_managed_bot_token(
        &self,
        user_id: impl Into<crate::UserId>,
    ) -> crate::Request<crate::GetManagedBotToken> {
        crate::Request::new(self.clone(), crate::GetManagedBotToken::new(user_id))
    }
    /// Use this method to revoke the current token of a managed bot and generate a new one. Returns the new token as _String_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replacemanagedbottoken)
    #[must_use = "requests do nothing until awaited"]
    pub fn replace_managed_bot_token(
        &self,
        user_id: impl Into<crate::UserId>,
    ) -> crate::Request<crate::ReplaceManagedBotToken> {
        crate::Request::new(self.clone(), crate::ReplaceManagedBotToken::new(user_id))
    }
    /// Use this method to get the access settings of a managed bot. Returns a [BotAccessSettings](https://core.telegram.org/bots/api#botaccesssettings) object on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getmanagedbotaccesssettings)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_managed_bot_access_settings(
        &self,
        user_id: impl Into<crate::UserId>,
    ) -> crate::Request<crate::GetManagedBotAccessSettings> {
        crate::Request::new(
            self.clone(),
            crate::GetManagedBotAccessSettings::new(user_id),
        )
    }
    /// Use this method to change the access settings of a managed bot. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmanagedbotaccesssettings)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_managed_bot_access_settings(
        &self,
        user_id: impl Into<crate::UserId>,
        is_access_restricted: impl Into<bool>,
    ) -> crate::Request<crate::SetManagedBotAccessSettings> {
        crate::Request::new(
            self.clone(),
            crate::SetManagedBotAccessSettings::new(user_id, is_access_restricted),
        )
    }
    /// Use this method to change the settings of the bot. Settings that aren't specified remain unchanged. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmysettings)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_my_settings(&self) -> crate::Request<crate::SetMySettings> {
        crate::Request::new(self.clone(), crate::SetMySettings::new())
    }
    /// Use this method to change the list of the bot's commands. See [this manual](https://core.telegram.org/bots/features#commands) for more details about bot commands. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmycommands)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_my_commands(
        &self,
        commands: impl IntoIterator<Item = impl Into<crate::BotCommand>>,
    ) -> crate::Request<crate::SetMyCommands> {
        crate::Request::new(self.clone(), crate::SetMyCommands::new(commands))
    }
    /// Use this method to delete the list of the bot's commands for the given scope and user language. After deletion, [higher level commands](https://core.telegram.org/bots/api#determining-list-of-commands) will be shown to affected users. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletemycommands)
    #[must_use = "requests do nothing until awaited"]
    pub fn delete_my_commands(&self) -> crate::Request<crate::DeleteMyCommands> {
        crate::Request::new(self.clone(), crate::DeleteMyCommands::new())
    }
    /// Use this method to get the current list of the bot's commands for the given scope and user language. Returns an Array of [BotCommand](https://core.telegram.org/bots/api#botcommand) objects. If commands aren't set, an empty list is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getmycommands)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_my_commands(&self) -> crate::Request<crate::GetMyCommands> {
        crate::Request::new(self.clone(), crate::GetMyCommands::new())
    }
    /// Use this method to change the bot's name. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmyname)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_my_name(&self) -> crate::Request<crate::SetMyName> {
        crate::Request::new(self.clone(), crate::SetMyName::new())
    }
    /// Use this method to get the current bot name for the given user language. Returns [BotName](https://core.telegram.org/bots/api#botname) on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getmyname)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_my_name(&self) -> crate::Request<crate::GetMyName> {
        crate::Request::new(self.clone(), crate::GetMyName::new())
    }
    /// Use this method to change the bot's description, which is shown in the chat with the bot if the chat is empty. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmydescription)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_my_description(&self) -> crate::Request<crate::SetMyDescription> {
        crate::Request::new(self.clone(), crate::SetMyDescription::new())
    }
    /// Use this method to get the current bot description for the given user language. Returns [BotDescription](https://core.telegram.org/bots/api#botdescription) on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getmydescription)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_my_description(&self) -> crate::Request<crate::GetMyDescription> {
        crate::Request::new(self.clone(), crate::GetMyDescription::new())
    }
    /// Use this method to change the bot's short description, which is shown on the bot's profile page and is sent together with the link when users share the bot. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmyshortdescription)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_my_short_description(&self) -> crate::Request<crate::SetMyShortDescription> {
        crate::Request::new(self.clone(), crate::SetMyShortDescription::new())
    }
    /// Use this method to get the current bot short description for the given user language. Returns [BotShortDescription](https://core.telegram.org/bots/api#botshortdescription) on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getmyshortdescription)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_my_short_description(&self) -> crate::Request<crate::GetMyShortDescription> {
        crate::Request::new(self.clone(), crate::GetMyShortDescription::new())
    }
    /// Changes the profile photo of the bot. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmyprofilephoto)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_my_profile_photo(
        &self,
        photo: impl Into<crate::InputProfilePhoto>,
    ) -> crate::Request<crate::SetMyProfilePhoto> {
        crate::Request::new(self.clone(), crate::SetMyProfilePhoto::new(photo))
    }
    /// Removes the profile photo of the bot. Requires no parameters. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#removemyprofilephoto)
    #[must_use = "requests do nothing until awaited"]
    pub fn remove_my_profile_photo(&self) -> crate::Request<crate::RemoveMyProfilePhoto> {
        crate::Request::new(self.clone(), crate::RemoveMyProfilePhoto::new())
    }
    /// Use this method to change the bot's menu button in a private chat, or the default menu button. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setchatmenubutton)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_chat_menu_button(&self) -> crate::Request<crate::SetChatMenuButton> {
        crate::Request::new(self.clone(), crate::SetChatMenuButton::new())
    }
    /// Use this method to get the current value of the bot's menu button in a private chat, or the default menu button. Returns [MenuButton](https://core.telegram.org/bots/api#menubutton) on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatmenubutton)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_chat_menu_button(&self) -> crate::Request<crate::GetChatMenuButton> {
        crate::Request::new(self.clone(), crate::GetChatMenuButton::new())
    }
    /// Use this method to change the default administrator rights requested by the bot when it's added as an administrator to groups or channels. These rights will be suggested to users, but they are free to modify the list before adding the bot. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setmydefaultadministratorrights)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_my_default_administrator_rights(
        &self,
    ) -> crate::Request<crate::SetMyDefaultAdministratorRights> {
        crate::Request::new(self.clone(), crate::SetMyDefaultAdministratorRights::new())
    }
    /// Use this method to get the current default administrator rights of the bot. Returns [ChatAdministratorRights](https://core.telegram.org/bots/api#chatadministratorrights) on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getmydefaultadministratorrights)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_my_default_administrator_rights(
        &self,
    ) -> crate::Request<crate::GetMyDefaultAdministratorRights> {
        crate::Request::new(self.clone(), crate::GetMyDefaultAdministratorRights::new())
    }
    /// Returns the list of gifts that can be sent by the bot to users and channel chats. Requires no parameters. Returns a [Gifts](https://core.telegram.org/bots/api#gifts) object.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getavailablegifts)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_available_gifts(&self) -> crate::Request<crate::GetAvailableGifts> {
        crate::Request::new(self.clone(), crate::GetAvailableGifts::new())
    }
    /// Sends a gift to the given user or channel chat. The gift can't be converted to Telegram Stars by the receiver. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgift)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_gift(&self, gift_id: impl Into<String>) -> crate::Request<crate::SendGift> {
        crate::Request::new(self.clone(), crate::SendGift::new(gift_id))
    }
    /// Gifts a Telegram Premium subscription to the given user. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#giftpremiumsubscription)
    #[must_use = "requests do nothing until awaited"]
    pub fn gift_premium_subscription(
        &self,
        user_id: impl Into<crate::UserId>,
        month_count: impl Into<i64>,
        star_count: impl Into<i64>,
    ) -> crate::Request<crate::GiftPremiumSubscription> {
        crate::Request::new(
            self.clone(),
            crate::GiftPremiumSubscription::new(user_id, month_count, star_count),
        )
    }
    /// Verifies a user [on behalf of the organization](https://telegram.org/verify#third-party-verification) which is represented by the bot. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#verifyuser)
    #[must_use = "requests do nothing until awaited"]
    pub fn verify_user(
        &self,
        user_id: impl Into<crate::UserId>,
    ) -> crate::Request<crate::VerifyUser> {
        crate::Request::new(self.clone(), crate::VerifyUser::new(user_id))
    }
    /// Verifies a chat [on behalf of the organization](https://telegram.org/verify#third-party-verification) which is represented by the bot. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#verifychat)
    #[must_use = "requests do nothing until awaited"]
    pub fn verify_chat(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::VerifyChat> {
        crate::Request::new(self.clone(), crate::VerifyChat::new(chat_id))
    }
    /// Removes verification from a user who is currently verified [on behalf of the organization](https://telegram.org/verify#third-party-verification) represented by the bot. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#removeuserverification)
    #[must_use = "requests do nothing until awaited"]
    pub fn remove_user_verification(
        &self,
        user_id: impl Into<crate::UserId>,
    ) -> crate::Request<crate::RemoveUserVerification> {
        crate::Request::new(self.clone(), crate::RemoveUserVerification::new(user_id))
    }
    /// Removes verification from a chat that is currently verified [on behalf of the organization](https://telegram.org/verify#third-party-verification) represented by the bot. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#removechatverification)
    #[must_use = "requests do nothing until awaited"]
    pub fn remove_chat_verification(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::RemoveChatVerification> {
        crate::Request::new(self.clone(), crate::RemoveChatVerification::new(chat_id))
    }
    /// Marks an incoming message as read on behalf of a business account. Requires the _`can_read_messages`_ business bot right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#readbusinessmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn read_business_message(
        &self,
        business_connection_id: impl Into<String>,
        chat_id: impl Into<crate::ChatId>,
        message_id: impl Into<i64>,
    ) -> crate::Request<crate::ReadBusinessMessage> {
        crate::Request::new(
            self.clone(),
            crate::ReadBusinessMessage::new(business_connection_id, chat_id, message_id),
        )
    }
    /// Deletes messages on behalf of a business account. Requires the _`can_delete_sent_messages`_ business bot right to delete messages sent by the bot itself, or the _`can_delete_all_messages`_ business bot right to delete any message. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletebusinessmessages)
    #[must_use = "requests do nothing until awaited"]
    pub fn delete_business_messages(
        &self,
        business_connection_id: impl Into<String>,
        message_ids: impl IntoIterator<Item = impl Into<i64>>,
    ) -> crate::Request<crate::DeleteBusinessMessages> {
        crate::Request::new(
            self.clone(),
            crate::DeleteBusinessMessages::new(business_connection_id, message_ids),
        )
    }
    /// Changes the first and last name of a managed business account. Requires the _`can_edit_name`_ business bot right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setbusinessaccountname)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_business_account_name(
        &self,
        business_connection_id: impl Into<String>,
        first_name: impl Into<String>,
    ) -> crate::Request<crate::SetBusinessAccountName> {
        crate::Request::new(
            self.clone(),
            crate::SetBusinessAccountName::new(business_connection_id, first_name),
        )
    }
    /// Changes the username of a managed business account. Requires the _`can_edit_username`_ business bot right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setbusinessaccountusername)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_business_account_username(
        &self,
        business_connection_id: impl Into<String>,
    ) -> crate::Request<crate::SetBusinessAccountUsername> {
        crate::Request::new(
            self.clone(),
            crate::SetBusinessAccountUsername::new(business_connection_id),
        )
    }
    /// Changes the bio of a managed business account. Requires the _`can_edit_bio`_ business bot right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setbusinessaccountbio)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_business_account_bio(
        &self,
        business_connection_id: impl Into<String>,
    ) -> crate::Request<crate::SetBusinessAccountBio> {
        crate::Request::new(
            self.clone(),
            crate::SetBusinessAccountBio::new(business_connection_id),
        )
    }
    /// Changes the profile photo of a managed business account. Requires the _`can_edit_profile_photo`_ business bot right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setbusinessaccountprofilephoto)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_business_account_profile_photo(
        &self,
        business_connection_id: impl Into<String>,
        photo: impl Into<crate::InputProfilePhoto>,
    ) -> crate::Request<crate::SetBusinessAccountProfilePhoto> {
        crate::Request::new(
            self.clone(),
            crate::SetBusinessAccountProfilePhoto::new(business_connection_id, photo),
        )
    }
    /// Removes the current profile photo of a managed business account. Requires the _`can_edit_profile_photo`_ business bot right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#removebusinessaccountprofilephoto)
    #[must_use = "requests do nothing until awaited"]
    pub fn remove_business_account_profile_photo(
        &self,
        business_connection_id: impl Into<String>,
    ) -> crate::Request<crate::RemoveBusinessAccountProfilePhoto> {
        crate::Request::new(
            self.clone(),
            crate::RemoveBusinessAccountProfilePhoto::new(business_connection_id),
        )
    }
    /// Changes the privacy settings pertaining to incoming gifts in a managed business account. Requires the _`can_change_gift_settings`_ business bot right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setbusinessaccountgiftsettings)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_business_account_gift_settings(
        &self,
        business_connection_id: impl Into<String>,
        show_gift_button: impl Into<bool>,
        accepted_gift_types: impl Into<crate::AcceptedGiftTypes>,
    ) -> crate::Request<crate::SetBusinessAccountGiftSettings> {
        crate::Request::new(
            self.clone(),
            crate::SetBusinessAccountGiftSettings::new(
                business_connection_id,
                show_gift_button,
                accepted_gift_types,
            ),
        )
    }
    /// Returns the amount of Telegram Stars owned by a managed business account. Requires the _`can_view_gifts_and_stars`_ business bot right. Returns [StarAmount](https://core.telegram.org/bots/api#staramount) on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getbusinessaccountstarbalance)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_business_account_star_balance(
        &self,
        business_connection_id: impl Into<String>,
    ) -> crate::Request<crate::GetBusinessAccountStarBalance> {
        crate::Request::new(
            self.clone(),
            crate::GetBusinessAccountStarBalance::new(business_connection_id),
        )
    }
    /// Transfers Telegram Stars from the business account balance to the bot's balance. Requires the _`can_transfer_stars`_ business bot right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transferbusinessaccountstars)
    #[must_use = "requests do nothing until awaited"]
    pub fn transfer_business_account_stars(
        &self,
        business_connection_id: impl Into<String>,
        star_count: impl Into<i64>,
    ) -> crate::Request<crate::TransferBusinessAccountStars> {
        crate::Request::new(
            self.clone(),
            crate::TransferBusinessAccountStars::new(business_connection_id, star_count),
        )
    }
    /// Returns the gifts received and owned by a managed business account. Requires the _`can_view_gifts_and_stars`_ business bot right. Returns [OwnedGifts](https://core.telegram.org/bots/api#ownedgifts) on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getbusinessaccountgifts)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_business_account_gifts(
        &self,
        business_connection_id: impl Into<String>,
    ) -> crate::Request<crate::GetBusinessAccountGifts> {
        crate::Request::new(
            self.clone(),
            crate::GetBusinessAccountGifts::new(business_connection_id),
        )
    }
    /// Returns the gifts owned and hosted by a user. Returns [OwnedGifts](https://core.telegram.org/bots/api#ownedgifts) on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getusergifts)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_user_gifts(
        &self,
        user_id: impl Into<crate::UserId>,
    ) -> crate::Request<crate::GetUserGifts> {
        crate::Request::new(self.clone(), crate::GetUserGifts::new(user_id))
    }
    /// Returns the gifts owned by a chat. Returns [OwnedGifts](https://core.telegram.org/bots/api#ownedgifts) on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getchatgifts)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_chat_gifts(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::GetChatGifts> {
        crate::Request::new(self.clone(), crate::GetChatGifts::new(chat_id))
    }
    /// Use this method to get information about a unique gift by its name. Returns a [UniqueGift](https://core.telegram.org/bots/api#uniquegift) object on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getuniquegift)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_unique_gift(&self, name: impl Into<String>) -> crate::Request<crate::GetUniqueGift> {
        crate::Request::new(self.clone(), crate::GetUniqueGift::new(name))
    }
    /// Converts a given regular gift to Telegram Stars. Requires the _`can_convert_gifts_to_stars`_ business bot right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#convertgifttostars)
    #[must_use = "requests do nothing until awaited"]
    pub fn convert_gift_to_stars(
        &self,
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
    ) -> crate::Request<crate::ConvertGiftToStars> {
        crate::Request::new(
            self.clone(),
            crate::ConvertGiftToStars::new(business_connection_id, owned_gift_id),
        )
    }
    /// Upgrades a given regular gift to a unique gift. Requires the _`can_transfer_and_upgrade_gifts`_ business bot right. Additionally requires the _`can_transfer_stars`_ business bot right if the upgrade is paid. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#upgradegift)
    #[must_use = "requests do nothing until awaited"]
    pub fn upgrade_gift(
        &self,
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
    ) -> crate::Request<crate::UpgradeGift> {
        crate::Request::new(
            self.clone(),
            crate::UpgradeGift::new(business_connection_id, owned_gift_id),
        )
    }
    /// Transfers an owned unique gift to another user. Requires the _`can_transfer_and_upgrade_gifts`_ business bot right. Requires the _`can_transfer_stars`_ business bot right if the transfer is paid. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#transfergift)
    #[must_use = "requests do nothing until awaited"]
    pub fn transfer_gift(
        &self,
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
        new_owner_chat_id: impl Into<crate::ChatId>,
    ) -> crate::Request<crate::TransferGift> {
        crate::Request::new(
            self.clone(),
            crate::TransferGift::new(business_connection_id, owned_gift_id, new_owner_chat_id),
        )
    }
    /// Deletes a regular gift owned by a managed business account without receiving Telegram Stars for it. Requires the _`can_convert_gifts_to_stars`_ business bot right. The gift can be deleted only if it isn't limited (the field _`total_count`_ of the [Gift](https://core.telegram.org/bots/api#gift) is omitted) and wasn't refunded. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletebusinessaccountgift)
    #[must_use = "requests do nothing until awaited"]
    pub fn delete_business_account_gift(
        &self,
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
    ) -> crate::Request<crate::DeleteBusinessAccountGift> {
        crate::Request::new(
            self.clone(),
            crate::DeleteBusinessAccountGift::new(business_connection_id, owned_gift_id),
        )
    }
    /// Posts a story on behalf of a managed business account. Requires the _`can_manage_stories`_ business bot right. Returns [Story](https://core.telegram.org/bots/api#story) on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#poststory)
    #[must_use = "requests do nothing until awaited"]
    pub fn post_story(
        &self,
        business_connection_id: impl Into<String>,
        content: impl Into<crate::InputStoryContent>,
        active_period: impl Into<i64>,
    ) -> crate::Request<crate::PostStory> {
        crate::Request::new(
            self.clone(),
            crate::PostStory::new(business_connection_id, content, active_period),
        )
    }
    /// Reposts a story on behalf of a business account from another business account. Both business accounts must be managed by the same bot, and the story on the source account must have been posted (or reposted) by the bot. Requires the _`can_manage_stories`_ business bot right for both business accounts. Returns [Story](https://core.telegram.org/bots/api#story) on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#repoststory)
    #[must_use = "requests do nothing until awaited"]
    pub fn repost_story(
        &self,
        business_connection_id: impl Into<String>,
        from_chat_id: impl Into<crate::ChatId>,
        from_story_id: impl Into<i64>,
        active_period: impl Into<i64>,
    ) -> crate::Request<crate::RepostStory> {
        crate::Request::new(
            self.clone(),
            crate::RepostStory::new(
                business_connection_id,
                from_chat_id,
                from_story_id,
                active_period,
            ),
        )
    }
    /// Edits a story previously posted by the bot on behalf of a managed business account. Requires the _`can_manage_stories`_ business bot right. Returns [Story](https://core.telegram.org/bots/api#story) on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editstory)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_story(
        &self,
        business_connection_id: impl Into<String>,
        story_id: impl Into<i64>,
        content: impl Into<crate::InputStoryContent>,
    ) -> crate::Request<crate::EditStory> {
        crate::Request::new(
            self.clone(),
            crate::EditStory::new(business_connection_id, story_id, content),
        )
    }
    /// Deletes a story previously posted by the bot on behalf of a managed business account. Requires the _`can_manage_stories`_ business bot right. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletestory)
    #[must_use = "requests do nothing until awaited"]
    pub fn delete_story(
        &self,
        business_connection_id: impl Into<String>,
        story_id: impl Into<i64>,
    ) -> crate::Request<crate::DeleteStory> {
        crate::Request::new(
            self.clone(),
            crate::DeleteStory::new(business_connection_id, story_id),
        )
    }
    /// Use this method to set the result of an interaction with a [Web App](https://core.telegram.org/bots/webapps) and send a corresponding message on behalf of the user to the chat from which the query originated. On success, a [SentWebAppMessage](https://core.telegram.org/bots/api#sentwebappmessage) object is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerwebappquery)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_web_app_query(
        &self,
        web_app_query_id: impl Into<String>,
        result: impl Into<crate::InlineQueryResult>,
    ) -> crate::Request<crate::AnswerWebAppQuery> {
        crate::Request::new(
            self.clone(),
            crate::AnswerWebAppQuery::new(web_app_query_id, result),
        )
    }
    /// Stores a message that can be sent by a user of a Mini App. Returns a [PreparedInlineMessage](https://core.telegram.org/bots/api#preparedinlinemessage) object.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#savepreparedinlinemessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn save_prepared_inline_message(
        &self,
        user_id: impl Into<crate::UserId>,
        result: impl Into<crate::InlineQueryResult>,
    ) -> crate::Request<crate::SavePreparedInlineMessage> {
        crate::Request::new(
            self.clone(),
            crate::SavePreparedInlineMessage::new(user_id, result),
        )
    }
    /// Stores a keyboard button that can be used by a user within a Mini App. Returns a [PreparedKeyboardButton](https://core.telegram.org/bots/api#preparedkeyboardbutton) object.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#savepreparedkeyboardbutton)
    #[must_use = "requests do nothing until awaited"]
    pub fn save_prepared_keyboard_button(
        &self,
        user_id: impl Into<crate::UserId>,
        button: impl Into<crate::KeyboardButton>,
    ) -> crate::Request<crate::SavePreparedKeyboardButton> {
        crate::Request::new(
            self.clone(),
            crate::SavePreparedKeyboardButton::new(user_id, button),
        )
    }
    /// Use this method to edit text, rich and [game](https://core.telegram.org/bots/api#games) messages. On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned. Note that business messages that were not sent by the bot and do not contain an inline keyboard can only be edited within **48 hours** from the time they were sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagetext)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_message_text(&self) -> crate::Request<crate::EditMessageText> {
        crate::Request::new(self.clone(), crate::EditMessageText::new())
    }
    /// Use this method to edit captions of messages. On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned. Note that business messages that were not sent by the bot and do not contain an inline keyboard can only be edited within **48 hours** from the time they were sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagecaption)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_message_caption(&self) -> crate::Request<crate::EditMessageCaption> {
        crate::Request::new(self.clone(), crate::EditMessageCaption::new())
    }
    /// Use this method to edit animation, audio, document, live photo, photo, or video messages, or to replace a text or a rich message with media. If a message is part of a message album, then it can be edited only to an audio for audio albums, only to a document for document albums and to a photo, a live photo, or a video otherwise. When an inline message is edited, a new file can't be uploaded; use a previously uploaded file via its `file_id` or specify a URL. On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned. Note that business messages that were not sent by the bot and do not contain an inline keyboard can only be edited within **48 hours** from the time they were sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagemedia)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_message_media(
        &self,
        media: impl Into<crate::InputMedia>,
    ) -> crate::Request<crate::EditMessageMedia> {
        crate::Request::new(self.clone(), crate::EditMessageMedia::new(media))
    }
    /// Use this method to edit live location messages. A location can be edited until its _`live_period`_ expires or editing is explicitly disabled by a call to [stopMessageLiveLocation](https://core.telegram.org/bots/api#stopmessagelivelocation). On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagelivelocation)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_message_live_location(
        &self,
        latitude: impl Into<f64>,
        longitude: impl Into<f64>,
    ) -> crate::Request<crate::EditMessageLiveLocation> {
        crate::Request::new(
            self.clone(),
            crate::EditMessageLiveLocation::new(latitude, longitude),
        )
    }
    /// Use this method to stop updating a live location message before _`live_period`_ expires. On success, if the message is not an inline message, the edited [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#stopmessagelivelocation)
    #[must_use = "requests do nothing until awaited"]
    pub fn stop_message_live_location(&self) -> crate::Request<crate::StopMessageLiveLocation> {
        crate::Request::new(self.clone(), crate::StopMessageLiveLocation::new())
    }
    /// Use this method to edit a checklist on behalf of a connected business account. On success, the edited [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagechecklist)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_message_checklist(
        &self,
        business_connection_id: impl Into<String>,
        chat_id: impl Into<crate::Recipient>,
        message_id: impl Into<i64>,
        checklist: impl Into<crate::InputChecklist>,
    ) -> crate::Request<crate::EditMessageChecklist> {
        crate::Request::new(
            self.clone(),
            crate::EditMessageChecklist::new(
                business_connection_id,
                chat_id,
                message_id,
                checklist,
            ),
        )
    }
    /// Use this method to edit data of a widget in a message sent by the bot or via the bot (for inline bots). Public data of a shared widget can be changed at most once per second. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagewidgetdata)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_message_widget_data(&self) -> crate::Request<crate::EditMessageWidgetData> {
        crate::Request::new(self.clone(), crate::EditMessageWidgetData::new())
    }
    /// Use this method to edit public data of a shared widget created by the bot. A shared widget can be edited at most once per second. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editsharedwidgetdata)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_shared_widget_data(
        &self,
        widget_id: impl Into<String>,
        public_data: impl Into<String>,
    ) -> crate::Request<crate::EditSharedWidgetData> {
        crate::Request::new(
            self.clone(),
            crate::EditSharedWidgetData::new(widget_id, public_data),
        )
    }
    /// Use this method to edit only the reply markup of messages. On success, if the edited message is not an inline message, the edited [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned. Note that business messages that were not sent by the bot and do not contain an inline keyboard can only be edited within **48 hours** from the time they were sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editmessagereplymarkup)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_message_reply_markup(&self) -> crate::Request<crate::EditMessageReplyMarkup> {
        crate::Request::new(self.clone(), crate::EditMessageReplyMarkup::new())
    }
    /// Use this method to stop a poll which was sent by the bot. On success, the stopped [Poll](https://core.telegram.org/bots/api#poll) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#stoppoll)
    #[must_use = "requests do nothing until awaited"]
    pub fn stop_poll(
        &self,
        chat_id: impl Into<crate::Recipient>,
        message_id: impl Into<i64>,
    ) -> crate::Request<crate::StopPoll> {
        crate::Request::new(self.clone(), crate::StopPoll::new(chat_id, message_id))
    }
    /// Use this method to edit an ephemeral text or rich message. Note that it is not guaranteed that the user will receive the message edit event, especially if they are offline. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagetext)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_ephemeral_message_text(
        &self,
        chat_id: impl Into<crate::Recipient>,
        receiver_user_id: impl Into<crate::UserId>,
        ephemeral_message_id: impl Into<i64>,
    ) -> crate::Request<crate::EditEphemeralMessageText> {
        crate::Request::new(
            self.clone(),
            crate::EditEphemeralMessageText::new(chat_id, receiver_user_id, ephemeral_message_id),
        )
    }
    /// Use this method to edit the media of an ephemeral message. Note that it is not guaranteed that the user will receive the message edit event, especially if they are offline. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagemedia)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_ephemeral_message_media(
        &self,
        chat_id: impl Into<crate::Recipient>,
        receiver_user_id: impl Into<crate::UserId>,
        ephemeral_message_id: impl Into<i64>,
        media: impl Into<crate::InputMedia>,
    ) -> crate::Request<crate::EditEphemeralMessageMedia> {
        crate::Request::new(
            self.clone(),
            crate::EditEphemeralMessageMedia::new(
                chat_id,
                receiver_user_id,
                ephemeral_message_id,
                media,
            ),
        )
    }
    /// Use this method to edit the caption of an ephemeral message. Note that it is not guaranteed that the user will receive the message edit event, especially if they are offline. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagecaption)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_ephemeral_message_caption(
        &self,
        chat_id: impl Into<crate::Recipient>,
        receiver_user_id: impl Into<crate::UserId>,
        ephemeral_message_id: impl Into<i64>,
    ) -> crate::Request<crate::EditEphemeralMessageCaption> {
        crate::Request::new(
            self.clone(),
            crate::EditEphemeralMessageCaption::new(
                chat_id,
                receiver_user_id,
                ephemeral_message_id,
            ),
        )
    }
    /// Use this method to edit only the reply markup of an ephemeral message. Note that it is not guaranteed that the user will receive the message edit event, especially if they are offline. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#editephemeralmessagereplymarkup)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_ephemeral_message_reply_markup(
        &self,
        chat_id: impl Into<crate::Recipient>,
        receiver_user_id: impl Into<crate::UserId>,
        ephemeral_message_id: impl Into<i64>,
    ) -> crate::Request<crate::EditEphemeralMessageReplyMarkup> {
        crate::Request::new(
            self.clone(),
            crate::EditEphemeralMessageReplyMarkup::new(
                chat_id,
                receiver_user_id,
                ephemeral_message_id,
            ),
        )
    }
    /// Use this method to approve a suggested post in a direct messages chat. The bot must have the '`can_post_messages`' administrator right in the corresponding channel chat. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#approvesuggestedpost)
    #[must_use = "requests do nothing until awaited"]
    pub fn approve_suggested_post(
        &self,
        chat_id: impl Into<crate::ChatId>,
        message_id: impl Into<i64>,
    ) -> crate::Request<crate::ApproveSuggestedPost> {
        crate::Request::new(
            self.clone(),
            crate::ApproveSuggestedPost::new(chat_id, message_id),
        )
    }
    /// Use this method to decline a suggested post in a direct messages chat. The bot must have the '`can_manage_direct_messages`' administrator right in the corresponding channel chat. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#declinesuggestedpost)
    #[must_use = "requests do nothing until awaited"]
    pub fn decline_suggested_post(
        &self,
        chat_id: impl Into<crate::ChatId>,
        message_id: impl Into<i64>,
    ) -> crate::Request<crate::DeclineSuggestedPost> {
        crate::Request::new(
            self.clone(),
            crate::DeclineSuggestedPost::new(chat_id, message_id),
        )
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
    pub fn delete_message(
        &self,
        chat_id: impl Into<crate::Recipient>,
        message_id: impl Into<i64>,
    ) -> crate::Request<crate::DeleteMessage> {
        crate::Request::new(self.clone(), crate::DeleteMessage::new(chat_id, message_id))
    }
    /// Use this method to delete multiple messages simultaneously. If some of the specified messages can't be found, they are skipped. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletemessages)
    #[must_use = "requests do nothing until awaited"]
    pub fn delete_messages(
        &self,
        chat_id: impl Into<crate::Recipient>,
        message_ids: impl IntoIterator<Item = impl Into<i64>>,
    ) -> crate::Request<crate::DeleteMessages> {
        crate::Request::new(
            self.clone(),
            crate::DeleteMessages::new(chat_id, message_ids),
        )
    }
    /// Use this method to delete an ephemeral message. Note that it is not guaranteed that the user will receive the message deletion event, especially if they are offline. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deleteephemeralmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn delete_ephemeral_message(
        &self,
        chat_id: impl Into<crate::Recipient>,
        receiver_user_id: impl Into<crate::UserId>,
        ephemeral_message_id: impl Into<i64>,
    ) -> crate::Request<crate::DeleteEphemeralMessage> {
        crate::Request::new(
            self.clone(),
            crate::DeleteEphemeralMessage::new(chat_id, receiver_user_id, ephemeral_message_id),
        )
    }
    /// Use this method to remove a reaction from a message in a group or a supergroup chat. The bot must have the '`can_delete_messages`' administrator right in the chat. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletemessagereaction)
    #[must_use = "requests do nothing until awaited"]
    pub fn delete_message_reaction(
        &self,
        chat_id: impl Into<crate::Recipient>,
        message_id: impl Into<i64>,
    ) -> crate::Request<crate::DeleteMessageReaction> {
        crate::Request::new(
            self.clone(),
            crate::DeleteMessageReaction::new(chat_id, message_id),
        )
    }
    /// Use this method to remove up to 10000 recent reactions in a group or a supergroup chat added by a given user or chat. The bot must have the '`can_delete_messages`' administrator right in the chat. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deleteallmessagereactions)
    #[must_use = "requests do nothing until awaited"]
    pub fn delete_all_message_reactions(
        &self,
        chat_id: impl Into<crate::Recipient>,
    ) -> crate::Request<crate::DeleteAllMessageReactions> {
        crate::Request::new(self.clone(), crate::DeleteAllMessageReactions::new(chat_id))
    }
    /// Use this method to send static .WEBP, [animated](https://telegram.org/blog/animated-stickers) .TGS, or [video](https://telegram.org/blog/video-stickers-better-reactions) .WEBM stickers. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendsticker)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_sticker(
        &self,
        chat_id: impl Into<crate::Recipient>,
        sticker: impl Into<crate::InputFile>,
    ) -> crate::Request<crate::SendSticker> {
        crate::Request::new(
            self.clone(),
            crate::SendSticker::new(sticker).chat_id(chat_id),
        )
    }
    /// Use this method to get a sticker set. On success, a [StickerSet](https://core.telegram.org/bots/api#stickerset) object is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getstickerset)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_sticker_set(&self, name: impl Into<String>) -> crate::Request<crate::GetStickerSet> {
        crate::Request::new(self.clone(), crate::GetStickerSet::new(name))
    }
    /// Use this method to get information about custom emoji stickers by their identifiers. Returns an Array of [Sticker](https://core.telegram.org/bots/api#sticker) objects.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getcustomemojistickers)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_custom_emoji_stickers(
        &self,
        custom_emoji_ids: impl IntoIterator<Item = impl Into<String>>,
    ) -> crate::Request<crate::GetCustomEmojiStickers> {
        crate::Request::new(
            self.clone(),
            crate::GetCustomEmojiStickers::new(custom_emoji_ids),
        )
    }
    /// Use this method to upload a file with a sticker for later use in the [createNewStickerSet](https://core.telegram.org/bots/api#createnewstickerset), [addStickerToSet](https://core.telegram.org/bots/api#addstickertoset), or [replaceStickerInSet](https://core.telegram.org/bots/api#replacestickerinset) methods (the file can be used multiple times). Returns the uploaded [File](https://core.telegram.org/bots/api#file) on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#uploadstickerfile)
    #[must_use = "requests do nothing until awaited"]
    pub fn upload_sticker_file(
        &self,
        user_id: impl Into<crate::UserId>,
        sticker: impl Into<crate::InputFile>,
        sticker_format: impl Into<crate::InputStickerFormat>,
    ) -> crate::Request<crate::UploadStickerFile> {
        crate::Request::new(
            self.clone(),
            crate::UploadStickerFile::new(user_id, sticker, sticker_format),
        )
    }
    /// Use this method to create a new sticker set owned by a user. The bot will be able to edit the sticker set thus created. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createnewstickerset)
    #[must_use = "requests do nothing until awaited"]
    pub fn create_new_sticker_set(
        &self,
        user_id: impl Into<crate::UserId>,
        name: impl Into<String>,
        title: impl Into<String>,
        stickers: impl IntoIterator<Item = impl Into<crate::InputSticker>>,
    ) -> crate::Request<crate::CreateNewStickerSet> {
        crate::Request::new(
            self.clone(),
            crate::CreateNewStickerSet::new(user_id, name, title, stickers),
        )
    }
    /// Use this method to add a new sticker to a set created by the bot. Emoji sticker sets can have up to 200 stickers. Other sticker sets can have up to 120 stickers. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#addstickertoset)
    #[must_use = "requests do nothing until awaited"]
    pub fn add_sticker_to_set(
        &self,
        user_id: impl Into<crate::UserId>,
        name: impl Into<String>,
        sticker: impl Into<crate::InputSticker>,
    ) -> crate::Request<crate::AddStickerToSet> {
        crate::Request::new(
            self.clone(),
            crate::AddStickerToSet::new(user_id, name, sticker),
        )
    }
    /// Use this method to move a sticker in a set created by the bot to a specific position. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickerpositioninset)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_sticker_position_in_set(
        &self,
        sticker: impl Into<String>,
        position: impl Into<i64>,
    ) -> crate::Request<crate::SetStickerPositionInSet> {
        crate::Request::new(
            self.clone(),
            crate::SetStickerPositionInSet::new(sticker, position),
        )
    }
    /// Use this method to delete a sticker from a set created by the bot. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletestickerfromset)
    #[must_use = "requests do nothing until awaited"]
    pub fn delete_sticker_from_set(
        &self,
        sticker: impl Into<String>,
    ) -> crate::Request<crate::DeleteStickerFromSet> {
        crate::Request::new(self.clone(), crate::DeleteStickerFromSet::new(sticker))
    }
    /// Use this method to replace an existing sticker in a sticker set with a new one. The method is equivalent to calling [deleteStickerFromSet](https://core.telegram.org/bots/api#deletestickerfromset), then [addStickerToSet](https://core.telegram.org/bots/api#addstickertoset), then [setStickerPositionInSet](https://core.telegram.org/bots/api#setstickerpositioninset). Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#replacestickerinset)
    #[must_use = "requests do nothing until awaited"]
    pub fn replace_sticker_in_set(
        &self,
        user_id: impl Into<crate::UserId>,
        name: impl Into<String>,
        old_sticker: impl Into<String>,
        sticker: impl Into<crate::InputSticker>,
    ) -> crate::Request<crate::ReplaceStickerInSet> {
        crate::Request::new(
            self.clone(),
            crate::ReplaceStickerInSet::new(user_id, name, old_sticker, sticker),
        )
    }
    /// Use this method to change the list of emoji assigned to a regular or custom emoji sticker. The sticker must belong to a sticker set created by the bot. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickeremojilist)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_sticker_emoji_list(
        &self,
        sticker: impl Into<String>,
        emoji_list: impl IntoIterator<Item = impl Into<String>>,
    ) -> crate::Request<crate::SetStickerEmojiList> {
        crate::Request::new(
            self.clone(),
            crate::SetStickerEmojiList::new(sticker, emoji_list),
        )
    }
    /// Use this method to change search keywords assigned to a regular or custom emoji sticker. The sticker must belong to a sticker set created by the bot. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickerkeywords)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_sticker_keywords(
        &self,
        sticker: impl Into<String>,
    ) -> crate::Request<crate::SetStickerKeywords> {
        crate::Request::new(self.clone(), crate::SetStickerKeywords::new(sticker))
    }
    /// Use this method to change the [mask position](https://core.telegram.org/bots/api#maskposition) of a mask sticker. The sticker must belong to a sticker set that was created by the bot. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickermaskposition)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_sticker_mask_position(
        &self,
        sticker: impl Into<String>,
    ) -> crate::Request<crate::SetStickerMaskPosition> {
        crate::Request::new(self.clone(), crate::SetStickerMaskPosition::new(sticker))
    }
    /// Use this method to set the title of a created sticker set. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickersettitle)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_sticker_set_title(
        &self,
        name: impl Into<String>,
        title: impl Into<String>,
    ) -> crate::Request<crate::SetStickerSetTitle> {
        crate::Request::new(self.clone(), crate::SetStickerSetTitle::new(name, title))
    }
    /// Use this method to set the thumbnail of a regular or mask sticker set. The format of the thumbnail file must match the format of the stickers in the set. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setstickersetthumbnail)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_sticker_set_thumbnail(
        &self,
        name: impl Into<String>,
        user_id: impl Into<crate::UserId>,
        format: impl Into<crate::InputStickerFormat>,
    ) -> crate::Request<crate::SetStickerSetThumbnail> {
        crate::Request::new(
            self.clone(),
            crate::SetStickerSetThumbnail::new(name, user_id, format),
        )
    }
    /// Use this method to set the thumbnail of a custom emoji sticker set. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setcustomemojistickersetthumbnail)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_custom_emoji_sticker_set_thumbnail(
        &self,
        name: impl Into<String>,
    ) -> crate::Request<crate::SetCustomEmojiStickerSetThumbnail> {
        crate::Request::new(
            self.clone(),
            crate::SetCustomEmojiStickerSetThumbnail::new(name),
        )
    }
    /// Use this method to delete a sticker set that was created by the bot. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#deletestickerset)
    #[must_use = "requests do nothing until awaited"]
    pub fn delete_sticker_set(
        &self,
        name: impl Into<String>,
    ) -> crate::Request<crate::DeleteStickerSet> {
        crate::Request::new(self.clone(), crate::DeleteStickerSet::new(name))
    }
    /// Use this method to send rich messages. If the message contains a block with a media element, then the bot must have the right to send the media to the chat. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessage)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_rich_message(
        &self,
        chat_id: impl Into<crate::Recipient>,
        rich_message: impl Into<crate::InputRichMessage>,
    ) -> crate::Request<crate::SendRichMessage> {
        crate::Request::new(
            self.clone(),
            crate::SendRichMessage::new(rich_message).chat_id(chat_id),
        )
    }
    /// Use this method to stream a partial rich message to a user while the message is being generated. Note that the streamed draft is ephemeral and acts as a temporary 30-second preview - once the output is finalized, you **must** call [sendRichMessage](https://core.telegram.org/bots/api#sendrichmessage) with the complete message to persist it in the user's chat. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendrichmessagedraft)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_rich_message_draft(
        &self,
        chat_id: impl Into<crate::ChatId>,
        draft_id: impl Into<i64>,
        rich_message: impl Into<crate::InputRichMessage>,
    ) -> crate::Request<crate::SendRichMessageDraft> {
        crate::Request::new(
            self.clone(),
            crate::SendRichMessageDraft::new(chat_id, draft_id, rich_message),
        )
    }
    /// Use this method to send answers to an inline query. On success, _True_ is returned.
    /// No more than **50** results per query are allowed.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerinlinequery)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_inline_query(
        &self,
        inline_query_id: impl Into<String>,
        results: impl IntoIterator<Item = impl Into<crate::InlineQueryResult>>,
    ) -> crate::Request<crate::AnswerInlineQuery> {
        crate::Request::new(
            self.clone(),
            crate::AnswerInlineQuery::new(inline_query_id, results),
        )
    }
    /// Use this method to send invoices. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendinvoice)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_invoice(
        &self,
        chat_id: impl Into<crate::Recipient>,
        title: impl Into<String>,
        description: impl Into<String>,
        payload: impl Into<String>,
        currency: impl Into<String>,
        prices: impl IntoIterator<Item = impl Into<crate::LabeledPrice>>,
    ) -> crate::Request<crate::SendInvoice> {
        crate::Request::new(
            self.clone(),
            crate::SendInvoice::new(chat_id, title, description, payload, currency, prices),
        )
    }
    /// Use this method to create a link for an invoice. Returns the created invoice link as _String_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#createinvoicelink)
    #[must_use = "requests do nothing until awaited"]
    pub fn create_invoice_link(
        &self,
        title: impl Into<String>,
        description: impl Into<String>,
        payload: impl Into<String>,
        currency: impl Into<String>,
        prices: impl IntoIterator<Item = impl Into<crate::LabeledPrice>>,
    ) -> crate::Request<crate::CreateInvoiceLink> {
        crate::Request::new(
            self.clone(),
            crate::CreateInvoiceLink::new(title, description, payload, currency, prices),
        )
    }
    /// If you sent an invoice requesting a shipping address and the parameter _`is_flexible`_ was specified, the Bot API will send an [Update](https://core.telegram.org/bots/api#update) with a _`shipping_query`_ field to the bot. Use this method to reply to shipping queries. On success, _True_ is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answershippingquery)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_shipping_query(
        &self,
        shipping_query_id: impl Into<String>,
        ok: impl Into<bool>,
    ) -> crate::Request<crate::AnswerShippingQuery> {
        crate::Request::new(
            self.clone(),
            crate::AnswerShippingQuery::new(shipping_query_id, ok),
        )
    }
    /// Once the user has confirmed their payment and shipping details, the Bot API sends the final confirmation in the form of an [Update](https://core.telegram.org/bots/api#update) with the field _`pre_checkout_query`_. Use this method to respond to such pre-checkout queries. On success, _True_ is returned. **Note:** The Bot API must receive an answer within 10 seconds after the pre-checkout query was sent.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#answerprecheckoutquery)
    #[must_use = "requests do nothing until awaited"]
    pub fn answer_pre_checkout_query(
        &self,
        pre_checkout_query_id: impl Into<String>,
        ok: impl Into<bool>,
    ) -> crate::Request<crate::AnswerPreCheckoutQuery> {
        crate::Request::new(
            self.clone(),
            crate::AnswerPreCheckoutQuery::new(pre_checkout_query_id, ok),
        )
    }
    /// A method to get the current Telegram Stars balance of the bot. Requires no parameters. On success, returns a [StarAmount](https://core.telegram.org/bots/api#staramount) object.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getmystarbalance)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_my_star_balance(&self) -> crate::Request<crate::GetMyStarBalance> {
        crate::Request::new(self.clone(), crate::GetMyStarBalance::new())
    }
    /// Returns the bot's Telegram Star transactions in chronological order. On success, returns a [StarTransactions](https://core.telegram.org/bots/api#startransactions) object.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getstartransactions)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_star_transactions(&self) -> crate::Request<crate::GetStarTransactions> {
        crate::Request::new(self.clone(), crate::GetStarTransactions::new())
    }
    /// Refunds a successful payment in [Telegram Stars](https://t.me/BotNews/90). Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#refundstarpayment)
    #[must_use = "requests do nothing until awaited"]
    pub fn refund_star_payment(
        &self,
        user_id: impl Into<crate::UserId>,
        telegram_payment_charge_id: impl Into<String>,
    ) -> crate::Request<crate::RefundStarPayment> {
        crate::Request::new(
            self.clone(),
            crate::RefundStarPayment::new(user_id, telegram_payment_charge_id),
        )
    }
    /// Allows the bot to cancel or re-enable extension of a subscription paid in Telegram Stars. Returns _True_ on success.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#edituserstarsubscription)
    #[must_use = "requests do nothing until awaited"]
    pub fn edit_user_star_subscription(
        &self,
        user_id: impl Into<crate::UserId>,
        telegram_payment_charge_id: impl Into<String>,
        is_canceled: impl Into<bool>,
    ) -> crate::Request<crate::EditUserStarSubscription> {
        crate::Request::new(
            self.clone(),
            crate::EditUserStarSubscription::new(user_id, telegram_payment_charge_id, is_canceled),
        )
    }
    /// Informs a user that some of the Telegram Passport elements they provided contain errors. The user will not be able to re-submit their Passport to you until the errors are fixed (the contents of the field for which you returned the error must change). Returns _True_ on success.
    ///
    /// Use this if the data submitted by the user doesn't satisfy the standards your service requires for any reason. For example, if a birthday date seems invalid, a submitted document is blurry, a scan shows evidence of tampering, etc. Supply some details in the error message to make sure the user knows how to correct the issues.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setpassportdataerrors)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_passport_data_errors(
        &self,
        user_id: impl Into<crate::UserId>,
        errors: impl IntoIterator<Item = impl Into<crate::PassportElementError>>,
    ) -> crate::Request<crate::SetPassportDataErrors> {
        crate::Request::new(
            self.clone(),
            crate::SetPassportDataErrors::new(user_id, errors),
        )
    }
    /// Use this method to send a game. On success, the sent [Message](https://core.telegram.org/bots/api#message) is returned.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#sendgame)
    #[must_use = "requests do nothing until awaited"]
    pub fn send_game(
        &self,
        chat_id: impl Into<crate::Recipient>,
        game_short_name: impl Into<String>,
    ) -> crate::Request<crate::SendGame> {
        crate::Request::new(self.clone(), crate::SendGame::new(chat_id, game_short_name))
    }
    /// Use this method to set the score of the specified user in a game message. On success, if the message is not an inline message, the [Message](https://core.telegram.org/bots/api#message) is returned; otherwise, _True_ is returned. Returns an error if the new score is not greater than the user's current score in the chat and _force_ is _False_.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#setgamescore)
    #[must_use = "requests do nothing until awaited"]
    pub fn set_game_score(
        &self,
        user_id: impl Into<crate::UserId>,
        score: impl Into<i64>,
    ) -> crate::Request<crate::SetGameScore> {
        crate::Request::new(self.clone(), crate::SetGameScore::new(user_id, score))
    }
    /// Use this method to get data for high score tables. Will return the score of the specified user and several of their neighbors in a game. Returns an Array of [GameHighScore](https://core.telegram.org/bots/api#gamehighscore) objects.
    ///
    /// > This method will currently return scores for the target user, plus two of their closest neighbors on each side. Will also return the top three users if the user and their neighbors are not among them. Please note that this behavior is subject to change.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getgamehighscores)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_game_high_scores(
        &self,
        user_id: impl Into<crate::UserId>,
    ) -> crate::Request<crate::GetGameHighScores> {
        crate::Request::new(self.clone(), crate::GetGameHighScores::new(user_id))
    }
    /// A simple method for testing your bot's authentication token. Requires no parameters. Returns information about the bot in the form of a [BotFullInfo](https://core.telegram.org/bots/api#botfullinfo) object.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#getme)
    #[must_use = "requests do nothing until awaited"]
    pub fn get_me_full(&self) -> crate::Request<crate::GetMeFull> {
        crate::Request::new(self.clone(), crate::GetMeFull::new())
    }
}
