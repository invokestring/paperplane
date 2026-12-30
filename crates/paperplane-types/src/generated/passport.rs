/// Describes data required for decrypting and authenticating [EncryptedPassportElement](https://core.telegram.org/bots/api#encryptedpassportelement). See the [Telegram Passport Documentation](https://core.telegram.org/passport#receiving-information) for a complete description of the data decryption and authentication processes.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#encryptedcredentials)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct EncryptedCredentials {
    /// Base64-encoded encrypted JSON-serialized data with unique user's payload, data hashes and secrets required for [EncryptedPassportElement](https://core.telegram.org/bots/api#encryptedpassportelement) decryption and authentication
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#encryptedcredentials)
    pub data: String,
    /// Base64-encoded data hash for data authentication
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#encryptedcredentials)
    pub hash: String,
    /// Base64-encoded secret, encrypted with the bot's public RSA key, required for data decryption
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#encryptedcredentials)
    pub secret: String,
}
/// Describes documents or other Telegram Passport elements shared with the bot by the user.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#encryptedpassportelement)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct EncryptedPassportElement {
    /// Element type. One of “`personal_details`”, “passport”, “`driver_license`”, “`identity_card`”, “`internal_passport`”, “address”, “`utility_bill`”, “`bank_statement`”, “`rental_agreement`”, “`passport_registration`”, “`temporary_registration`”, “`phone_number`”, “email”.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#encryptedpassportelement)
    #[serde(rename = "type")]
    pub kind: String,
    /// _Optional_. Base64-encoded encrypted Telegram Passport element data provided by the user; available only for “`personal_details`”, “passport”, “`driver_license`”, “`identity_card`”, “`internal_passport`” and “address” types. Can be decrypted and verified using the accompanying [EncryptedCredentials](https://core.telegram.org/bots/api#encryptedcredentials).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#encryptedpassportelement)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    /// _Optional_. User's verified phone number; available only for “`phone_number`” type
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#encryptedpassportelement)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// _Optional_. User's verified email address; available only for “email” type
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#encryptedpassportelement)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// _Optional_. Array of encrypted files with documents provided by the user; available only for “`utility_bill`”, “`bank_statement`”, “`rental_agreement`”, “`passport_registration`” and “`temporary_registration`” types. Files can be decrypted and verified using the accompanying [EncryptedCredentials](https://core.telegram.org/bots/api#encryptedcredentials).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#encryptedpassportelement)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<crate::PassportFile>,
    /// _Optional_. Encrypted file with the front side of the document, provided by the user; available only for “passport”, “`driver_license`”, “`identity_card`” and “`internal_passport`”. The file can be decrypted and verified using the accompanying [EncryptedCredentials](https://core.telegram.org/bots/api#encryptedcredentials).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#encryptedpassportelement)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub front_side: Option<crate::PassportFile>,
    /// _Optional_. Encrypted file with the reverse side of the document, provided by the user; available only for “`driver_license`” and “`identity_card`”. The file can be decrypted and verified using the accompanying [EncryptedCredentials](https://core.telegram.org/bots/api#encryptedcredentials).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#encryptedpassportelement)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reverse_side: Option<crate::PassportFile>,
    /// _Optional_. Encrypted file with the selfie of the user holding a document, provided by the user; available if requested for “passport”, “`driver_license`”, “`identity_card`” and “`internal_passport`”. The file can be decrypted and verified using the accompanying [EncryptedCredentials](https://core.telegram.org/bots/api#encryptedcredentials).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#encryptedpassportelement)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selfie: Option<crate::PassportFile>,
    /// _Optional_. Array of encrypted files with translated versions of documents provided by the user; available if requested for “passport”, “`driver_license`”, “`identity_card`”, “`internal_passport`”, “`utility_bill`”, “`bank_statement`”, “`rental_agreement`”, “`passport_registration`” and “`temporary_registration`” types. Files can be decrypted and verified using the accompanying [EncryptedCredentials](https://core.telegram.org/bots/api#encryptedcredentials).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#encryptedpassportelement)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub translation: Vec<crate::PassportFile>,
    /// Base64-encoded element hash for using in [PassportElementErrorUnspecified](https://core.telegram.org/bots/api#passportelementerrorunspecified)
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#encryptedpassportelement)
    pub hash: String,
}
/// Describes Telegram Passport data shared with the bot by the user.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#passportdata)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PassportData {
    /// Array with information shared with the bot about documents and other Telegram Passport elements
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportdata)
    #[serde(default)]
    pub data: Vec<crate::EncryptedPassportElement>,
    /// Encrypted credentials required to decrypt the data
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportdata)
    pub credentials: crate::EncryptedCredentials,
}
/// This object represents an error in the Telegram Passport element which was submitted that should be resolved by the user. It should be one of:
///
/// - [PassportElementErrorDataField](https://core.telegram.org/bots/api#passportelementerrordatafield)
///  - [PassportElementErrorFrontSide](https://core.telegram.org/bots/api#passportelementerrorfrontside)
///  - [PassportElementErrorReverseSide](https://core.telegram.org/bots/api#passportelementerrorreverseside)
///  - [PassportElementErrorSelfie](https://core.telegram.org/bots/api#passportelementerrorselfie)
///  - [PassportElementErrorFile](https://core.telegram.org/bots/api#passportelementerrorfile)
///  - [PassportElementErrorFiles](https://core.telegram.org/bots/api#passportelementerrorfiles)
///  - [PassportElementErrorTranslationFile](https://core.telegram.org/bots/api#passportelementerrortranslationfile)
///  - [PassportElementErrorTranslationFiles](https://core.telegram.org/bots/api#passportelementerrortranslationfiles)
///  - [PassportElementErrorUnspecified](https://core.telegram.org/bots/api#passportelementerrorunspecified)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerror)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(untagged)]
#[non_exhaustive]
pub enum PassportElementError {
    /// Represents an issue in one of the data fields that was provided by the user. The error is considered resolved when the field's value changes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrordatafield)
    DataField(Box<crate::PassportElementErrorDataField>),
    /// Represents an issue with the front side of a document. The error is considered resolved when the file with the front side of the document changes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfrontside)
    FrontSide(Box<crate::PassportElementErrorFrontSide>),
    /// Represents an issue with the reverse side of a document. The error is considered resolved when the file with the reverse side of the document changes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorreverseside)
    ReverseSide(Box<crate::PassportElementErrorReverseSide>),
    /// Represents an issue with the selfie with a document. The error is considered resolved when the file with the selfie changes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorselfie)
    Selfie(Box<crate::PassportElementErrorSelfie>),
    /// Represents an issue with a document scan. The error is considered resolved when the file with the document scan changes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfile)
    File(Box<crate::PassportElementErrorFile>),
    /// Represents an issue with a list of scans. The error is considered resolved when the list of files containing the scans changes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfiles)
    Files(Box<crate::PassportElementErrorFiles>),
    /// Represents an issue with one of the files that constitute the translation of a document. The error is considered resolved when the file changes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfile)
    TranslationFile(Box<crate::PassportElementErrorTranslationFile>),
    /// Represents an issue with the translated version of a document. The error is considered resolved when a file with the document translation changes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfiles)
    TranslationFiles(Box<crate::PassportElementErrorTranslationFiles>),
    /// Represents an issue in an unspecified place. The error is considered resolved when new data is added.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorunspecified)
    Unspecified(Box<crate::PassportElementErrorUnspecified>),
    Unknown(serde_json::Value),
}
impl<'de> serde::Deserialize<'de> for PassportElementError {
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <serde_json::Value as serde::Deserialize>::deserialize(deserializer)?;
        Self::from_value(value).map_err(serde::de::Error::custom)
    }
}
impl PassportElementError {
    fn from_value(value: serde_json::Value) -> std::result::Result<Self, serde_json::Error> {
        match value.get("source").and_then(serde_json::Value::as_str) {
            Some("data") => serde_json::from_value(value).map(Self::DataField),
            Some("file") => serde_json::from_value(value).map(Self::File),
            Some("files") => serde_json::from_value(value).map(Self::Files),
            Some("front_side") => serde_json::from_value(value).map(Self::FrontSide),
            Some("reverse_side") => serde_json::from_value(value).map(Self::ReverseSide),
            Some("selfie") => serde_json::from_value(value).map(Self::Selfie),
            Some("translation_file") => serde_json::from_value(value).map(Self::TranslationFile),
            Some("translation_files") => serde_json::from_value(value).map(Self::TranslationFiles),
            Some("unspecified") => serde_json::from_value(value).map(Self::Unspecified),
            _ => Ok(Self::Unknown(value)),
        }
    }
}
impl From<crate::PassportElementErrorDataField> for PassportElementError {
    fn from(value: crate::PassportElementErrorDataField) -> Self {
        Self::DataField(Box::new(value))
    }
}
impl From<crate::PassportElementErrorFrontSide> for PassportElementError {
    fn from(value: crate::PassportElementErrorFrontSide) -> Self {
        Self::FrontSide(Box::new(value))
    }
}
impl From<crate::PassportElementErrorReverseSide> for PassportElementError {
    fn from(value: crate::PassportElementErrorReverseSide) -> Self {
        Self::ReverseSide(Box::new(value))
    }
}
impl From<crate::PassportElementErrorSelfie> for PassportElementError {
    fn from(value: crate::PassportElementErrorSelfie) -> Self {
        Self::Selfie(Box::new(value))
    }
}
impl From<crate::PassportElementErrorFile> for PassportElementError {
    fn from(value: crate::PassportElementErrorFile) -> Self {
        Self::File(Box::new(value))
    }
}
impl From<crate::PassportElementErrorFiles> for PassportElementError {
    fn from(value: crate::PassportElementErrorFiles) -> Self {
        Self::Files(Box::new(value))
    }
}
impl From<crate::PassportElementErrorTranslationFile> for PassportElementError {
    fn from(value: crate::PassportElementErrorTranslationFile) -> Self {
        Self::TranslationFile(Box::new(value))
    }
}
impl From<crate::PassportElementErrorTranslationFiles> for PassportElementError {
    fn from(value: crate::PassportElementErrorTranslationFiles) -> Self {
        Self::TranslationFiles(Box::new(value))
    }
}
impl From<crate::PassportElementErrorUnspecified> for PassportElementError {
    fn from(value: crate::PassportElementErrorUnspecified) -> Self {
        Self::Unspecified(Box::new(value))
    }
}
/// Represents an issue in one of the data fields that was provided by the user. The error is considered resolved when the field's value changes.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrordatafield)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PassportElementErrorDataField {
    /// Error source, must be _data_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrordatafield)
    pub source: String,
    /// The section of the user's Telegram Passport which has the error, one of “`personal_details`”, “passport”, “`driver_license`”, “`identity_card`”, “`internal_passport`”, “address”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrordatafield)
    #[serde(rename = "type")]
    pub kind: String,
    /// Name of the data field which has the error
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrordatafield)
    pub field_name: String,
    /// Base64-encoded data hash
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrordatafield)
    pub data_hash: String,
    /// Error message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrordatafield)
    pub message: String,
}
impl PassportElementErrorDataField {
    /// Represents an issue in one of the data fields that was provided by the user. The error is considered resolved when the field's value changes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrordatafield)
    #[must_use]
    pub fn new(
        kind: impl Into<String>,
        field_name: impl Into<String>,
        data_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: ("data").into(),
            kind: kind.into(),
            field_name: field_name.into(),
            data_hash: data_hash.into(),
            message: message.into(),
        }
    }
    /// The section of the user's Telegram Passport which has the error, one of “`personal_details`”, “passport”, “`driver_license`”, “`identity_card`”, “`internal_passport`”, “address”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrordatafield)
    #[must_use]
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = value.into();
        self
    }
    /// Name of the data field which has the error
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrordatafield)
    #[must_use]
    pub fn field_name(mut self, value: impl Into<String>) -> Self {
        self.field_name = value.into();
        self
    }
    /// Base64-encoded data hash
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrordatafield)
    #[must_use]
    pub fn data_hash(mut self, value: impl Into<String>) -> Self {
        self.data_hash = value.into();
        self
    }
    /// Error message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrordatafield)
    #[must_use]
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = value.into();
        self
    }
}
/// Represents an issue with a document scan. The error is considered resolved when the file with the document scan changes.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfile)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PassportElementErrorFile {
    /// Error source, must be _file_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfile)
    pub source: String,
    /// The section of the user's Telegram Passport which has the issue, one of “`utility_bill`”, “`bank_statement`”, “`rental_agreement`”, “`passport_registration`”, “`temporary_registration`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfile)
    #[serde(rename = "type")]
    pub kind: String,
    /// Base64-encoded file hash
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfile)
    pub file_hash: String,
    /// Error message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfile)
    pub message: String,
}
impl PassportElementErrorFile {
    /// Represents an issue with a document scan. The error is considered resolved when the file with the document scan changes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfile)
    #[must_use]
    pub fn new(
        kind: impl Into<String>,
        file_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: ("file").into(),
            kind: kind.into(),
            file_hash: file_hash.into(),
            message: message.into(),
        }
    }
    /// The section of the user's Telegram Passport which has the issue, one of “`utility_bill`”, “`bank_statement`”, “`rental_agreement`”, “`passport_registration`”, “`temporary_registration`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfile)
    #[must_use]
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = value.into();
        self
    }
    /// Base64-encoded file hash
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfile)
    #[must_use]
    pub fn file_hash(mut self, value: impl Into<String>) -> Self {
        self.file_hash = value.into();
        self
    }
    /// Error message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfile)
    #[must_use]
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = value.into();
        self
    }
}
/// Represents an issue with a list of scans. The error is considered resolved when the list of files containing the scans changes.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfiles)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PassportElementErrorFiles {
    /// Error source, must be _files_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfiles)
    pub source: String,
    /// The section of the user's Telegram Passport which has the issue, one of “`utility_bill`”, “`bank_statement`”, “`rental_agreement`”, “`passport_registration`”, “`temporary_registration`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfiles)
    #[serde(rename = "type")]
    pub kind: String,
    /// List of base64-encoded file hashes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfiles)
    pub file_hashes: Vec<String>,
    /// Error message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfiles)
    pub message: String,
}
impl PassportElementErrorFiles {
    /// Represents an issue with a list of scans. The error is considered resolved when the list of files containing the scans changes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfiles)
    #[must_use]
    pub fn new(
        kind: impl Into<String>,
        file_hashes: impl IntoIterator<Item = impl Into<String>>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: ("files").into(),
            kind: kind.into(),
            file_hashes: file_hashes.into_iter().map(Into::into).collect(),
            message: message.into(),
        }
    }
    /// The section of the user's Telegram Passport which has the issue, one of “`utility_bill`”, “`bank_statement`”, “`rental_agreement`”, “`passport_registration`”, “`temporary_registration`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfiles)
    #[must_use]
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = value.into();
        self
    }
    /// List of base64-encoded file hashes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfiles)
    #[must_use]
    pub fn file_hashes(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.file_hashes = value.into_iter().map(Into::into).collect();
        self
    }
    /// Error message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfiles)
    #[must_use]
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = value.into();
        self
    }
}
/// Represents an issue with the front side of a document. The error is considered resolved when the file with the front side of the document changes.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfrontside)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PassportElementErrorFrontSide {
    /// Error source, must be _`front_side`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfrontside)
    pub source: String,
    /// The section of the user's Telegram Passport which has the issue, one of “passport”, “`driver_license`”, “`identity_card`”, “`internal_passport`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfrontside)
    #[serde(rename = "type")]
    pub kind: String,
    /// Base64-encoded hash of the file with the front side of the document
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfrontside)
    pub file_hash: String,
    /// Error message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfrontside)
    pub message: String,
}
impl PassportElementErrorFrontSide {
    /// Represents an issue with the front side of a document. The error is considered resolved when the file with the front side of the document changes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfrontside)
    #[must_use]
    pub fn new(
        kind: impl Into<String>,
        file_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: ("front_side").into(),
            kind: kind.into(),
            file_hash: file_hash.into(),
            message: message.into(),
        }
    }
    /// The section of the user's Telegram Passport which has the issue, one of “passport”, “`driver_license`”, “`identity_card`”, “`internal_passport`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfrontside)
    #[must_use]
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = value.into();
        self
    }
    /// Base64-encoded hash of the file with the front side of the document
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfrontside)
    #[must_use]
    pub fn file_hash(mut self, value: impl Into<String>) -> Self {
        self.file_hash = value.into();
        self
    }
    /// Error message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorfrontside)
    #[must_use]
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = value.into();
        self
    }
}
/// Represents an issue with the reverse side of a document. The error is considered resolved when the file with the reverse side of the document changes.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorreverseside)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PassportElementErrorReverseSide {
    /// Error source, must be _`reverse_side`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorreverseside)
    pub source: String,
    /// The section of the user's Telegram Passport which has the issue, one of “`driver_license`”, “`identity_card`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorreverseside)
    #[serde(rename = "type")]
    pub kind: String,
    /// Base64-encoded hash of the file with the reverse side of the document
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorreverseside)
    pub file_hash: String,
    /// Error message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorreverseside)
    pub message: String,
}
impl PassportElementErrorReverseSide {
    /// Represents an issue with the reverse side of a document. The error is considered resolved when the file with the reverse side of the document changes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorreverseside)
    #[must_use]
    pub fn new(
        kind: impl Into<String>,
        file_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: ("reverse_side").into(),
            kind: kind.into(),
            file_hash: file_hash.into(),
            message: message.into(),
        }
    }
    /// The section of the user's Telegram Passport which has the issue, one of “`driver_license`”, “`identity_card`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorreverseside)
    #[must_use]
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = value.into();
        self
    }
    /// Base64-encoded hash of the file with the reverse side of the document
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorreverseside)
    #[must_use]
    pub fn file_hash(mut self, value: impl Into<String>) -> Self {
        self.file_hash = value.into();
        self
    }
    /// Error message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorreverseside)
    #[must_use]
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = value.into();
        self
    }
}
/// Represents an issue with the selfie with a document. The error is considered resolved when the file with the selfie changes.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorselfie)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PassportElementErrorSelfie {
    /// Error source, must be _selfie_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorselfie)
    pub source: String,
    /// The section of the user's Telegram Passport which has the issue, one of “passport”, “`driver_license`”, “`identity_card`”, “`internal_passport`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorselfie)
    #[serde(rename = "type")]
    pub kind: String,
    /// Base64-encoded hash of the file with the selfie
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorselfie)
    pub file_hash: String,
    /// Error message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorselfie)
    pub message: String,
}
impl PassportElementErrorSelfie {
    /// Represents an issue with the selfie with a document. The error is considered resolved when the file with the selfie changes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorselfie)
    #[must_use]
    pub fn new(
        kind: impl Into<String>,
        file_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: ("selfie").into(),
            kind: kind.into(),
            file_hash: file_hash.into(),
            message: message.into(),
        }
    }
    /// The section of the user's Telegram Passport which has the issue, one of “passport”, “`driver_license`”, “`identity_card`”, “`internal_passport`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorselfie)
    #[must_use]
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = value.into();
        self
    }
    /// Base64-encoded hash of the file with the selfie
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorselfie)
    #[must_use]
    pub fn file_hash(mut self, value: impl Into<String>) -> Self {
        self.file_hash = value.into();
        self
    }
    /// Error message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorselfie)
    #[must_use]
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = value.into();
        self
    }
}
/// Represents an issue with one of the files that constitute the translation of a document. The error is considered resolved when the file changes.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfile)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PassportElementErrorTranslationFile {
    /// Error source, must be _`translation_file`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfile)
    pub source: String,
    /// Type of element of the user's Telegram Passport which has the issue, one of “passport”, “`driver_license`”, “`identity_card`”, “`internal_passport`”, “`utility_bill`”, “`bank_statement`”, “`rental_agreement`”, “`passport_registration`”, “`temporary_registration`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfile)
    #[serde(rename = "type")]
    pub kind: String,
    /// Base64-encoded file hash
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfile)
    pub file_hash: String,
    /// Error message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfile)
    pub message: String,
}
impl PassportElementErrorTranslationFile {
    /// Represents an issue with one of the files that constitute the translation of a document. The error is considered resolved when the file changes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfile)
    #[must_use]
    pub fn new(
        kind: impl Into<String>,
        file_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: ("translation_file").into(),
            kind: kind.into(),
            file_hash: file_hash.into(),
            message: message.into(),
        }
    }
    /// Type of element of the user's Telegram Passport which has the issue, one of “passport”, “`driver_license`”, “`identity_card`”, “`internal_passport`”, “`utility_bill`”, “`bank_statement`”, “`rental_agreement`”, “`passport_registration`”, “`temporary_registration`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfile)
    #[must_use]
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = value.into();
        self
    }
    /// Base64-encoded file hash
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfile)
    #[must_use]
    pub fn file_hash(mut self, value: impl Into<String>) -> Self {
        self.file_hash = value.into();
        self
    }
    /// Error message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfile)
    #[must_use]
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = value.into();
        self
    }
}
/// Represents an issue with the translated version of a document. The error is considered resolved when a file with the document translation changes.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfiles)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PassportElementErrorTranslationFiles {
    /// Error source, must be _`translation_files`_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfiles)
    pub source: String,
    /// Type of element of the user's Telegram Passport which has the issue, one of “passport”, “`driver_license`”, “`identity_card`”, “`internal_passport`”, “`utility_bill`”, “`bank_statement`”, “`rental_agreement`”, “`passport_registration`”, “`temporary_registration`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfiles)
    #[serde(rename = "type")]
    pub kind: String,
    /// List of base64-encoded file hashes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfiles)
    pub file_hashes: Vec<String>,
    /// Error message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfiles)
    pub message: String,
}
impl PassportElementErrorTranslationFiles {
    /// Represents an issue with the translated version of a document. The error is considered resolved when a file with the document translation changes.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfiles)
    #[must_use]
    pub fn new(
        kind: impl Into<String>,
        file_hashes: impl IntoIterator<Item = impl Into<String>>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: ("translation_files").into(),
            kind: kind.into(),
            file_hashes: file_hashes.into_iter().map(Into::into).collect(),
            message: message.into(),
        }
    }
    /// Type of element of the user's Telegram Passport which has the issue, one of “passport”, “`driver_license`”, “`identity_card`”, “`internal_passport`”, “`utility_bill`”, “`bank_statement`”, “`rental_agreement`”, “`passport_registration`”, “`temporary_registration`”
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfiles)
    #[must_use]
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = value.into();
        self
    }
    /// List of base64-encoded file hashes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfiles)
    #[must_use]
    pub fn file_hashes(mut self, value: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.file_hashes = value.into_iter().map(Into::into).collect();
        self
    }
    /// Error message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrortranslationfiles)
    #[must_use]
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = value.into();
        self
    }
}
/// Represents an issue in an unspecified place. The error is considered resolved when new data is added.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorunspecified)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PassportElementErrorUnspecified {
    /// Error source, must be _unspecified_
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorunspecified)
    pub source: String,
    /// Type of element of the user's Telegram Passport which has the issue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorunspecified)
    #[serde(rename = "type")]
    pub kind: String,
    /// Base64-encoded element hash
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorunspecified)
    pub element_hash: String,
    /// Error message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorunspecified)
    pub message: String,
}
impl PassportElementErrorUnspecified {
    /// Represents an issue in an unspecified place. The error is considered resolved when new data is added.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorunspecified)
    #[must_use]
    pub fn new(
        kind: impl Into<String>,
        element_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: ("unspecified").into(),
            kind: kind.into(),
            element_hash: element_hash.into(),
            message: message.into(),
        }
    }
    /// Type of element of the user's Telegram Passport which has the issue
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorunspecified)
    #[must_use]
    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = value.into();
        self
    }
    /// Base64-encoded element hash
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorunspecified)
    #[must_use]
    pub fn element_hash(mut self, value: impl Into<String>) -> Self {
        self.element_hash = value.into();
        self
    }
    /// Error message
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportelementerrorunspecified)
    #[must_use]
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = value.into();
        self
    }
}
/// This object represents a file uploaded to Telegram Passport. Currently all Telegram Passport files are in JPEG format when decrypted and don't exceed 10MB.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#passportfile)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct PassportFile {
    /// Identifier for this file, which can be used to download or reuse the file
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportfile)
    pub file_id: String,
    /// Unique identifier for this file, which is supposed to be the same over time and for different bots. Can't be used to download or reuse the file.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportfile)
    pub file_unique_id: String,
    /// File size in bytes
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportfile)
    pub file_size: i64,
    /// Unix time when the file was uploaded
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#passportfile)
    pub file_date: crate::UnixTime,
}
