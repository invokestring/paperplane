use paperplane::prelude::*;

pub(crate) fn router() -> Router {
    Router::new().message(command("card"), card)
}

async fn card(msg: Ctx<Message>, user: User) -> HandlerResult {
    msg.answer(text![
        bold("Заказ №1042"),
        "\n",
        "Сумма: ",
        code("250 ⭐"),
        "\n",
        "Статус: ",
        italic("в сборке"),
        "\n",
        link("Открыть заказ", "https://example.com/orders/1042"),
        " · ",
        user.mention(),
        "\n",
        expandable_quote("Доставка курьером. Оплата при получении. Возврат — 14 дней.")
    ])
    .await?;
    Ok(())
}
