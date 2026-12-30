use paperplane::prelude::*;

mod admin_only;
mod blocked_user;
mod callback_alert;
mod cancel_in_any_state;
mod chat_types;
mod command_arguments;
mod deep_links;
mod delete_messages;
mod dice;
mod download_document;
mod edit_message;
mod form_validation;
mod forward_and_copy;
mod html_input;
mod ignore_old_updates;
mod inline_pagination;
mod inline_query;
mod join_request;
mod long_text;
mod media_group;
mod message_link;
mod my_chat_member;
mod pin_message;
mod poll_vote;
mod reactions;
mod receive_album;
mod regex_captures;
mod reply_keyboard;
mod reply_with_mention;
mod request_contact;
mod request_location;
mod rich_text;
mod send_files;
mod shared_data;
mod skip_route;
mod typed_callback;
mod typing_action;
mod webhook_reply;
mod welcome_member;

#[cfg(test)]
mod tests;

fn conversations() -> Router {
    Router::new()
        .include(reply_keyboard::router())
        .include(inline_pagination::router())
        .include(typed_callback::router())
        .include(callback_alert::router())
        .include(command_arguments::router())
        .include(deep_links::router())
        .include(regex_captures::router())
        .include(chat_types::router())
        .include(admin_only::router())
        .include(skip_route::router())
}

fn media_and_text() -> Router {
    Router::new()
        .include(rich_text::router())
        .include(long_text::router())
        .include(html_input::router())
        .include(message_link::router())
        .include(send_files::router())
        .include(media_group::router())
        .include(receive_album::router())
        .include(download_document::router())
        .include(dice::router())
        .include(inline_query::router())
}

fn chat_management() -> Router {
    Router::new()
        .include(edit_message::router())
        .include(delete_messages::router())
        .include(pin_message::router())
        .include(forward_and_copy::router())
        .include(reply_with_mention::router())
        .include(welcome_member::router())
        .include(my_chat_member::router())
        .include(join_request::router())
        .include(reactions::router())
        .include(poll_vote::router())
}

fn assistance() -> Router {
    Router::new()
        .include(request_location::router())
        .include(request_contact::router())
        .include(form_validation::router())
        .include(cancel_in_any_state::router())
        .include(shared_data::router())
        .include(typing_action::router())
        .include(blocked_user::router())
        .include(webhook_reply::router())
}

pub(crate) fn router() -> Router {
    Router::new()
        .include(ignore_old_updates::router())
        .include(conversations())
        .include(media_and_text())
        .include(chat_management())
        .include(assistance())
}

pub(crate) fn dispatcher() -> Dispatcher {
    Dispatcher::new(router())
        .data(shared_data::Visits::default())
        .data(blocked_user::Audience::default())
        .extension(FsmExtension::new(MemoryStorage::new()))
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    tracing_subscriber::fmt().try_init()?;
    dispatcher().run_polling(Bot::from_env()?).await?;
    Ok(())
}
