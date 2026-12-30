use serde_json::Value;

pub(crate) const INLINE_KEYBOARD: &str = "inline_keyboard";
pub(crate) const REPLY_KEYBOARD: &str = "keyboard";

pub(crate) fn button_rows<'a>(
    markup: &'a Value,
    keyboard: &str,
) -> impl Iterator<Item = &'a Vec<Value>> {
    markup[keyboard]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_array)
}

pub(crate) fn inline_buttons(message: &Value) -> impl Iterator<Item = &Value> {
    button_rows(&message["reply_markup"], INLINE_KEYBOARD).flatten()
}

pub(crate) fn label(button: &Value) -> Option<&str> {
    button["text"].as_str().or_else(|| button.as_str())
}
