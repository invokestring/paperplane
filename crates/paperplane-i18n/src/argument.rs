use std::borrow::Cow;

use fluent_bundle::FluentValue;

#[derive(Debug, Clone, PartialEq)]
pub struct Argument(FluentValue<'static>);

impl Argument {
    #[must_use]
    pub fn html(value: impl AsRef<str>) -> Self {
        Self::from(escaped_for_html(value.as_ref()))
    }

    pub(crate) fn value(&self) -> FluentValue<'static> {
        self.0.clone()
    }
}

fn escaped_for_html(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            other => escaped.push(other),
        }
    }
    escaped
}

impl From<String> for Argument {
    fn from(value: String) -> Self {
        Self(FluentValue::String(Cow::Owned(value)))
    }
}

impl From<&str> for Argument {
    fn from(value: &str) -> Self {
        Self::from(value.to_owned())
    }
}

impl From<&String> for Argument {
    fn from(value: &String) -> Self {
        Self::from(value.clone())
    }
}

macro_rules! numeric_arguments {
    ($($number:ty),* $(,)?) => {
        $(
            impl From<$number> for Argument {
                fn from(value: $number) -> Self {
                    Self(FluentValue::from(value))
                }
            }
        )*
    };
}

numeric_arguments!(i8, i16, i32, i64, isize, u8, u16, u32, u64, usize, f32, f64);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_arguments_escape_the_characters_telegram_reads_as_markup() {
        assert_eq!(
            Argument::html("<b>Bob</b> & \"Co\""),
            Argument::from("&lt;b&gt;Bob&lt;/b&gt; &amp; &quot;Co&quot;")
        );
    }

    #[test]
    fn html_arguments_leave_text_without_markup_untouched() {
        assert_eq!(Argument::html("Анна"), Argument::from("Анна"));
    }
}
