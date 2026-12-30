use std::io;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum I18nError {
    #[error("no locales were loaded")]
    Empty,
    #[error("{tag:?} is not a valid locale tag")]
    InvalidLocale { tag: String },
    #[error("failed to read {}: {source}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("syntax error in {origin} for locale {locale} at line {line}: {message}")]
    Syntax {
        locale: String,
        origin: String,
        line: usize,
        message: String,
    },
    #[cfg(feature = "fsm")]
    #[error("no locale storage is configured; call I18n::locale_storage")]
    NoLocaleStorage,
    #[cfg(feature = "fsm")]
    #[error("the locale can only be stored for the user of an update")]
    NoUser,
    #[error("locale {locale:?} is not in the catalog")]
    UnknownLocale { locale: String },
    #[cfg(feature = "fsm")]
    #[error("failed to access the stored locale: {source}")]
    Storage {
        #[source]
        source: paperplane_fsm::StorageError,
    },
    #[error("message {key} is defined more than once for locale {locale} ({origin})")]
    Duplicate {
        locale: String,
        key: String,
        origin: String,
    },
}
