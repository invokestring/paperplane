use paperplane::prelude::*;

#[derive(States, Clone, Copy, PartialEq, Eq)]
enum Order {
    Address,
    Comment,
}

pub(crate) fn router() -> Router {
    Router::new()
        .message(command("order"), start)
        .message(command("cancel") & state_in::<Order>(), cancel)
        .message(state(Order::Address) & text(), save_address)
        .message(state(Order::Comment) & text(), finish)
}

async fn start(msg: Ctx<Message>, fsm: Fsm<Order>) -> HandlerResult {
    fsm.set(Order::Address).await?;
    msg.answer("Куда доставить? /cancel — отменить").await?;
    Ok(())
}

async fn save_address(msg: Ctx<Message>, fsm: Fsm<Order>) -> HandlerResult {
    fsm.set(Order::Comment).await?;
    msg.answer("Комментарий для курьера? /cancel — отменить")
        .await?;
    Ok(())
}

async fn finish(msg: Ctx<Message>, fsm: Fsm<Order>) -> HandlerResult {
    fsm.clear().await?;
    msg.answer("Заказ принят").await?;
    Ok(())
}

async fn cancel(msg: Ctx<Message>, fsm: Fsm<Order>) -> HandlerResult {
    fsm.clear().await?;
    msg.answer("Заказ отменён")
        .reply_markup(ReplyKeyboardRemove::new())
        .await?;
    Ok(())
}
