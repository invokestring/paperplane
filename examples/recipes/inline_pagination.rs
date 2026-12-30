use paperplane::prelude::*;

const ITEMS: [&str; 7] = ["Молоко", "Хлеб", "Яйца", "Сыр", "Кофе", "Чай", "Сахар"];
const PER_PAGE: usize = 3;

#[derive(CallbackData, Clone)]
#[callback(prefix = "page")]
struct Page {
    number: usize,
}

pub(crate) fn router() -> Router {
    Router::new()
        .message(command("items"), first_page)
        .callback_query(callback::<Page>(), turn_page)
}

fn page_text(pagination: Pagination) -> String {
    format!(
        "Страница {} из {}\n{}",
        pagination.current(),
        pagination.pages(),
        ITEMS[pagination.range()].join("\n")
    )
}

fn page_keyboard(pagination: Pagination) -> Result<InlineKeyboardMarkup, KeyboardError> {
    InlineKeyboard::new()
        .pagination(pagination, |number| Page { number })
        .build()
}

async fn first_page(msg: Ctx<Message>) -> HandlerResult {
    let pagination = Pagination::new(ITEMS.len(), PER_PAGE);
    msg.answer(page_text(pagination))
        .reply_markup(page_keyboard(pagination)?)
        .await?;
    Ok(())
}

async fn turn_page(callback: Ctx<CallbackQuery>, page: Page) -> HandlerResult {
    let pagination = Pagination::new(ITEMS.len(), PER_PAGE).page(page.number);
    callback.answer().await?;
    callback
        .edit_text(page_text(pagination))
        .reply_markup(page_keyboard(pagination)?)
        .await?;
    Ok(())
}
