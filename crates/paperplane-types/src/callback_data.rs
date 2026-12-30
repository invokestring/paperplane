use std::error::Error;
use std::fmt::{self, Display, Write};
use std::str::{FromStr, Split};

const CALLBACK_DATA_BYTES: usize = 64;

type FieldError = Box<dyn Error + Send + Sync + 'static>;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CallbackDataError {
    #[error("callback data contains {bytes} bytes, exceeding the limit of {limit}")]
    TooLong { bytes: usize, limit: usize },
    #[error("callback prefix must be nonempty and must not contain or overlap the separator")]
    InvalidPrefix,
    #[error("callback separator must be nonempty")]
    InvalidSeparator,
    #[error("callback field `{field}` contains or overlaps the separator")]
    SeparatorInField { field: &'static str },
    #[error("callback field `{field}` is missing")]
    MissingField { field: &'static str },
    #[error("callback data contains an unexpected field")]
    UnexpectedField,
    #[error("callback field `{field}` is invalid: {source}")]
    InvalidField {
        field: &'static str,
        #[source]
        source: FieldError,
    },
    #[error("callback field `{field}` could not be formatted: {source}")]
    FormatField {
        field: &'static str,
        #[source]
        source: fmt::Error,
    },
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` does not implement CallbackData",
    note = "derive CallbackData with #[callback(prefix = \"...\")] or implement CallbackData"
)]
pub trait CallbackData: Sized + Send + Sync + 'static {
    fn pack(&self) -> Result<String, CallbackDataError>;

    fn unpack(data: &str) -> Result<Option<Self>, CallbackDataError>;
}

impl CallbackData for String {
    fn pack(&self) -> Result<String, CallbackDataError> {
        validate_length(self.len())?;
        Ok(self.clone())
    }

    fn unpack(data: &str) -> Result<Option<Self>, CallbackDataError> {
        validate_length(data.len())?;
        Ok(Some(data.to_owned()))
    }
}

#[derive(Debug, Clone)]
pub struct CallbackDataWriter {
    data: String,
    separator: &'static str,
}

impl CallbackDataWriter {
    pub fn new(prefix: &str, separator: &'static str) -> Result<Self, CallbackDataError> {
        validate_configuration(prefix, separator)?;
        validate_length(prefix.len())?;
        Ok(Self {
            data: prefix.into(),
            separator,
        })
    }

    pub fn push<T: Display + ?Sized>(
        &mut self,
        field: &'static str,
        value: &T,
    ) -> Result<(), CallbackDataError> {
        let mut rendered = String::new();
        write!(rendered, "{value}")
            .map_err(|source| CallbackDataError::FormatField { field, source })?;
        if has_separator_collision(&rendered, self.separator) {
            return Err(CallbackDataError::SeparatorInField { field });
        }
        validate_length(self.data.len() + self.separator.len() + rendered.len())?;
        self.data.push_str(self.separator);
        self.data.push_str(&rendered);
        Ok(())
    }

    pub fn finish(self) -> Result<String, CallbackDataError> {
        validate_length(self.data.len())?;
        Ok(self.data)
    }
}

#[derive(Debug, Clone)]
#[must_use = "callback data is only validated once the reader is finished"]
pub struct CallbackDataReader<'a> {
    fields: Split<'a, &'static str>,
}

impl<'a> CallbackDataReader<'a> {
    pub fn new(
        data: &'a str,
        prefix: &str,
        separator: &'static str,
    ) -> Result<Option<Self>, CallbackDataError> {
        validate_configuration(prefix, separator)?;
        let mut fields = data.split(separator);
        if fields.next() != Some(prefix) {
            return Ok(None);
        }
        validate_length(data.len())?;
        Ok(Some(Self { fields }))
    }

    pub fn parse<T: FromStr>(&mut self, field: &'static str) -> Result<T, CallbackDataError>
    where
        T::Err: Into<FieldError>,
    {
        self.fields
            .next()
            .ok_or(CallbackDataError::MissingField { field })?
            .parse()
            .map_err(|source: T::Err| CallbackDataError::InvalidField {
                field,
                source: source.into(),
            })
    }

    pub fn finish(mut self) -> Result<(), CallbackDataError> {
        if self.fields.next().is_some() {
            Err(CallbackDataError::UnexpectedField)
        } else {
            Ok(())
        }
    }
}

fn validate_configuration(prefix: &str, separator: &str) -> Result<(), CallbackDataError> {
    if separator.is_empty() {
        return Err(CallbackDataError::InvalidSeparator);
    }
    if prefix.is_empty() || has_separator_collision(prefix, separator) {
        return Err(CallbackDataError::InvalidPrefix);
    }
    Ok(())
}

fn has_separator_collision(value: &str, separator: &str) -> bool {
    let terminated = format!("{value}{separator}");
    terminated.find(separator) != Some(value.len())
}

fn validate_length(bytes: usize) -> Result<(), CallbackDataError> {
    if bytes > CALLBACK_DATA_BYTES {
        Err(CallbackDataError::TooLong {
            bytes,
            limit: CALLBACK_DATA_BYTES,
        })
    } else {
        Ok(())
    }
}
