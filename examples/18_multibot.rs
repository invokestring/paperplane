use paperplane::prelude::*;

struct Brand {
    name: &'static str,
}

fn router() -> Router {
    Router::new().message(command("start"), start)
}

async fn start(msg: Ctx<Message>, brand: Data<Brand>) -> HandlerResult {
    msg.answer(format!("Здравствуйте! Это {}.", brand.name))
        .await?;
    Ok(())
}

fn dispatcher(shop: &Bot, support: &Bot) -> Dispatcher {
    Dispatcher::new(router())
        .bot_data(
            shop.id(),
            Brand {
                name: "магазин"
            },
        )
        .bot_data(
            support.id(),
            Brand {
                name: "поддержка"
            },
        )
}

fn bot_from_env(variable: &str) -> paperplane::Result<Bot> {
    Ok(Bot::new(std::env::var(variable)?.parse()?))
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    let shop = bot_from_env("SHOP_BOT_TOKEN")?;
    let support = bot_from_env("SUPPORT_BOT_TOKEN")?;
    dispatcher(&shop, &support)
        .run_polling([shop, support])
        .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use paperplane::client::SendMessage;
    use paperplane_test::prelude::*;

    use super::*;

    fn fake_bot(token: &str, username: &str) -> (Bot, FakeTelegram) {
        let telegram = FakeTelegram::with_bot(token.parse().unwrap(), username);
        let bot = Bot::with_transport(telegram.token(), telegram.clone()).build();
        (bot, telegram)
    }

    #[tokio::test]
    async fn one_dispatcher_serves_two_bots_with_their_own_data() {
        let (shop, shop_telegram) = fake_bot("100:shop-secret", "shop_bot");
        let (support, support_telegram) = fake_bot("200:support-secret", "support_bot");
        let dispatcher = dispatcher(&shop, &support);
        let start = || fake::message().text("/start").update(1);

        dispatcher.feed(shop, start()).await.unwrap();
        dispatcher.feed(support, start()).await.unwrap();

        let to_shop = shop_telegram.journal().expect::<SendMessage>();
        assert_eq!(to_shop.text, "Здравствуйте! Это магазин.");
        let to_support = support_telegram.journal().expect::<SendMessage>();
        assert_eq!(to_support.text, "Здравствуйте! Это поддержка.");
    }
}
