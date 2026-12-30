use paperplane::prelude::*;

const ADMINS: [UserId; 1] = [UserId(42)];

fn router() -> Router {
    Router::new()
        .chat_join_request(any(), screen)
        .message(command("ban") & from_users(ADMINS), ban)
}

async fn screen(request: Ctx<ChatJoinRequest>) -> HandlerResult {
    if request.from.username.is_some() {
        request.approve().await?;
    } else {
        request.decline().await?;
    }
    Ok(())
}

async fn ban(msg: Ctx<Message>, bot: Bot) -> HandlerResult {
    let offence = msg.reply_to_message.as_deref();
    let Some((offence, offender)) =
        offence.and_then(|offence| Some((offence, offence.from.as_ref()?)))
    else {
        msg.reply("Ответьте командой /ban на сообщение нарушителя")
            .await?;
        return Ok(());
    };
    bot.ban_chat_member(msg.chat.id, offender.id).await?;
    bot.delete_message(msg.chat.id, offence.message_id).await?;
    msg.answer(text!["Заблокирован: ", bold(&offender.first_name)])
        .await?;
    Ok(())
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    Dispatcher::new(router())
        .run_polling(Bot::from_env()?)
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use paperplane::client::{
        ApproveChatJoinRequest, BanChatMember, DeclineChatJoinRequest, DeleteMessage,
    };
    use paperplane_test::prelude::*;

    use super::*;

    #[tokio::test]
    async fn an_admin_bans_the_author_of_the_replied_message() {
        let bot = TestBot::new(router());
        let mut admin = bot.group(fake::user().id(ADMINS[0]).first_name("Админ"));
        let spammer = fake::user().id(UserId(666)).first_name("Спамер");
        let mut offender = admin.with_user(spammer.clone());

        offender.send("Купите крипту").await;
        let offence = fake::message()
            .message_id(1)
            .chat(admin.chat().clone())
            .from(spammer);
        admin
            .send_message(fake::message().text("/ban").reply_to_message(offence))
            .await;

        assert_eq!(admin.expect::<BanChatMember>().user_id, UserId(666));
        assert_eq!(admin.expect::<DeleteMessage>().message_id, 1);
        admin.expect_message().text("Заблокирован: Спамер");
        admin.expect_no_more_requests();

        assert_eq!(offender.send("/ban").await, RouteOutcome::Unhandled);
        admin.send("/ban").await;
        admin
            .expect_message()
            .text_contains("Ответьте командой /ban")
            .replies_to_last();
    }

    #[tokio::test]
    async fn join_requests_are_approved_only_for_users_with_a_username() {
        let bot = TestBot::new(router());
        let named = fake::chat_join_request().from(fake::user().username("anna"));
        let anonymous = fake::chat_join_request().from(fake::user().id(UserId(9)));

        bot.feed(named.update(1)).await.unwrap();
        bot.feed(anonymous.update(2)).await.unwrap();

        let journal = bot.journal();
        assert_eq!(
            journal.expect::<ApproveChatJoinRequest>().user_id,
            UserId(1)
        );
        assert_eq!(
            journal.expect::<DeclineChatJoinRequest>().user_id,
            UserId(9)
        );
    }
}
