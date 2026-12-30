use paperplane_types::{
    FormattedText, InlineQueryResult, InlineQueryResultArticle, InputTextMessageContent,
};

const RESULT_ID: &str = "guest-reply";
const TITLE_LIMIT: usize = 64;

pub fn text(text: impl Into<FormattedText>) -> InlineQueryResult {
    let text = text.into();
    let title = title(text.text());
    InlineQueryResultArticle::new(RESULT_ID, title, InputTextMessageContent::new(text)).into()
}

fn title(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .unwrap_or_default()
        .chars()
        .take(TITLE_LIMIT)
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{StyledText, bold, text};

    #[test]
    fn a_guest_reply_is_one_article_carrying_the_text_and_its_entities() {
        let reply: StyledText = text!["Курс: ", bold("92 ₽")];
        assert_eq!(
            serde_json::to_value(super::text(reply)).unwrap(),
            json!({
                "type": "article",
                "id": "guest-reply",
                "title": "Курс: 92 ₽",
                "input_message_content": {
                    "message_text": "Курс: 92 ₽",
                    "entities": [{"type": "bold", "offset": 6, "length": 4}]
                }
            })
        );
    }

    #[test]
    fn the_title_is_the_first_non_empty_line_cut_to_sixty_four_characters() {
        assert_eq!(title("\n  \n  первая строка  \nвторая"), "первая строка");
        assert_eq!(title(&"я".repeat(70)).chars().count(), 64);
        assert_eq!(title(""), "");
    }
}
