#[test]
fn request_get_updates() {
    let source = include_str!("methods/GetUpdates.json");
    let original = round_trip::<paperplane_client::GetUpdates>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_updates()
        .offset(original.offset.unwrap())
        .limit(original.limit.unwrap())
        .timeout(original.timeout.unwrap())
        .allowed_updates(original.allowed_updates.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_webhook() {
    let source = include_str!("methods/SetWebhook.json");
    let original = round_trip::<paperplane_client::SetWebhook>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_webhook(original.url.clone())
        .url(original.url.clone())
        .certificate(original.certificate.clone().unwrap())
        .ip_address(original.ip_address.clone().unwrap())
        .max_connections(original.max_connections.unwrap())
        .allowed_updates(original.allowed_updates.clone().unwrap())
        .drop_pending_updates(original.drop_pending_updates.unwrap())
        .secret_token(original.secret_token.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_delete_webhook() {
    let source = include_str!("methods/DeleteWebhook.json");
    let original = round_trip::<paperplane_client::DeleteWebhook>(source);
    let (bot, journal) = bot();
    let request = bot
        .delete_webhook()
        .drop_pending_updates(original.drop_pending_updates.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_webhook_info() {
    let source = include_str!("methods/GetWebhookInfo.json");
    let original = round_trip::<paperplane_client::GetWebhookInfo>(source);
    let (bot, journal) = bot();
    let request = bot.get_webhook_info();
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_me() {
    let source = include_str!("methods/GetMe.json");
    let original = round_trip::<paperplane_client::GetMeFull>(source);
    let (bot, journal) = bot();
    let request = bot.get_me_full();
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_log_out() {
    let source = include_str!("methods/LogOut.json");
    let original = round_trip::<paperplane_client::LogOut>(source);
    let (bot, journal) = bot();
    let request = bot.log_out();
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_close() {
    let source = include_str!("methods/Close.json");
    let original = round_trip::<paperplane_client::Close>(source);
    let (bot, journal) = bot();
    let request = bot.close();
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_message() {
    let source = include_str!("methods/SendMessage.json");
    let original = round_trip::<paperplane_client::SendMessage>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_message(original.chat_id.clone().unwrap(), original.text.clone())
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .ephemeral_message_parameters(original.ephemeral_message_parameters.clone().unwrap())
        .text(original.text.clone())
        .parse_mode(original.parse_mode.clone().unwrap())
        .entities(original.entities.clone().unwrap())
        .link_preview_options(original.link_preview_options.clone().unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_forward_message() {
    let source = include_str!("methods/ForwardMessage.json");
    let original = round_trip::<paperplane_client::ForwardMessage>(source);
    let (bot, journal) = bot();
    let request = bot
        .forward_message(
            original.chat_id.clone(),
            original.from_chat_id.clone(),
            original.message_id,
        )
        .chat_id(original.chat_id.clone())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .from_chat_id(original.from_chat_id.clone())
        .video_start_timestamp(original.video_start_timestamp.unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .message_id(original.message_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_forward_messages() {
    let source = include_str!("methods/ForwardMessages.json");
    let original = round_trip::<paperplane_client::ForwardMessages>(source);
    let (bot, journal) = bot();
    let request = bot
        .forward_messages(
            original.chat_id.clone(),
            original.from_chat_id.clone(),
            original.message_ids.clone(),
        )
        .chat_id(original.chat_id.clone())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .from_chat_id(original.from_chat_id.clone())
        .message_ids(original.message_ids.clone())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_copy_message() {
    let source = include_str!("methods/CopyMessage.json");
    let original = round_trip::<paperplane_client::CopyMessage>(source);
    let (bot, journal) = bot();
    let request = bot
        .copy_message(
            original.chat_id.clone(),
            original.from_chat_id.clone(),
            original.message_id,
        )
        .chat_id(original.chat_id.clone())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .from_chat_id(original.from_chat_id.clone())
        .message_id(original.message_id)
        .video_start_timestamp(original.video_start_timestamp.unwrap())
        .caption(original.caption.clone().unwrap())
        .parse_mode(original.parse_mode.clone().unwrap())
        .caption_entities(original.caption_entities.clone().unwrap())
        .show_caption_above_media(original.show_caption_above_media.unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_copy_messages() {
    let source = include_str!("methods/CopyMessages.json");
    let original = round_trip::<paperplane_client::CopyMessages>(source);
    let (bot, journal) = bot();
    let request = bot
        .copy_messages(
            original.chat_id.clone(),
            original.from_chat_id.clone(),
            original.message_ids.clone(),
        )
        .chat_id(original.chat_id.clone())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .from_chat_id(original.from_chat_id.clone())
        .message_ids(original.message_ids.clone())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .remove_caption(original.remove_caption.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_photo() {
    let source = include_str!("methods/SendPhoto.json");
    let original = round_trip::<paperplane_client::SendPhoto>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_photo(original.chat_id.clone().unwrap(), original.photo.clone())
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .ephemeral_message_parameters(original.ephemeral_message_parameters.clone().unwrap())
        .photo(original.photo.clone())
        .caption(original.caption.clone().unwrap())
        .parse_mode(original.parse_mode.clone().unwrap())
        .caption_entities(original.caption_entities.clone().unwrap())
        .show_caption_above_media(original.show_caption_above_media.unwrap())
        .has_spoiler(original.has_spoiler.unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_live_photo() {
    let source = include_str!("methods/SendLivePhoto.json");
    let original = round_trip::<paperplane_client::SendLivePhoto>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_live_photo(
            original.chat_id.clone().unwrap(),
            original.live_photo.clone(),
            original.photo.clone(),
        )
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .ephemeral_message_parameters(original.ephemeral_message_parameters.clone().unwrap())
        .live_photo(original.live_photo.clone())
        .photo(original.photo.clone())
        .caption(original.caption.clone().unwrap())
        .parse_mode(original.parse_mode.clone().unwrap())
        .caption_entities(original.caption_entities.clone().unwrap())
        .show_caption_above_media(original.show_caption_above_media.unwrap())
        .has_spoiler(original.has_spoiler.unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_audio() {
    let source = include_str!("methods/SendAudio.json");
    let original = round_trip::<paperplane_client::SendAudio>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_audio(original.chat_id.clone().unwrap(), original.audio.clone())
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .ephemeral_message_parameters(original.ephemeral_message_parameters.clone().unwrap())
        .audio(original.audio.clone())
        .caption(original.caption.clone().unwrap())
        .parse_mode(original.parse_mode.clone().unwrap())
        .caption_entities(original.caption_entities.clone().unwrap())
        .duration(original.duration.unwrap())
        .performer(original.performer.clone().unwrap())
        .title(original.title.clone().unwrap())
        .thumbnail(original.thumbnail.clone().unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_document() {
    let source = include_str!("methods/SendDocument.json");
    let original = round_trip::<paperplane_client::SendDocument>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_document(original.chat_id.clone().unwrap(), original.document.clone())
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .ephemeral_message_parameters(original.ephemeral_message_parameters.clone().unwrap())
        .document(original.document.clone())
        .thumbnail(original.thumbnail.clone().unwrap())
        .caption(original.caption.clone().unwrap())
        .parse_mode(original.parse_mode.clone().unwrap())
        .caption_entities(original.caption_entities.clone().unwrap())
        .disable_content_type_detection(original.disable_content_type_detection.unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_video() {
    let source = include_str!("methods/SendVideo.json");
    let original = round_trip::<paperplane_client::SendVideo>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_video(original.chat_id.clone().unwrap(), original.video.clone())
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .ephemeral_message_parameters(original.ephemeral_message_parameters.clone().unwrap())
        .video(original.video.clone())
        .duration(original.duration.unwrap())
        .width(original.width.unwrap())
        .height(original.height.unwrap())
        .thumbnail(original.thumbnail.clone().unwrap())
        .cover(original.cover.clone().unwrap())
        .start_timestamp(original.start_timestamp.unwrap())
        .caption(original.caption.clone().unwrap())
        .parse_mode(original.parse_mode.clone().unwrap())
        .caption_entities(original.caption_entities.clone().unwrap())
        .show_caption_above_media(original.show_caption_above_media.unwrap())
        .has_spoiler(original.has_spoiler.unwrap())
        .supports_streaming(original.supports_streaming.unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_animation() {
    let source = include_str!("methods/SendAnimation.json");
    let original = round_trip::<paperplane_client::SendAnimation>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_animation(
            original.chat_id.clone().unwrap(),
            original.animation.clone(),
        )
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .ephemeral_message_parameters(original.ephemeral_message_parameters.clone().unwrap())
        .animation(original.animation.clone())
        .duration(original.duration.unwrap())
        .width(original.width.unwrap())
        .height(original.height.unwrap())
        .thumbnail(original.thumbnail.clone().unwrap())
        .caption(original.caption.clone().unwrap())
        .parse_mode(original.parse_mode.clone().unwrap())
        .caption_entities(original.caption_entities.clone().unwrap())
        .show_caption_above_media(original.show_caption_above_media.unwrap())
        .has_spoiler(original.has_spoiler.unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_voice() {
    let source = include_str!("methods/SendVoice.json");
    let original = round_trip::<paperplane_client::SendVoice>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_voice(original.chat_id.clone().unwrap(), original.voice.clone())
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .ephemeral_message_parameters(original.ephemeral_message_parameters.clone().unwrap())
        .voice(original.voice.clone())
        .caption(original.caption.clone().unwrap())
        .parse_mode(original.parse_mode.clone().unwrap())
        .caption_entities(original.caption_entities.clone().unwrap())
        .duration(original.duration.unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_video_note() {
    let source = include_str!("methods/SendVideoNote.json");
    let original = round_trip::<paperplane_client::SendVideoNote>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_video_note(
            original.chat_id.clone().unwrap(),
            original.video_note.clone(),
        )
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .ephemeral_message_parameters(original.ephemeral_message_parameters.clone().unwrap())
        .video_note(original.video_note.clone())
        .duration(original.duration.unwrap())
        .length(original.length.unwrap())
        .thumbnail(original.thumbnail.clone().unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_widget() {
    let source = include_str!("methods/SendWidget.json");
    let original = round_trip::<paperplane_client::SendWidget>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_widget(original.chat_id.clone(), original.html.clone())
        .chat_id(original.chat_id.clone())
        .message_thread_id(original.message_thread_id.unwrap())
        .html(original.html.clone())
        .width(original.width.unwrap())
        .height(original.height.unwrap())
        .public_data(original.public_data.clone().unwrap())
        .chat_data(original.chat_data.clone().unwrap())
        .caption(original.caption.clone().unwrap())
        .parse_mode(original.parse_mode.clone().unwrap())
        .caption_entities(original.caption_entities.clone().unwrap())
        .show_caption_above_media(original.show_caption_above_media.unwrap())
        .allow_queries(original.allow_queries.unwrap())
        .is_shared(original.is_shared.unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_shared_widget() {
    let source = include_str!("methods/SendSharedWidget.json");
    let original = round_trip::<paperplane_client::SendSharedWidget>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_shared_widget(original.chat_id.clone(), original.widget_id.clone())
        .chat_id(original.chat_id.clone())
        .message_thread_id(original.message_thread_id.unwrap())
        .widget_id(original.widget_id.clone())
        .chat_data(original.chat_data.clone().unwrap())
        .caption(original.caption.clone().unwrap())
        .parse_mode(original.parse_mode.clone().unwrap())
        .caption_entities(original.caption_entities.clone().unwrap())
        .show_caption_above_media(original.show_caption_above_media.unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_paid_media() {
    let source = include_str!("methods/SendPaidMedia.json");
    let original = round_trip::<paperplane_client::SendPaidMedia>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_paid_media(
            original.chat_id.clone(),
            original.star_count,
            original.media.clone(),
        )
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .star_count(original.star_count)
        .media(original.media.clone())
        .set_payload(original.payload.clone().unwrap())
        .caption(original.caption.clone().unwrap())
        .parse_mode(original.parse_mode.clone().unwrap())
        .caption_entities(original.caption_entities.clone().unwrap())
        .show_caption_above_media(original.show_caption_above_media.unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_media_group() {
    let source = include_str!("methods/SendMediaGroup.json");
    let original = round_trip::<paperplane_client::SendMediaGroup>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_media_group(original.chat_id.clone(), original.media.clone())
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .media(original.media.clone())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_location() {
    let source = include_str!("methods/SendLocation.json");
    let original = round_trip::<paperplane_client::SendLocation>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_location(
            original.chat_id.clone().unwrap(),
            original.latitude,
            original.longitude,
        )
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .ephemeral_message_parameters(original.ephemeral_message_parameters.clone().unwrap())
        .latitude(original.latitude)
        .longitude(original.longitude)
        .horizontal_accuracy(original.horizontal_accuracy.unwrap())
        .live_period(original.live_period.unwrap())
        .heading(original.heading.unwrap())
        .proximity_alert_radius(original.proximity_alert_radius.unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_venue() {
    let source = include_str!("methods/SendVenue.json");
    let original = round_trip::<paperplane_client::SendVenue>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_venue(
            original.chat_id.clone().unwrap(),
            original.latitude,
            original.longitude,
            original.title.clone(),
            original.address.clone(),
        )
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .ephemeral_message_parameters(original.ephemeral_message_parameters.clone().unwrap())
        .latitude(original.latitude)
        .longitude(original.longitude)
        .title(original.title.clone())
        .address(original.address.clone())
        .foursquare_id(original.foursquare_id.clone().unwrap())
        .foursquare_type(original.foursquare_type.clone().unwrap())
        .google_place_id(original.google_place_id.clone().unwrap())
        .google_place_type(original.google_place_type.clone().unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_contact() {
    let source = include_str!("methods/SendContact.json");
    let original = round_trip::<paperplane_client::SendContact>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_contact(
            original.chat_id.clone().unwrap(),
            original.phone_number.clone(),
            original.first_name.clone(),
        )
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .ephemeral_message_parameters(original.ephemeral_message_parameters.clone().unwrap())
        .phone_number(original.phone_number.clone())
        .first_name(original.first_name.clone())
        .last_name(original.last_name.clone().unwrap())
        .vcard(original.vcard.clone().unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_poll() {
    let source = include_str!("methods/SendPoll.json");
    let original = round_trip::<paperplane_client::SendPoll>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_poll(
            original.chat_id.clone(),
            original.question.clone(),
            original.options.clone(),
        )
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone())
        .message_thread_id(original.message_thread_id.unwrap())
        .question(original.question.clone())
        .question_parse_mode(original.question_parse_mode.clone().unwrap())
        .question_entities(original.question_entities.clone().unwrap())
        .options(original.options.clone())
        .is_anonymous(original.is_anonymous.unwrap())
        .kind(original.kind.clone().unwrap())
        .allows_multiple_answers(original.allows_multiple_answers.unwrap())
        .allows_revoting(original.allows_revoting.unwrap())
        .shuffle_options(original.shuffle_options.unwrap())
        .allow_adding_options(original.allow_adding_options.unwrap())
        .hide_results_until_closes(original.hide_results_until_closes.unwrap())
        .members_only(original.members_only.unwrap())
        .country_codes(original.country_codes.clone().unwrap())
        .correct_option_ids(original.correct_option_ids.clone().unwrap())
        .explanation(original.explanation.clone().unwrap())
        .explanation_parse_mode(original.explanation_parse_mode.clone().unwrap())
        .explanation_entities(original.explanation_entities.clone().unwrap())
        .explanation_media(original.explanation_media.clone().unwrap())
        .open_period(original.open_period.unwrap())
        .close_date(original.close_date.unwrap())
        .is_closed(original.is_closed.unwrap())
        .description(original.description.clone().unwrap())
        .description_parse_mode(original.description_parse_mode.clone().unwrap())
        .description_entities(original.description_entities.clone().unwrap())
        .media(original.media.clone().unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_checklist() {
    let source = include_str!("methods/SendChecklist.json");
    let original = round_trip::<paperplane_client::SendChecklist>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_checklist(
            original.business_connection_id.clone(),
            original.chat_id.clone(),
            original.checklist.clone(),
        )
        .business_connection_id(original.business_connection_id.clone())
        .chat_id(original.chat_id.clone())
        .checklist(original.checklist.clone())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_dice() {
    let source = include_str!("methods/SendDice.json");
    let original = round_trip::<paperplane_client::SendDice>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_dice(original.chat_id.clone())
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .emoji(original.emoji.clone().unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_message_draft() {
    let source = include_str!("methods/SendMessageDraft.json");
    let original = round_trip::<paperplane_client::SendMessageDraft>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_message_draft(original.chat_id, original.draft_id)
        .chat_id(original.chat_id)
        .message_thread_id(original.message_thread_id.unwrap())
        .draft_id(original.draft_id)
        .text(original.text.clone().unwrap())
        .parse_mode(original.parse_mode.clone().unwrap())
        .entities(original.entities.clone().unwrap())
        .can_stop(original.can_stop.unwrap())
        .keep_on_stop(original.keep_on_stop.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_chat_action() {
    let source = include_str!("methods/SendChatAction.json");
    let original = round_trip::<paperplane_client::SendChatAction>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_chat_action(original.chat_id.clone(), original.action.clone())
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone())
        .message_thread_id(original.message_thread_id.unwrap())
        .action(original.action.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_message_reaction() {
    let source = include_str!("methods/SetMessageReaction.json");
    let original = round_trip::<paperplane_client::SetMessageReaction>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_message_reaction(original.chat_id.clone(), original.message_id)
        .chat_id(original.chat_id.clone())
        .message_id(original.message_id)
        .reaction(original.reaction.clone().unwrap())
        .is_big(original.is_big.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_user_profile_photos() {
    let source = include_str!("methods/GetUserProfilePhotos.json");
    let original = round_trip::<paperplane_client::GetUserProfilePhotos>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_user_profile_photos(original.user_id)
        .user_id(original.user_id)
        .offset(original.offset.unwrap())
        .limit(original.limit.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_user_profile_audios() {
    let source = include_str!("methods/GetUserProfileAudios.json");
    let original = round_trip::<paperplane_client::GetUserProfileAudios>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_user_profile_audios(original.user_id)
        .user_id(original.user_id)
        .offset(original.offset.unwrap())
        .limit(original.limit.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_user_emoji_status() {
    let source = include_str!("methods/SetUserEmojiStatus.json");
    let original = round_trip::<paperplane_client::SetUserEmojiStatus>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_user_emoji_status(original.user_id)
        .user_id(original.user_id)
        .emoji_status_custom_emoji_id(original.emoji_status_custom_emoji_id.clone().unwrap())
        .emoji_status_expiration_date(original.emoji_status_expiration_date.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_file() {
    let source = include_str!("methods/GetFile.json");
    let original = round_trip::<paperplane_client::GetFile>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_file(original.file_id.clone())
        .file_id(original.file_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_ban_chat_member() {
    let source = include_str!("methods/BanChatMember.json");
    let original = round_trip::<paperplane_client::BanChatMember>(source);
    let (bot, journal) = bot();
    let request = bot
        .ban_chat_member(original.chat_id.clone(), original.user_id)
        .chat_id(original.chat_id.clone())
        .user_id(original.user_id)
        .until_date(original.until_date.unwrap())
        .revoke_messages(original.revoke_messages.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_unban_chat_member() {
    let source = include_str!("methods/UnbanChatMember.json");
    let original = round_trip::<paperplane_client::UnbanChatMember>(source);
    let (bot, journal) = bot();
    let request = bot
        .unban_chat_member(original.chat_id.clone(), original.user_id)
        .chat_id(original.chat_id.clone())
        .user_id(original.user_id)
        .only_if_banned(original.only_if_banned.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_restrict_chat_member() {
    let source = include_str!("methods/RestrictChatMember.json");
    let original = round_trip::<paperplane_client::RestrictChatMember>(source);
    let (bot, journal) = bot();
    let request = bot
        .restrict_chat_member(
            original.chat_id.clone(),
            original.user_id,
            original.permissions.clone(),
        )
        .chat_id(original.chat_id.clone())
        .user_id(original.user_id)
        .permissions(original.permissions.clone())
        .use_independent_chat_permissions(original.use_independent_chat_permissions.unwrap())
        .until_date(original.until_date.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_promote_chat_member() {
    let source = include_str!("methods/PromoteChatMember.json");
    let original = round_trip::<paperplane_client::PromoteChatMember>(source);
    let (bot, journal) = bot();
    let request = bot
        .promote_chat_member(original.chat_id.clone(), original.user_id)
        .chat_id(original.chat_id.clone())
        .user_id(original.user_id)
        .is_anonymous(original.is_anonymous.unwrap())
        .can_manage_chat(original.can_manage_chat.unwrap())
        .can_delete_messages(original.can_delete_messages.unwrap())
        .can_manage_video_chats(original.can_manage_video_chats.unwrap())
        .can_restrict_members(original.can_restrict_members.unwrap())
        .can_promote_members(original.can_promote_members.unwrap())
        .can_change_info(original.can_change_info.unwrap())
        .can_invite_users(original.can_invite_users.unwrap())
        .can_post_stories(original.can_post_stories.unwrap())
        .can_edit_stories(original.can_edit_stories.unwrap())
        .can_delete_stories(original.can_delete_stories.unwrap())
        .can_post_messages(original.can_post_messages.unwrap())
        .can_edit_messages(original.can_edit_messages.unwrap())
        .can_pin_messages(original.can_pin_messages.unwrap())
        .can_manage_topics(original.can_manage_topics.unwrap())
        .can_manage_direct_messages(original.can_manage_direct_messages.unwrap())
        .can_manage_tags(original.can_manage_tags.unwrap())
        .can_send_welcome_messages(original.can_send_welcome_messages.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_chat_administrator_custom_title() {
    let source = include_str!("methods/SetChatAdministratorCustomTitle.json");
    let original = round_trip::<paperplane_client::SetChatAdministratorCustomTitle>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_chat_administrator_custom_title(
            original.chat_id.clone(),
            original.user_id,
            original.custom_title.clone(),
        )
        .chat_id(original.chat_id.clone())
        .user_id(original.user_id)
        .custom_title(original.custom_title.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_chat_member_tag() {
    let source = include_str!("methods/SetChatMemberTag.json");
    let original = round_trip::<paperplane_client::SetChatMemberTag>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_chat_member_tag(original.chat_id.clone(), original.user_id)
        .chat_id(original.chat_id.clone())
        .user_id(original.user_id)
        .tag(original.tag.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_ban_chat_sender_chat() {
    let source = include_str!("methods/BanChatSenderChat.json");
    let original = round_trip::<paperplane_client::BanChatSenderChat>(source);
    let (bot, journal) = bot();
    let request = bot
        .ban_chat_sender_chat(original.chat_id.clone(), original.sender_chat_id)
        .chat_id(original.chat_id.clone())
        .sender_chat_id(original.sender_chat_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_unban_chat_sender_chat() {
    let source = include_str!("methods/UnbanChatSenderChat.json");
    let original = round_trip::<paperplane_client::UnbanChatSenderChat>(source);
    let (bot, journal) = bot();
    let request = bot
        .unban_chat_sender_chat(original.chat_id.clone(), original.sender_chat_id)
        .chat_id(original.chat_id.clone())
        .sender_chat_id(original.sender_chat_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_chat_permissions() {
    let source = include_str!("methods/SetChatPermissions.json");
    let original = round_trip::<paperplane_client::SetChatPermissions>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_chat_permissions(original.chat_id.clone(), original.permissions.clone())
        .chat_id(original.chat_id.clone())
        .permissions(original.permissions.clone())
        .use_independent_chat_permissions(original.use_independent_chat_permissions.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_export_chat_invite_link() {
    let source = include_str!("methods/ExportChatInviteLink.json");
    let original = round_trip::<paperplane_client::ExportChatInviteLink>(source);
    let (bot, journal) = bot();
    let request = bot
        .export_chat_invite_link(original.chat_id.clone())
        .chat_id(original.chat_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_create_chat_invite_link() {
    let source = include_str!("methods/CreateChatInviteLink.json");
    let original = round_trip::<paperplane_client::CreateChatInviteLink>(source);
    let (bot, journal) = bot();
    let request = bot
        .create_chat_invite_link(original.chat_id.clone())
        .chat_id(original.chat_id.clone())
        .name(original.name.clone().unwrap())
        .expire_date(original.expire_date.unwrap())
        .member_limit(original.member_limit.unwrap())
        .creates_join_request(original.creates_join_request.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_edit_chat_invite_link() {
    let source = include_str!("methods/EditChatInviteLink.json");
    let original = round_trip::<paperplane_client::EditChatInviteLink>(source);
    let (bot, journal) = bot();
    let request = bot
        .edit_chat_invite_link(original.chat_id.clone(), original.invite_link.clone())
        .chat_id(original.chat_id.clone())
        .invite_link(original.invite_link.clone())
        .name(original.name.clone().unwrap())
        .expire_date(original.expire_date.unwrap())
        .member_limit(original.member_limit.unwrap())
        .creates_join_request(original.creates_join_request.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_create_chat_subscription_invite_link() {
    let source = include_str!("methods/CreateChatSubscriptionInviteLink.json");
    let original = round_trip::<paperplane_client::CreateChatSubscriptionInviteLink>(source);
    let (bot, journal) = bot();
    let request = bot
        .create_chat_subscription_invite_link(
            original.chat_id.clone(),
            original.subscription_period,
            original.subscription_price,
        )
        .chat_id(original.chat_id.clone())
        .name(original.name.clone().unwrap())
        .subscription_period(original.subscription_period)
        .subscription_price(original.subscription_price);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_edit_chat_subscription_invite_link() {
    let source = include_str!("methods/EditChatSubscriptionInviteLink.json");
    let original = round_trip::<paperplane_client::EditChatSubscriptionInviteLink>(source);
    let (bot, journal) = bot();
    let request = bot
        .edit_chat_subscription_invite_link(original.chat_id.clone(), original.invite_link.clone())
        .chat_id(original.chat_id.clone())
        .invite_link(original.invite_link.clone())
        .name(original.name.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_revoke_chat_invite_link() {
    let source = include_str!("methods/RevokeChatInviteLink.json");
    let original = round_trip::<paperplane_client::RevokeChatInviteLink>(source);
    let (bot, journal) = bot();
    let request = bot
        .revoke_chat_invite_link(original.chat_id.clone(), original.invite_link.clone())
        .chat_id(original.chat_id.clone())
        .invite_link(original.invite_link.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_approve_chat_join_request() {
    let source = include_str!("methods/ApproveChatJoinRequest.json");
    let original = round_trip::<paperplane_client::ApproveChatJoinRequest>(source);
    let (bot, journal) = bot();
    let request = bot
        .approve_chat_join_request(original.chat_id.clone(), original.user_id)
        .chat_id(original.chat_id.clone())
        .user_id(original.user_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_decline_chat_join_request() {
    let source = include_str!("methods/DeclineChatJoinRequest.json");
    let original = round_trip::<paperplane_client::DeclineChatJoinRequest>(source);
    let (bot, journal) = bot();
    let request = bot
        .decline_chat_join_request(original.chat_id.clone(), original.user_id)
        .chat_id(original.chat_id.clone())
        .user_id(original.user_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_answer_chat_join_request_query() {
    let source = include_str!("methods/AnswerChatJoinRequestQuery.json");
    let original = round_trip::<paperplane_client::AnswerChatJoinRequestQuery>(source);
    let (bot, journal) = bot();
    let request = bot
        .answer_chat_join_request_query(
            original.chat_join_request_query_id.clone(),
            original.result.clone(),
        )
        .chat_join_request_query_id(original.chat_join_request_query_id.clone())
        .result(original.result.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_chat_join_request_web_app() {
    let source = include_str!("methods/SendChatJoinRequestWebApp.json");
    let original = round_trip::<paperplane_client::SendChatJoinRequestWebApp>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_chat_join_request_web_app(
            original.chat_join_request_query_id.clone(),
            original.web_app_url.clone(),
        )
        .chat_join_request_query_id(original.chat_join_request_query_id.clone())
        .web_app_url(original.web_app_url.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_chat_photo() {
    let source = include_str!("methods/SetChatPhoto.json");
    let original = round_trip::<paperplane_client::SetChatPhoto>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_chat_photo(original.chat_id.clone(), original.photo.clone())
        .chat_id(original.chat_id.clone())
        .photo(original.photo.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_delete_chat_photo() {
    let source = include_str!("methods/DeleteChatPhoto.json");
    let original = round_trip::<paperplane_client::DeleteChatPhoto>(source);
    let (bot, journal) = bot();
    let request = bot
        .delete_chat_photo(original.chat_id.clone())
        .chat_id(original.chat_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_chat_title() {
    let source = include_str!("methods/SetChatTitle.json");
    let original = round_trip::<paperplane_client::SetChatTitle>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_chat_title(original.chat_id.clone(), original.title.clone())
        .chat_id(original.chat_id.clone())
        .title(original.title.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_chat_description() {
    let source = include_str!("methods/SetChatDescription.json");
    let original = round_trip::<paperplane_client::SetChatDescription>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_chat_description(original.chat_id.clone())
        .chat_id(original.chat_id.clone())
        .description(original.description.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_pin_chat_message() {
    let source = include_str!("methods/PinChatMessage.json");
    let original = round_trip::<paperplane_client::PinChatMessage>(source);
    let (bot, journal) = bot();
    let request = bot
        .pin_chat_message(original.chat_id.clone(), original.message_id)
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone())
        .message_id(original.message_id)
        .disable_notification(original.disable_notification.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_unpin_chat_message() {
    let source = include_str!("methods/UnpinChatMessage.json");
    let original = round_trip::<paperplane_client::UnpinChatMessage>(source);
    let (bot, journal) = bot();
    let request = bot
        .unpin_chat_message(original.chat_id.clone())
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone())
        .message_id(original.message_id.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_unpin_all_chat_messages() {
    let source = include_str!("methods/UnpinAllChatMessages.json");
    let original = round_trip::<paperplane_client::UnpinAllChatMessages>(source);
    let (bot, journal) = bot();
    let request = bot
        .unpin_all_chat_messages(original.chat_id.clone())
        .chat_id(original.chat_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_leave_chat() {
    let source = include_str!("methods/LeaveChat.json");
    let original = round_trip::<paperplane_client::LeaveChat>(source);
    let (bot, journal) = bot();
    let request = bot
        .leave_chat(original.chat_id.clone())
        .chat_id(original.chat_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_chat() {
    let source = include_str!("methods/GetChat.json");
    let original = round_trip::<paperplane_client::GetChat>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_chat(original.chat_id.clone())
        .chat_id(original.chat_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_chat_administrators() {
    let source = include_str!("methods/GetChatAdministrators.json");
    let original = round_trip::<paperplane_client::GetChatAdministrators>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_chat_administrators(original.chat_id.clone())
        .chat_id(original.chat_id.clone())
        .return_bots(original.return_bots.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_chat_member_count() {
    let source = include_str!("methods/GetChatMemberCount.json");
    let original = round_trip::<paperplane_client::GetChatMemberCount>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_chat_member_count(original.chat_id.clone())
        .chat_id(original.chat_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_chat_member() {
    let source = include_str!("methods/GetChatMember.json");
    let original = round_trip::<paperplane_client::GetChatMember>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_chat_member(original.chat_id.clone(), original.user_id)
        .chat_id(original.chat_id.clone())
        .user_id(original.user_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_chat_share_theme_backdrops() {
    let source = include_str!("methods/GetChatShareThemeBackdrops.json");
    let original = round_trip::<paperplane_client::GetChatShareThemeBackdrops>(source);
    let (bot, journal) = bot();
    let request = bot.get_chat_share_theme_backdrops();
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_user_personal_chat_messages() {
    let source = include_str!("methods/GetUserPersonalChatMessages.json");
    let original = round_trip::<paperplane_client::GetUserPersonalChatMessages>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_user_personal_chat_messages(original.user_id, original.limit)
        .user_id(original.user_id)
        .limit(original.limit);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_chat_sticker_set() {
    let source = include_str!("methods/SetChatStickerSet.json");
    let original = round_trip::<paperplane_client::SetChatStickerSet>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_chat_sticker_set(original.chat_id.clone(), original.sticker_set_name.clone())
        .chat_id(original.chat_id.clone())
        .sticker_set_name(original.sticker_set_name.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_delete_chat_sticker_set() {
    let source = include_str!("methods/DeleteChatStickerSet.json");
    let original = round_trip::<paperplane_client::DeleteChatStickerSet>(source);
    let (bot, journal) = bot();
    let request = bot
        .delete_chat_sticker_set(original.chat_id.clone())
        .chat_id(original.chat_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_forum_topic_icon_stickers() {
    let source = include_str!("methods/GetForumTopicIconStickers.json");
    let original = round_trip::<paperplane_client::GetForumTopicIconStickers>(source);
    let (bot, journal) = bot();
    let request = bot.get_forum_topic_icon_stickers();
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_create_forum_topic() {
    let source = include_str!("methods/CreateForumTopic.json");
    let original = round_trip::<paperplane_client::CreateForumTopic>(source);
    let (bot, journal) = bot();
    let request = bot
        .create_forum_topic(original.chat_id.clone(), original.name.clone())
        .chat_id(original.chat_id.clone())
        .name(original.name.clone())
        .icon_color(original.icon_color.unwrap())
        .icon_custom_emoji_id(original.icon_custom_emoji_id.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_edit_forum_topic() {
    let source = include_str!("methods/EditForumTopic.json");
    let original = round_trip::<paperplane_client::EditForumTopic>(source);
    let (bot, journal) = bot();
    let request = bot
        .edit_forum_topic(original.chat_id.clone(), original.message_thread_id)
        .chat_id(original.chat_id.clone())
        .message_thread_id(original.message_thread_id)
        .name(original.name.clone().unwrap())
        .icon_custom_emoji_id(original.icon_custom_emoji_id.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_close_forum_topic() {
    let source = include_str!("methods/CloseForumTopic.json");
    let original = round_trip::<paperplane_client::CloseForumTopic>(source);
    let (bot, journal) = bot();
    let request = bot
        .close_forum_topic(original.chat_id.clone(), original.message_thread_id)
        .chat_id(original.chat_id.clone())
        .message_thread_id(original.message_thread_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_reopen_forum_topic() {
    let source = include_str!("methods/ReopenForumTopic.json");
    let original = round_trip::<paperplane_client::ReopenForumTopic>(source);
    let (bot, journal) = bot();
    let request = bot
        .reopen_forum_topic(original.chat_id.clone(), original.message_thread_id)
        .chat_id(original.chat_id.clone())
        .message_thread_id(original.message_thread_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_delete_forum_topic() {
    let source = include_str!("methods/DeleteForumTopic.json");
    let original = round_trip::<paperplane_client::DeleteForumTopic>(source);
    let (bot, journal) = bot();
    let request = bot
        .delete_forum_topic(original.chat_id.clone(), original.message_thread_id)
        .chat_id(original.chat_id.clone())
        .message_thread_id(original.message_thread_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_unpin_all_forum_topic_messages() {
    let source = include_str!("methods/UnpinAllForumTopicMessages.json");
    let original = round_trip::<paperplane_client::UnpinAllForumTopicMessages>(source);
    let (bot, journal) = bot();
    let request = bot
        .unpin_all_forum_topic_messages(original.chat_id.clone(), original.message_thread_id)
        .chat_id(original.chat_id.clone())
        .message_thread_id(original.message_thread_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_edit_general_forum_topic() {
    let source = include_str!("methods/EditGeneralForumTopic.json");
    let original = round_trip::<paperplane_client::EditGeneralForumTopic>(source);
    let (bot, journal) = bot();
    let request = bot
        .edit_general_forum_topic(original.chat_id.clone(), original.name.clone())
        .chat_id(original.chat_id.clone())
        .name(original.name.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_close_general_forum_topic() {
    let source = include_str!("methods/CloseGeneralForumTopic.json");
    let original = round_trip::<paperplane_client::CloseGeneralForumTopic>(source);
    let (bot, journal) = bot();
    let request = bot
        .close_general_forum_topic(original.chat_id.clone())
        .chat_id(original.chat_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_reopen_general_forum_topic() {
    let source = include_str!("methods/ReopenGeneralForumTopic.json");
    let original = round_trip::<paperplane_client::ReopenGeneralForumTopic>(source);
    let (bot, journal) = bot();
    let request = bot
        .reopen_general_forum_topic(original.chat_id.clone())
        .chat_id(original.chat_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_hide_general_forum_topic() {
    let source = include_str!("methods/HideGeneralForumTopic.json");
    let original = round_trip::<paperplane_client::HideGeneralForumTopic>(source);
    let (bot, journal) = bot();
    let request = bot
        .hide_general_forum_topic(original.chat_id.clone())
        .chat_id(original.chat_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_unhide_general_forum_topic() {
    let source = include_str!("methods/UnhideGeneralForumTopic.json");
    let original = round_trip::<paperplane_client::UnhideGeneralForumTopic>(source);
    let (bot, journal) = bot();
    let request = bot
        .unhide_general_forum_topic(original.chat_id.clone())
        .chat_id(original.chat_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_unpin_all_general_forum_topic_messages() {
    let source = include_str!("methods/UnpinAllGeneralForumTopicMessages.json");
    let original = round_trip::<paperplane_client::UnpinAllGeneralForumTopicMessages>(source);
    let (bot, journal) = bot();
    let request = bot
        .unpin_all_general_forum_topic_messages(original.chat_id.clone())
        .chat_id(original.chat_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_answer_callback_query() {
    let source = include_str!("methods/AnswerCallbackQuery.json");
    let original = round_trip::<paperplane_client::AnswerCallbackQuery>(source);
    let (bot, journal) = bot();
    let request = bot
        .answer_callback_query(original.callback_query_id.clone())
        .callback_query_id(original.callback_query_id.clone())
        .text(original.text.clone().unwrap())
        .show_alert(original.show_alert.unwrap())
        .url(original.url.clone().unwrap())
        .cache_time(original.cache_time.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_answer_widget_query() {
    let source = include_str!("methods/AnswerWidgetQuery.json");
    let original = round_trip::<paperplane_client::AnswerWidgetQuery>(source);
    let (bot, journal) = bot();
    let request = bot
        .answer_widget_query(original.widget_query_id.clone())
        .widget_query_id(original.widget_query_id.clone())
        .data(original.data.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_answer_guest_query() {
    let source = include_str!("methods/AnswerGuestQuery.json");
    let original = round_trip::<paperplane_client::AnswerGuestQuery>(source);
    let (bot, journal) = bot();
    let request = bot
        .answer_guest_query(original.guest_query_id.clone(), original.result.clone())
        .guest_query_id(original.guest_query_id.clone())
        .result(original.result.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_user_chat_boosts() {
    let source = include_str!("methods/GetUserChatBoosts.json");
    let original = round_trip::<paperplane_client::GetUserChatBoosts>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_user_chat_boosts(original.chat_id.clone(), original.user_id)
        .chat_id(original.chat_id.clone())
        .user_id(original.user_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_business_connection() {
    let source = include_str!("methods/GetBusinessConnection.json");
    let original = round_trip::<paperplane_client::GetBusinessConnection>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_business_connection(original.business_connection_id.clone())
        .business_connection_id(original.business_connection_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_managed_bot_token() {
    let source = include_str!("methods/GetManagedBotToken.json");
    let original = round_trip::<paperplane_client::GetManagedBotToken>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_managed_bot_token(original.user_id)
        .user_id(original.user_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_replace_managed_bot_token() {
    let source = include_str!("methods/ReplaceManagedBotToken.json");
    let original = round_trip::<paperplane_client::ReplaceManagedBotToken>(source);
    let (bot, journal) = bot();
    let request = bot
        .replace_managed_bot_token(original.user_id)
        .user_id(original.user_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_managed_bot_access_settings() {
    let source = include_str!("methods/GetManagedBotAccessSettings.json");
    let original = round_trip::<paperplane_client::GetManagedBotAccessSettings>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_managed_bot_access_settings(original.user_id)
        .user_id(original.user_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_managed_bot_access_settings() {
    let source = include_str!("methods/SetManagedBotAccessSettings.json");
    let original = round_trip::<paperplane_client::SetManagedBotAccessSettings>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_managed_bot_access_settings(original.user_id, original.is_access_restricted)
        .user_id(original.user_id)
        .is_access_restricted(original.is_access_restricted)
        .added_user_ids(original.added_user_ids.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_my_settings() {
    let source = include_str!("methods/SetMySettings.json");
    let original = round_trip::<paperplane_client::SetMySettings>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_my_settings()
        .supports_inline_queries(original.supports_inline_queries.unwrap())
        .inline_query_placeholder(original.inline_query_placeholder.clone().unwrap())
        .needs_inline_query_location(original.needs_inline_query_location.unwrap())
        .inline_feedback_share_denominator(original.inline_feedback_share_denominator.unwrap())
        .can_join_groups(original.can_join_groups.unwrap())
        .can_read_all_group_messages(original.can_read_all_group_messages.unwrap())
        .can_connect_to_business(original.can_connect_to_business.unwrap())
        .can_manage_bots(original.can_manage_bots.unwrap())
        .supports_guest_queries(original.supports_guest_queries.unwrap())
        .supports_join_request_queries(original.supports_join_request_queries.unwrap())
        .has_topics_enabled(original.has_topics_enabled.unwrap())
        .allows_users_to_create_topics(original.allows_users_to_create_topics.unwrap())
        .has_topic_sidebar(original.has_topic_sidebar.unwrap())
        .can_communicate_with_bots(original.can_communicate_with_bots.unwrap())
        .callback_query_mode(original.callback_query_mode.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_my_commands() {
    let source = include_str!("methods/SetMyCommands.json");
    let original = round_trip::<paperplane_client::SetMyCommands>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_my_commands(original.commands.clone())
        .commands(original.commands.clone())
        .scope(original.scope.clone().unwrap())
        .language_code(original.language_code.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_delete_my_commands() {
    let source = include_str!("methods/DeleteMyCommands.json");
    let original = round_trip::<paperplane_client::DeleteMyCommands>(source);
    let (bot, journal) = bot();
    let request = bot
        .delete_my_commands()
        .scope(original.scope.clone().unwrap())
        .language_code(original.language_code.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_my_commands() {
    let source = include_str!("methods/GetMyCommands.json");
    let original = round_trip::<paperplane_client::GetMyCommands>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_my_commands()
        .scope(original.scope.clone().unwrap())
        .language_code(original.language_code.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_my_name() {
    let source = include_str!("methods/SetMyName.json");
    let original = round_trip::<paperplane_client::SetMyName>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_my_name()
        .name(original.name.clone().unwrap())
        .language_code(original.language_code.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_my_name() {
    let source = include_str!("methods/GetMyName.json");
    let original = round_trip::<paperplane_client::GetMyName>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_my_name()
        .language_code(original.language_code.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_my_description() {
    let source = include_str!("methods/SetMyDescription.json");
    let original = round_trip::<paperplane_client::SetMyDescription>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_my_description()
        .description(original.description.clone().unwrap())
        .language_code(original.language_code.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_my_description() {
    let source = include_str!("methods/GetMyDescription.json");
    let original = round_trip::<paperplane_client::GetMyDescription>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_my_description()
        .language_code(original.language_code.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_my_short_description() {
    let source = include_str!("methods/SetMyShortDescription.json");
    let original = round_trip::<paperplane_client::SetMyShortDescription>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_my_short_description()
        .short_description(original.short_description.clone().unwrap())
        .language_code(original.language_code.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_my_short_description() {
    let source = include_str!("methods/GetMyShortDescription.json");
    let original = round_trip::<paperplane_client::GetMyShortDescription>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_my_short_description()
        .language_code(original.language_code.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_my_profile_photo() {
    let source = include_str!("methods/SetMyProfilePhoto.json");
    let original = round_trip::<paperplane_client::SetMyProfilePhoto>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_my_profile_photo(original.photo.clone())
        .photo(original.photo.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_remove_my_profile_photo() {
    let source = include_str!("methods/RemoveMyProfilePhoto.json");
    let original = round_trip::<paperplane_client::RemoveMyProfilePhoto>(source);
    let (bot, journal) = bot();
    let request = bot.remove_my_profile_photo();
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_chat_menu_button() {
    let source = include_str!("methods/SetChatMenuButton.json");
    let original = round_trip::<paperplane_client::SetChatMenuButton>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_chat_menu_button()
        .chat_id(original.chat_id.unwrap())
        .menu_button(original.menu_button.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_chat_menu_button() {
    let source = include_str!("methods/GetChatMenuButton.json");
    let original = round_trip::<paperplane_client::GetChatMenuButton>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_chat_menu_button()
        .chat_id(original.chat_id.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_my_default_administrator_rights() {
    let source = include_str!("methods/SetMyDefaultAdministratorRights.json");
    let original = round_trip::<paperplane_client::SetMyDefaultAdministratorRights>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_my_default_administrator_rights()
        .rights(original.rights.clone().unwrap())
        .for_channels(original.for_channels.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_my_default_administrator_rights() {
    let source = include_str!("methods/GetMyDefaultAdministratorRights.json");
    let original = round_trip::<paperplane_client::GetMyDefaultAdministratorRights>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_my_default_administrator_rights()
        .for_channels(original.for_channels.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_available_gifts() {
    let source = include_str!("methods/GetAvailableGifts.json");
    let original = round_trip::<paperplane_client::GetAvailableGifts>(source);
    let (bot, journal) = bot();
    let request = bot.get_available_gifts();
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_gift() {
    let source = include_str!("methods/SendGift.json");
    let original = round_trip::<paperplane_client::SendGift>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_gift(original.gift_id.clone())
        .user_id(original.user_id.unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .gift_id(original.gift_id.clone())
        .pay_for_upgrade(original.pay_for_upgrade.unwrap())
        .text(original.text.clone().unwrap())
        .text_parse_mode(original.text_parse_mode.clone().unwrap())
        .text_entities(original.text_entities.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_gift_premium_subscription() {
    let source = include_str!("methods/GiftPremiumSubscription.json");
    let original = round_trip::<paperplane_client::GiftPremiumSubscription>(source);
    let (bot, journal) = bot();
    let request = bot
        .gift_premium_subscription(original.user_id, original.month_count, original.star_count)
        .user_id(original.user_id)
        .month_count(original.month_count)
        .star_count(original.star_count)
        .text(original.text.clone().unwrap())
        .text_parse_mode(original.text_parse_mode.clone().unwrap())
        .text_entities(original.text_entities.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_verify_user() {
    let source = include_str!("methods/VerifyUser.json");
    let original = round_trip::<paperplane_client::VerifyUser>(source);
    let (bot, journal) = bot();
    let request = bot
        .verify_user(original.user_id)
        .user_id(original.user_id)
        .custom_description(original.custom_description.clone().unwrap())
        .custom_description_parse_mode(original.custom_description_parse_mode.clone().unwrap())
        .custom_description_entities(original.custom_description_entities.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_verify_chat() {
    let source = include_str!("methods/VerifyChat.json");
    let original = round_trip::<paperplane_client::VerifyChat>(source);
    let (bot, journal) = bot();
    let request = bot
        .verify_chat(original.chat_id.clone())
        .chat_id(original.chat_id.clone())
        .custom_description(original.custom_description.clone().unwrap())
        .custom_description_parse_mode(original.custom_description_parse_mode.clone().unwrap())
        .custom_description_entities(original.custom_description_entities.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_remove_user_verification() {
    let source = include_str!("methods/RemoveUserVerification.json");
    let original = round_trip::<paperplane_client::RemoveUserVerification>(source);
    let (bot, journal) = bot();
    let request = bot
        .remove_user_verification(original.user_id)
        .user_id(original.user_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_remove_chat_verification() {
    let source = include_str!("methods/RemoveChatVerification.json");
    let original = round_trip::<paperplane_client::RemoveChatVerification>(source);
    let (bot, journal) = bot();
    let request = bot
        .remove_chat_verification(original.chat_id.clone())
        .chat_id(original.chat_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_read_business_message() {
    let source = include_str!("methods/ReadBusinessMessage.json");
    let original = round_trip::<paperplane_client::ReadBusinessMessage>(source);
    let (bot, journal) = bot();
    let request = bot
        .read_business_message(
            original.business_connection_id.clone(),
            original.chat_id,
            original.message_id,
        )
        .business_connection_id(original.business_connection_id.clone())
        .chat_id(original.chat_id)
        .message_id(original.message_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_delete_business_messages() {
    let source = include_str!("methods/DeleteBusinessMessages.json");
    let original = round_trip::<paperplane_client::DeleteBusinessMessages>(source);
    let (bot, journal) = bot();
    let request = bot
        .delete_business_messages(
            original.business_connection_id.clone(),
            original.message_ids.clone(),
        )
        .business_connection_id(original.business_connection_id.clone())
        .message_ids(original.message_ids.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_business_account_name() {
    let source = include_str!("methods/SetBusinessAccountName.json");
    let original = round_trip::<paperplane_client::SetBusinessAccountName>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_business_account_name(
            original.business_connection_id.clone(),
            original.first_name.clone(),
        )
        .business_connection_id(original.business_connection_id.clone())
        .first_name(original.first_name.clone())
        .last_name(original.last_name.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_business_account_username() {
    let source = include_str!("methods/SetBusinessAccountUsername.json");
    let original = round_trip::<paperplane_client::SetBusinessAccountUsername>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_business_account_username(original.business_connection_id.clone())
        .business_connection_id(original.business_connection_id.clone())
        .username(original.username.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_business_account_bio() {
    let source = include_str!("methods/SetBusinessAccountBio.json");
    let original = round_trip::<paperplane_client::SetBusinessAccountBio>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_business_account_bio(original.business_connection_id.clone())
        .business_connection_id(original.business_connection_id.clone())
        .bio(original.bio.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_business_account_profile_photo() {
    let source = include_str!("methods/SetBusinessAccountProfilePhoto.json");
    let original = round_trip::<paperplane_client::SetBusinessAccountProfilePhoto>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_business_account_profile_photo(
            original.business_connection_id.clone(),
            original.photo.clone(),
        )
        .business_connection_id(original.business_connection_id.clone())
        .photo(original.photo.clone())
        .is_public(original.is_public.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_remove_business_account_profile_photo() {
    let source = include_str!("methods/RemoveBusinessAccountProfilePhoto.json");
    let original = round_trip::<paperplane_client::RemoveBusinessAccountProfilePhoto>(source);
    let (bot, journal) = bot();
    let request = bot
        .remove_business_account_profile_photo(original.business_connection_id.clone())
        .business_connection_id(original.business_connection_id.clone())
        .is_public(original.is_public.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_business_account_gift_settings() {
    let source = include_str!("methods/SetBusinessAccountGiftSettings.json");
    let original = round_trip::<paperplane_client::SetBusinessAccountGiftSettings>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_business_account_gift_settings(
            original.business_connection_id.clone(),
            original.show_gift_button,
            original.accepted_gift_types.clone(),
        )
        .business_connection_id(original.business_connection_id.clone())
        .show_gift_button(original.show_gift_button)
        .accepted_gift_types(original.accepted_gift_types.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_business_account_star_balance() {
    let source = include_str!("methods/GetBusinessAccountStarBalance.json");
    let original = round_trip::<paperplane_client::GetBusinessAccountStarBalance>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_business_account_star_balance(original.business_connection_id.clone())
        .business_connection_id(original.business_connection_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_transfer_business_account_stars() {
    let source = include_str!("methods/TransferBusinessAccountStars.json");
    let original = round_trip::<paperplane_client::TransferBusinessAccountStars>(source);
    let (bot, journal) = bot();
    let request = bot
        .transfer_business_account_stars(
            original.business_connection_id.clone(),
            original.star_count,
        )
        .business_connection_id(original.business_connection_id.clone())
        .star_count(original.star_count);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_business_account_gifts() {
    let source = include_str!("methods/GetBusinessAccountGifts.json");
    let original = round_trip::<paperplane_client::GetBusinessAccountGifts>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_business_account_gifts(original.business_connection_id.clone())
        .business_connection_id(original.business_connection_id.clone())
        .exclude_unsaved(original.exclude_unsaved.unwrap())
        .exclude_saved(original.exclude_saved.unwrap())
        .exclude_unlimited(original.exclude_unlimited.unwrap())
        .exclude_limited_upgradable(original.exclude_limited_upgradable.unwrap())
        .exclude_limited_non_upgradable(original.exclude_limited_non_upgradable.unwrap())
        .exclude_unique(original.exclude_unique.unwrap())
        .exclude_from_blockchain(original.exclude_from_blockchain.unwrap())
        .sort_by_price(original.sort_by_price.unwrap())
        .offset(original.offset.clone().unwrap())
        .limit(original.limit.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_user_gifts() {
    let source = include_str!("methods/GetUserGifts.json");
    let original = round_trip::<paperplane_client::GetUserGifts>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_user_gifts(original.user_id)
        .user_id(original.user_id)
        .exclude_unlimited(original.exclude_unlimited.unwrap())
        .exclude_limited_upgradable(original.exclude_limited_upgradable.unwrap())
        .exclude_limited_non_upgradable(original.exclude_limited_non_upgradable.unwrap())
        .exclude_from_blockchain(original.exclude_from_blockchain.unwrap())
        .exclude_unique(original.exclude_unique.unwrap())
        .sort_by_price(original.sort_by_price.unwrap())
        .offset(original.offset.clone().unwrap())
        .limit(original.limit.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_chat_gifts() {
    let source = include_str!("methods/GetChatGifts.json");
    let original = round_trip::<paperplane_client::GetChatGifts>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_chat_gifts(original.chat_id.clone())
        .chat_id(original.chat_id.clone())
        .exclude_unsaved(original.exclude_unsaved.unwrap())
        .exclude_saved(original.exclude_saved.unwrap())
        .exclude_unlimited(original.exclude_unlimited.unwrap())
        .exclude_limited_upgradable(original.exclude_limited_upgradable.unwrap())
        .exclude_limited_non_upgradable(original.exclude_limited_non_upgradable.unwrap())
        .exclude_from_blockchain(original.exclude_from_blockchain.unwrap())
        .exclude_unique(original.exclude_unique.unwrap())
        .sort_by_price(original.sort_by_price.unwrap())
        .offset(original.offset.clone().unwrap())
        .limit(original.limit.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_unique_gift() {
    let source = include_str!("methods/GetUniqueGift.json");
    let original = round_trip::<paperplane_client::GetUniqueGift>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_unique_gift(original.name.clone())
        .name(original.name.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_convert_gift_to_stars() {
    let source = include_str!("methods/ConvertGiftToStars.json");
    let original = round_trip::<paperplane_client::ConvertGiftToStars>(source);
    let (bot, journal) = bot();
    let request = bot
        .convert_gift_to_stars(
            original.business_connection_id.clone(),
            original.owned_gift_id.clone(),
        )
        .business_connection_id(original.business_connection_id.clone())
        .owned_gift_id(original.owned_gift_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_upgrade_gift() {
    let source = include_str!("methods/UpgradeGift.json");
    let original = round_trip::<paperplane_client::UpgradeGift>(source);
    let (bot, journal) = bot();
    let request = bot
        .upgrade_gift(
            original.business_connection_id.clone(),
            original.owned_gift_id.clone(),
        )
        .business_connection_id(original.business_connection_id.clone())
        .owned_gift_id(original.owned_gift_id.clone())
        .keep_original_details(original.keep_original_details.unwrap())
        .star_count(original.star_count.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_transfer_gift() {
    let source = include_str!("methods/TransferGift.json");
    let original = round_trip::<paperplane_client::TransferGift>(source);
    let (bot, journal) = bot();
    let request = bot
        .transfer_gift(
            original.business_connection_id.clone(),
            original.owned_gift_id.clone(),
            original.new_owner_chat_id,
        )
        .business_connection_id(original.business_connection_id.clone())
        .owned_gift_id(original.owned_gift_id.clone())
        .new_owner_chat_id(original.new_owner_chat_id)
        .star_count(original.star_count.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_delete_business_account_gift() {
    let source = include_str!("methods/DeleteBusinessAccountGift.json");
    let original = round_trip::<paperplane_client::DeleteBusinessAccountGift>(source);
    let (bot, journal) = bot();
    let request = bot
        .delete_business_account_gift(
            original.business_connection_id.clone(),
            original.owned_gift_id.clone(),
        )
        .business_connection_id(original.business_connection_id.clone())
        .owned_gift_id(original.owned_gift_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_post_story() {
    let source = include_str!("methods/PostStory.json");
    let original = round_trip::<paperplane_client::PostStory>(source);
    let (bot, journal) = bot();
    let request = bot
        .post_story(
            original.business_connection_id.clone(),
            original.content.clone(),
            original.active_period,
        )
        .business_connection_id(original.business_connection_id.clone())
        .content(original.content.clone())
        .active_period(original.active_period)
        .caption(original.caption.clone().unwrap())
        .parse_mode(original.parse_mode.clone().unwrap())
        .caption_entities(original.caption_entities.clone().unwrap())
        .areas(original.areas.clone().unwrap())
        .post_to_chat_page(original.post_to_chat_page.unwrap())
        .protect_content(original.protect_content.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_repost_story() {
    let source = include_str!("methods/RepostStory.json");
    let original = round_trip::<paperplane_client::RepostStory>(source);
    let (bot, journal) = bot();
    let request = bot
        .repost_story(
            original.business_connection_id.clone(),
            original.from_chat_id,
            original.from_story_id,
            original.active_period,
        )
        .business_connection_id(original.business_connection_id.clone())
        .from_chat_id(original.from_chat_id)
        .from_story_id(original.from_story_id)
        .active_period(original.active_period)
        .post_to_chat_page(original.post_to_chat_page.unwrap())
        .protect_content(original.protect_content.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_edit_story() {
    let source = include_str!("methods/EditStory.json");
    let original = round_trip::<paperplane_client::EditStory>(source);
    let (bot, journal) = bot();
    let request = bot
        .edit_story(
            original.business_connection_id.clone(),
            original.story_id,
            original.content.clone(),
        )
        .business_connection_id(original.business_connection_id.clone())
        .story_id(original.story_id)
        .content(original.content.clone())
        .caption(original.caption.clone().unwrap())
        .parse_mode(original.parse_mode.clone().unwrap())
        .caption_entities(original.caption_entities.clone().unwrap())
        .areas(original.areas.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_delete_story() {
    let source = include_str!("methods/DeleteStory.json");
    let original = round_trip::<paperplane_client::DeleteStory>(source);
    let (bot, journal) = bot();
    let request = bot
        .delete_story(original.business_connection_id.clone(), original.story_id)
        .business_connection_id(original.business_connection_id.clone())
        .story_id(original.story_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_answer_web_app_query() {
    let source = include_str!("methods/AnswerWebAppQuery.json");
    let original = round_trip::<paperplane_client::AnswerWebAppQuery>(source);
    let (bot, journal) = bot();
    let request = bot
        .answer_web_app_query(original.web_app_query_id.clone(), original.result.clone())
        .web_app_query_id(original.web_app_query_id.clone())
        .result(original.result.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_save_prepared_inline_message() {
    let source = include_str!("methods/SavePreparedInlineMessage.json");
    let original = round_trip::<paperplane_client::SavePreparedInlineMessage>(source);
    let (bot, journal) = bot();
    let request = bot
        .save_prepared_inline_message(original.user_id, original.result.clone())
        .user_id(original.user_id)
        .result(original.result.clone())
        .allow_user_chats(original.allow_user_chats.unwrap())
        .allow_bot_chats(original.allow_bot_chats.unwrap())
        .allow_group_chats(original.allow_group_chats.unwrap())
        .allow_channel_chats(original.allow_channel_chats.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_save_prepared_keyboard_button() {
    let source = include_str!("methods/SavePreparedKeyboardButton.json");
    let original = round_trip::<paperplane_client::SavePreparedKeyboardButton>(source);
    let (bot, journal) = bot();
    let request = bot
        .save_prepared_keyboard_button(original.user_id, original.button.clone())
        .user_id(original.user_id)
        .button(original.button.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_edit_message_text() {
    let source = include_str!("methods/EditMessageText.json");
    let original = round_trip::<paperplane_client::EditMessageText>(source);
    let (bot, journal) = bot();
    let request = bot
        .edit_message_text()
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_id(original.message_id.unwrap())
        .inline_message_id(original.inline_message_id.clone().unwrap())
        .text(original.text.clone().unwrap())
        .parse_mode(original.parse_mode.clone().unwrap())
        .entities(original.entities.clone().unwrap())
        .link_preview_options(original.link_preview_options.clone().unwrap())
        .rich_message(original.rich_message.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_edit_message_caption() {
    let source = include_str!("methods/EditMessageCaption.json");
    let original = round_trip::<paperplane_client::EditMessageCaption>(source);
    let (bot, journal) = bot();
    let request = bot
        .edit_message_caption()
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_id(original.message_id.unwrap())
        .inline_message_id(original.inline_message_id.clone().unwrap())
        .caption(original.caption.clone().unwrap())
        .parse_mode(original.parse_mode.clone().unwrap())
        .caption_entities(original.caption_entities.clone().unwrap())
        .show_caption_above_media(original.show_caption_above_media.unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_edit_message_media() {
    let source = include_str!("methods/EditMessageMedia.json");
    let original = round_trip::<paperplane_client::EditMessageMedia>(source);
    let (bot, journal) = bot();
    let request = bot
        .edit_message_media(original.media.clone())
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_id(original.message_id.unwrap())
        .inline_message_id(original.inline_message_id.clone().unwrap())
        .media(original.media.clone())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_edit_message_live_location() {
    let source = include_str!("methods/EditMessageLiveLocation.json");
    let original = round_trip::<paperplane_client::EditMessageLiveLocation>(source);
    let (bot, journal) = bot();
    let request = bot
        .edit_message_live_location(original.latitude, original.longitude)
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_id(original.message_id.unwrap())
        .inline_message_id(original.inline_message_id.clone().unwrap())
        .latitude(original.latitude)
        .longitude(original.longitude)
        .live_period(original.live_period.unwrap())
        .horizontal_accuracy(original.horizontal_accuracy.unwrap())
        .heading(original.heading.unwrap())
        .proximity_alert_radius(original.proximity_alert_radius.unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_stop_message_live_location() {
    let source = include_str!("methods/StopMessageLiveLocation.json");
    let original = round_trip::<paperplane_client::StopMessageLiveLocation>(source);
    let (bot, journal) = bot();
    let request = bot
        .stop_message_live_location()
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_id(original.message_id.unwrap())
        .inline_message_id(original.inline_message_id.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_edit_message_checklist() {
    let source = include_str!("methods/EditMessageChecklist.json");
    let original = round_trip::<paperplane_client::EditMessageChecklist>(source);
    let (bot, journal) = bot();
    let request = bot
        .edit_message_checklist(
            original.business_connection_id.clone(),
            original.chat_id.clone(),
            original.message_id,
            original.checklist.clone(),
        )
        .business_connection_id(original.business_connection_id.clone())
        .chat_id(original.chat_id.clone())
        .message_id(original.message_id)
        .checklist(original.checklist.clone())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_edit_message_widget_data() {
    let source = include_str!("methods/EditMessageWidgetData.json");
    let original = round_trip::<paperplane_client::EditMessageWidgetData>(source);
    let (bot, journal) = bot();
    let request = bot
        .edit_message_widget_data()
        .chat_id(original.chat_id.clone().unwrap())
        .message_id(original.message_id.unwrap())
        .inline_message_id(original.inline_message_id.clone().unwrap())
        .public_data(original.public_data.clone().unwrap())
        .chat_data(original.chat_data.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_edit_shared_widget_data() {
    let source = include_str!("methods/EditSharedWidgetData.json");
    let original = round_trip::<paperplane_client::EditSharedWidgetData>(source);
    let (bot, journal) = bot();
    let request = bot
        .edit_shared_widget_data(original.widget_id.clone(), original.public_data.clone())
        .widget_id(original.widget_id.clone())
        .public_data(original.public_data.clone())
        .cache_time(original.cache_time.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_edit_message_reply_markup() {
    let source = include_str!("methods/EditMessageReplyMarkup.json");
    let original = round_trip::<paperplane_client::EditMessageReplyMarkup>(source);
    let (bot, journal) = bot();
    let request = bot
        .edit_message_reply_markup()
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_id(original.message_id.unwrap())
        .inline_message_id(original.inline_message_id.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_stop_poll() {
    let source = include_str!("methods/StopPoll.json");
    let original = round_trip::<paperplane_client::StopPoll>(source);
    let (bot, journal) = bot();
    let request = bot
        .stop_poll(original.chat_id.clone(), original.message_id)
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone())
        .message_id(original.message_id)
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_edit_ephemeral_message_text() {
    let source = include_str!("methods/EditEphemeralMessageText.json");
    let original = round_trip::<paperplane_client::EditEphemeralMessageText>(source);
    let (bot, journal) = bot();
    let request = bot
        .edit_ephemeral_message_text(
            original.chat_id.clone(),
            original.receiver_user_id,
            original.ephemeral_message_id,
        )
        .chat_id(original.chat_id.clone())
        .receiver_user_id(original.receiver_user_id)
        .ephemeral_message_id(original.ephemeral_message_id)
        .text(original.text.clone().unwrap())
        .parse_mode(original.parse_mode.clone().unwrap())
        .entities(original.entities.clone().unwrap())
        .rich_message(original.rich_message.clone().unwrap())
        .link_preview_options(original.link_preview_options.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_edit_ephemeral_message_media() {
    let source = include_str!("methods/EditEphemeralMessageMedia.json");
    let original = round_trip::<paperplane_client::EditEphemeralMessageMedia>(source);
    let (bot, journal) = bot();
    let request = bot
        .edit_ephemeral_message_media(
            original.chat_id.clone(),
            original.receiver_user_id,
            original.ephemeral_message_id,
            original.media.clone(),
        )
        .chat_id(original.chat_id.clone())
        .receiver_user_id(original.receiver_user_id)
        .ephemeral_message_id(original.ephemeral_message_id)
        .media(original.media.clone())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_edit_ephemeral_message_caption() {
    let source = include_str!("methods/EditEphemeralMessageCaption.json");
    let original = round_trip::<paperplane_client::EditEphemeralMessageCaption>(source);
    let (bot, journal) = bot();
    let request = bot
        .edit_ephemeral_message_caption(
            original.chat_id.clone(),
            original.receiver_user_id,
            original.ephemeral_message_id,
        )
        .chat_id(original.chat_id.clone())
        .receiver_user_id(original.receiver_user_id)
        .ephemeral_message_id(original.ephemeral_message_id)
        .caption(original.caption.clone().unwrap())
        .parse_mode(original.parse_mode.clone().unwrap())
        .caption_entities(original.caption_entities.clone().unwrap())
        .show_caption_above_media(original.show_caption_above_media.unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_edit_ephemeral_message_reply_markup() {
    let source = include_str!("methods/EditEphemeralMessageReplyMarkup.json");
    let original = round_trip::<paperplane_client::EditEphemeralMessageReplyMarkup>(source);
    let (bot, journal) = bot();
    let request = bot
        .edit_ephemeral_message_reply_markup(
            original.chat_id.clone(),
            original.receiver_user_id,
            original.ephemeral_message_id,
        )
        .chat_id(original.chat_id.clone())
        .receiver_user_id(original.receiver_user_id)
        .ephemeral_message_id(original.ephemeral_message_id)
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_approve_suggested_post() {
    let source = include_str!("methods/ApproveSuggestedPost.json");
    let original = round_trip::<paperplane_client::ApproveSuggestedPost>(source);
    let (bot, journal) = bot();
    let request = bot
        .approve_suggested_post(original.chat_id, original.message_id)
        .chat_id(original.chat_id)
        .message_id(original.message_id)
        .send_date(original.send_date.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_decline_suggested_post() {
    let source = include_str!("methods/DeclineSuggestedPost.json");
    let original = round_trip::<paperplane_client::DeclineSuggestedPost>(source);
    let (bot, journal) = bot();
    let request = bot
        .decline_suggested_post(original.chat_id, original.message_id)
        .chat_id(original.chat_id)
        .message_id(original.message_id)
        .comment(original.comment.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_delete_message() {
    let source = include_str!("methods/DeleteMessage.json");
    let original = round_trip::<paperplane_client::DeleteMessage>(source);
    let (bot, journal) = bot();
    let request = bot
        .delete_message(original.chat_id.clone(), original.message_id)
        .chat_id(original.chat_id.clone())
        .message_id(original.message_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_delete_messages() {
    let source = include_str!("methods/DeleteMessages.json");
    let original = round_trip::<paperplane_client::DeleteMessages>(source);
    let (bot, journal) = bot();
    let request = bot
        .delete_messages(original.chat_id.clone(), original.message_ids.clone())
        .chat_id(original.chat_id.clone())
        .message_ids(original.message_ids.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_delete_ephemeral_message() {
    let source = include_str!("methods/DeleteEphemeralMessage.json");
    let original = round_trip::<paperplane_client::DeleteEphemeralMessage>(source);
    let (bot, journal) = bot();
    let request = bot
        .delete_ephemeral_message(
            original.chat_id.clone(),
            original.receiver_user_id,
            original.ephemeral_message_id,
        )
        .chat_id(original.chat_id.clone())
        .receiver_user_id(original.receiver_user_id)
        .ephemeral_message_id(original.ephemeral_message_id);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_delete_message_reaction() {
    let source = include_str!("methods/DeleteMessageReaction.json");
    let original = round_trip::<paperplane_client::DeleteMessageReaction>(source);
    let (bot, journal) = bot();
    let request = bot
        .delete_message_reaction(original.chat_id.clone(), original.message_id)
        .chat_id(original.chat_id.clone())
        .message_id(original.message_id)
        .user_id(original.user_id.unwrap())
        .actor_chat_id(original.actor_chat_id.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_delete_all_message_reactions() {
    let source = include_str!("methods/DeleteAllMessageReactions.json");
    let original = round_trip::<paperplane_client::DeleteAllMessageReactions>(source);
    let (bot, journal) = bot();
    let request = bot
        .delete_all_message_reactions(original.chat_id.clone())
        .chat_id(original.chat_id.clone())
        .user_id(original.user_id.unwrap())
        .actor_chat_id(original.actor_chat_id.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_sticker() {
    let source = include_str!("methods/SendSticker.json");
    let original = round_trip::<paperplane_client::SendSticker>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_sticker(original.chat_id.clone().unwrap(), original.sticker.clone())
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .ephemeral_message_parameters(original.ephemeral_message_parameters.clone().unwrap())
        .sticker(original.sticker.clone())
        .emoji(original.emoji.clone().unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_sticker_set() {
    let source = include_str!("methods/GetStickerSet.json");
    let original = round_trip::<paperplane_client::GetStickerSet>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_sticker_set(original.name.clone())
        .name(original.name.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_custom_emoji_stickers() {
    let source = include_str!("methods/GetCustomEmojiStickers.json");
    let original = round_trip::<paperplane_client::GetCustomEmojiStickers>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_custom_emoji_stickers(original.custom_emoji_ids.clone())
        .custom_emoji_ids(original.custom_emoji_ids.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_upload_sticker_file() {
    let source = include_str!("methods/UploadStickerFile.json");
    let original = round_trip::<paperplane_client::UploadStickerFile>(source);
    let (bot, journal) = bot();
    let request = bot
        .upload_sticker_file(
            original.user_id,
            original.sticker.clone(),
            original.sticker_format.clone(),
        )
        .user_id(original.user_id)
        .sticker(original.sticker.clone())
        .sticker_format(original.sticker_format.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_create_new_sticker_set() {
    let source = include_str!("methods/CreateNewStickerSet.json");
    let original = round_trip::<paperplane_client::CreateNewStickerSet>(source);
    let (bot, journal) = bot();
    let request = bot
        .create_new_sticker_set(
            original.user_id,
            original.name.clone(),
            original.title.clone(),
            original.stickers.clone(),
        )
        .user_id(original.user_id)
        .name(original.name.clone())
        .title(original.title.clone())
        .stickers(original.stickers.clone())
        .sticker_type(original.sticker_type.clone().unwrap())
        .needs_repainting(original.needs_repainting.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_add_sticker_to_set() {
    let source = include_str!("methods/AddStickerToSet.json");
    let original = round_trip::<paperplane_client::AddStickerToSet>(source);
    let (bot, journal) = bot();
    let request = bot
        .add_sticker_to_set(
            original.user_id,
            original.name.clone(),
            original.sticker.clone(),
        )
        .user_id(original.user_id)
        .name(original.name.clone())
        .sticker(original.sticker.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_sticker_position_in_set() {
    let source = include_str!("methods/SetStickerPositionInSet.json");
    let original = round_trip::<paperplane_client::SetStickerPositionInSet>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_sticker_position_in_set(original.sticker.clone(), original.position)
        .sticker(original.sticker.clone())
        .position(original.position);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_delete_sticker_from_set() {
    let source = include_str!("methods/DeleteStickerFromSet.json");
    let original = round_trip::<paperplane_client::DeleteStickerFromSet>(source);
    let (bot, journal) = bot();
    let request = bot
        .delete_sticker_from_set(original.sticker.clone())
        .sticker(original.sticker.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_replace_sticker_in_set() {
    let source = include_str!("methods/ReplaceStickerInSet.json");
    let original = round_trip::<paperplane_client::ReplaceStickerInSet>(source);
    let (bot, journal) = bot();
    let request = bot
        .replace_sticker_in_set(
            original.user_id,
            original.name.clone(),
            original.old_sticker.clone(),
            original.sticker.clone(),
        )
        .user_id(original.user_id)
        .name(original.name.clone())
        .old_sticker(original.old_sticker.clone())
        .sticker(original.sticker.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_sticker_emoji_list() {
    let source = include_str!("methods/SetStickerEmojiList.json");
    let original = round_trip::<paperplane_client::SetStickerEmojiList>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_sticker_emoji_list(original.sticker.clone(), original.emoji_list.clone())
        .sticker(original.sticker.clone())
        .emoji_list(original.emoji_list.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_sticker_keywords() {
    let source = include_str!("methods/SetStickerKeywords.json");
    let original = round_trip::<paperplane_client::SetStickerKeywords>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_sticker_keywords(original.sticker.clone())
        .sticker(original.sticker.clone())
        .keywords(original.keywords.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_sticker_mask_position() {
    let source = include_str!("methods/SetStickerMaskPosition.json");
    let original = round_trip::<paperplane_client::SetStickerMaskPosition>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_sticker_mask_position(original.sticker.clone())
        .sticker(original.sticker.clone())
        .mask_position(original.mask_position.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_sticker_set_title() {
    let source = include_str!("methods/SetStickerSetTitle.json");
    let original = round_trip::<paperplane_client::SetStickerSetTitle>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_sticker_set_title(original.name.clone(), original.title.clone())
        .name(original.name.clone())
        .title(original.title.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_sticker_set_thumbnail() {
    let source = include_str!("methods/SetStickerSetThumbnail.json");
    let original = round_trip::<paperplane_client::SetStickerSetThumbnail>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_sticker_set_thumbnail(
            original.name.clone(),
            original.user_id,
            original.format.clone(),
        )
        .name(original.name.clone())
        .user_id(original.user_id)
        .thumbnail(original.thumbnail.clone().unwrap())
        .format(original.format.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_custom_emoji_sticker_set_thumbnail() {
    let source = include_str!("methods/SetCustomEmojiStickerSetThumbnail.json");
    let original = round_trip::<paperplane_client::SetCustomEmojiStickerSetThumbnail>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_custom_emoji_sticker_set_thumbnail(original.name.clone())
        .name(original.name.clone())
        .custom_emoji_id(original.custom_emoji_id.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_delete_sticker_set() {
    let source = include_str!("methods/DeleteStickerSet.json");
    let original = round_trip::<paperplane_client::DeleteStickerSet>(source);
    let (bot, journal) = bot();
    let request = bot
        .delete_sticker_set(original.name.clone())
        .name(original.name.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_rich_message() {
    let source = include_str!("methods/SendRichMessage.json");
    let original = round_trip::<paperplane_client::SendRichMessage>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_rich_message(
            original.chat_id.clone().unwrap(),
            original.rich_message.clone(),
        )
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone().unwrap())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .ephemeral_message_parameters(original.ephemeral_message_parameters.clone().unwrap())
        .rich_message(original.rich_message.clone())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_rich_message_draft() {
    let source = include_str!("methods/SendRichMessageDraft.json");
    let original = round_trip::<paperplane_client::SendRichMessageDraft>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_rich_message_draft(
            original.chat_id,
            original.draft_id,
            original.rich_message.clone(),
        )
        .chat_id(original.chat_id)
        .message_thread_id(original.message_thread_id.unwrap())
        .draft_id(original.draft_id)
        .rich_message(original.rich_message.clone())
        .can_stop(original.can_stop.unwrap())
        .keep_on_stop(original.keep_on_stop.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_answer_inline_query() {
    let source = include_str!("methods/AnswerInlineQuery.json");
    let original = round_trip::<paperplane_client::AnswerInlineQuery>(source);
    let (bot, journal) = bot();
    let request = bot
        .answer_inline_query(original.inline_query_id.clone(), original.results.clone())
        .inline_query_id(original.inline_query_id.clone())
        .results(original.results.clone())
        .cache_time(original.cache_time.unwrap())
        .is_personal(original.is_personal.unwrap())
        .next_offset(original.next_offset.clone().unwrap())
        .button(original.button.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_invoice() {
    let source = include_str!("methods/SendInvoice.json");
    let original = round_trip::<paperplane_client::SendInvoice>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_invoice(
            original.chat_id.clone(),
            original.title.clone(),
            original.description.clone(),
            original.payload.clone(),
            original.currency.clone(),
            original.prices.clone(),
        )
        .chat_id(original.chat_id.clone())
        .message_thread_id(original.message_thread_id.unwrap())
        .direct_messages_topic_id(original.direct_messages_topic_id.unwrap())
        .title(original.title.clone())
        .description(original.description.clone())
        .set_payload(original.payload.clone())
        .provider_token(original.provider_token.clone().unwrap())
        .currency(original.currency.clone())
        .prices(original.prices.clone())
        .max_tip_amount(original.max_tip_amount.unwrap())
        .suggested_tip_amounts(original.suggested_tip_amounts.clone().unwrap())
        .start_parameter(original.start_parameter.clone().unwrap())
        .provider_data(original.provider_data.clone().unwrap())
        .photo_url(original.photo_url.clone().unwrap())
        .photo_size(original.photo_size.unwrap())
        .photo_width(original.photo_width.unwrap())
        .photo_height(original.photo_height.unwrap())
        .need_name(original.need_name.unwrap())
        .need_phone_number(original.need_phone_number.unwrap())
        .need_email(original.need_email.unwrap())
        .need_shipping_address(original.need_shipping_address.unwrap())
        .send_phone_number_to_provider(original.send_phone_number_to_provider.unwrap())
        .send_email_to_provider(original.send_email_to_provider.unwrap())
        .is_flexible(original.is_flexible.unwrap())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .suggested_post_parameters(original.suggested_post_parameters.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_create_invoice_link() {
    let source = include_str!("methods/CreateInvoiceLink.json");
    let original = round_trip::<paperplane_client::CreateInvoiceLink>(source);
    let (bot, journal) = bot();
    let request = bot
        .create_invoice_link(
            original.title.clone(),
            original.description.clone(),
            original.payload.clone(),
            original.currency.clone(),
            original.prices.clone(),
        )
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .title(original.title.clone())
        .description(original.description.clone())
        .set_payload(original.payload.clone())
        .provider_token(original.provider_token.clone().unwrap())
        .currency(original.currency.clone())
        .prices(original.prices.clone())
        .subscription_period(original.subscription_period.unwrap())
        .max_tip_amount(original.max_tip_amount.unwrap())
        .suggested_tip_amounts(original.suggested_tip_amounts.clone().unwrap())
        .provider_data(original.provider_data.clone().unwrap())
        .photo_url(original.photo_url.clone().unwrap())
        .photo_size(original.photo_size.unwrap())
        .photo_width(original.photo_width.unwrap())
        .photo_height(original.photo_height.unwrap())
        .need_name(original.need_name.unwrap())
        .need_phone_number(original.need_phone_number.unwrap())
        .need_email(original.need_email.unwrap())
        .need_shipping_address(original.need_shipping_address.unwrap())
        .send_phone_number_to_provider(original.send_phone_number_to_provider.unwrap())
        .send_email_to_provider(original.send_email_to_provider.unwrap())
        .is_flexible(original.is_flexible.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_answer_shipping_query() {
    let source = include_str!("methods/AnswerShippingQuery.json");
    let original = round_trip::<paperplane_client::AnswerShippingQuery>(source);
    let (bot, journal) = bot();
    let request = bot
        .answer_shipping_query(original.shipping_query_id.clone(), original.ok)
        .shipping_query_id(original.shipping_query_id.clone())
        .ok(original.ok)
        .shipping_options(original.shipping_options.clone().unwrap())
        .error_message(original.error_message.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_answer_pre_checkout_query() {
    let source = include_str!("methods/AnswerPreCheckoutQuery.json");
    let original = round_trip::<paperplane_client::AnswerPreCheckoutQuery>(source);
    let (bot, journal) = bot();
    let request = bot
        .answer_pre_checkout_query(original.pre_checkout_query_id.clone(), original.ok)
        .pre_checkout_query_id(original.pre_checkout_query_id.clone())
        .ok(original.ok)
        .error_message(original.error_message.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_my_star_balance() {
    let source = include_str!("methods/GetMyStarBalance.json");
    let original = round_trip::<paperplane_client::GetMyStarBalance>(source);
    let (bot, journal) = bot();
    let request = bot.get_my_star_balance();
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_star_transactions() {
    let source = include_str!("methods/GetStarTransactions.json");
    let original = round_trip::<paperplane_client::GetStarTransactions>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_star_transactions()
        .offset(original.offset.unwrap())
        .limit(original.limit.unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_refund_star_payment() {
    let source = include_str!("methods/RefundStarPayment.json");
    let original = round_trip::<paperplane_client::RefundStarPayment>(source);
    let (bot, journal) = bot();
    let request = bot
        .refund_star_payment(
            original.user_id,
            original.telegram_payment_charge_id.clone(),
        )
        .user_id(original.user_id)
        .telegram_payment_charge_id(original.telegram_payment_charge_id.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_edit_user_star_subscription() {
    let source = include_str!("methods/EditUserStarSubscription.json");
    let original = round_trip::<paperplane_client::EditUserStarSubscription>(source);
    let (bot, journal) = bot();
    let request = bot
        .edit_user_star_subscription(
            original.user_id,
            original.telegram_payment_charge_id.clone(),
            original.is_canceled,
        )
        .user_id(original.user_id)
        .telegram_payment_charge_id(original.telegram_payment_charge_id.clone())
        .is_canceled(original.is_canceled);
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_passport_data_errors() {
    let source = include_str!("methods/SetPassportDataErrors.json");
    let original = round_trip::<paperplane_client::SetPassportDataErrors>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_passport_data_errors(original.user_id, original.errors.clone())
        .user_id(original.user_id)
        .errors(original.errors.clone());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_send_game() {
    let source = include_str!("methods/SendGame.json");
    let original = round_trip::<paperplane_client::SendGame>(source);
    let (bot, journal) = bot();
    let request = bot
        .send_game(original.chat_id.clone(), original.game_short_name.clone())
        .business_connection_id(original.business_connection_id.clone().unwrap())
        .chat_id(original.chat_id.clone())
        .message_thread_id(original.message_thread_id.unwrap())
        .game_short_name(original.game_short_name.clone())
        .disable_notification(original.disable_notification.unwrap())
        .protect_content(original.protect_content.unwrap())
        .allow_paid_broadcast(original.allow_paid_broadcast.unwrap())
        .message_effect_id(original.message_effect_id.clone().unwrap())
        .reply_parameters(original.reply_parameters.clone().unwrap())
        .reply_markup(original.reply_markup.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_set_game_score() {
    let source = include_str!("methods/SetGameScore.json");
    let original = round_trip::<paperplane_client::SetGameScore>(source);
    let (bot, journal) = bot();
    let request = bot
        .set_game_score(original.user_id, original.score)
        .user_id(original.user_id)
        .score(original.score)
        .force(original.force.unwrap())
        .disable_edit_message(original.disable_edit_message.unwrap())
        .chat_id(original.chat_id.unwrap())
        .message_id(original.message_id.unwrap())
        .inline_message_id(original.inline_message_id.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
#[test]
fn request_get_game_high_scores() {
    let source = include_str!("methods/GetGameHighScores.json");
    let original = round_trip::<paperplane_client::GetGameHighScores>(source);
    let (bot, journal) = bot();
    let request = bot
        .get_game_high_scores(original.user_id)
        .user_id(original.user_id)
        .chat_id(original.chat_id.unwrap())
        .message_id(original.message_id.unwrap())
        .inline_message_id(original.inline_message_id.clone().unwrap());
    assert_eq!(request.payload(), &original);
    preserves_keys(request.payload(), source);
    assert_eq!(
        serde_json::to_value(request.into_payload()).unwrap(),
        serde_json::from_str::<serde_json::Value>(source).unwrap()
    );
    assert!(journal.lock().unwrap().is_empty());
}
