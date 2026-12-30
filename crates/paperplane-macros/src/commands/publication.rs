use std::collections::BTreeSet;

use darling::FromMeta;

const DESCRIPTION_CHARACTERS: usize = 256;

#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, FromMeta)]
#[darling(rename_all = "snake_case")]
pub(super) enum ScopeKind {
    #[default]
    Default,
    AllPrivateChats,
    AllGroupChats,
    AllChatAdministrators,
    Chat,
    ChatAdministrators,
    ChatMember,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Recipient {
    Id(i64),
    Username(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Scope {
    pub kind: ScopeKind,
    pub chat_id: Option<Recipient>,
    pub user_id: Option<i64>,
}

pub(super) struct Description {
    pub scope: Scope,
    pub language_code: Option<String>,
    pub text: String,
}

#[derive(FromMeta)]
pub(super) struct RawDescription {
    #[darling(default)]
    scope: ScopeKind,
    language_code: Option<String>,
    chat_id: Option<String>,
    user_id: Option<i64>,
    text: String,
}

pub(super) fn descriptions(
    base: Option<String>,
    entries: Vec<RawDescription>,
    hidden: bool,
    ident: &syn::Ident,
) -> darling::Result<Vec<Description>> {
    let base = base.map(|text| RawDescription {
        scope: ScopeKind::Default,
        language_code: None,
        chat_id: None,
        user_id: None,
        text,
    });
    let mut seen = BTreeSet::new();
    let mut descriptions = Vec::new();
    for entry in base.into_iter().chain(entries) {
        if entry.text.trim().is_empty() || entry.text.chars().count() > DESCRIPTION_CHARACTERS {
            return Err(darling::Error::custom(
                "command description must contain 1..=256 characters",
            )
            .with_span(ident));
        }
        if entry.language_code.as_ref().is_some_and(|language| {
            language.len() != 2 || !language.bytes().all(|byte| byte.is_ascii_lowercase())
        }) {
            return Err(darling::Error::custom(
                "language_code must contain two lowercase ASCII letters",
            )
            .with_span(ident));
        }
        let scope = scope(entry.scope, entry.chat_id, entry.user_id)
            .map_err(|error| error.with_span(ident))?;
        if !seen.insert((scope.clone(), entry.language_code.clone())) {
            return Err(darling::Error::custom(
                "duplicate command description for the same scope and language_code",
            )
            .with_span(ident));
        }
        descriptions.push(Description {
            scope,
            language_code: entry.language_code,
            text: entry.text,
        });
    }
    if descriptions.is_empty() && !hidden {
        return Err(
            darling::Error::custom("visible commands require a description").with_span(ident),
        );
    }
    Ok(descriptions)
}

fn scope(kind: ScopeKind, chat_id: Option<String>, user_id: Option<i64>) -> darling::Result<Scope> {
    let requires_chat = matches!(
        kind,
        ScopeKind::Chat | ScopeKind::ChatAdministrators | ScopeKind::ChatMember
    );
    if requires_chat != chat_id.is_some() {
        return Err(darling::Error::custom(if requires_chat {
            "this scope requires chat_id"
        } else {
            "chat_id is only supported for chat scopes"
        }));
    }
    if matches!(kind, ScopeKind::ChatMember) != user_id.is_some() {
        return Err(darling::Error::custom(
            if matches!(kind, ScopeKind::ChatMember) {
                "chat_member scope requires user_id"
            } else {
                "user_id is only supported for chat_member scope"
            },
        ));
    }
    if user_id.is_some_and(|id| id <= 0) {
        return Err(darling::Error::custom("user_id must be positive"));
    }
    let chat_id = chat_id.map(|value| recipient(&value)).transpose()?;
    Ok(Scope {
        kind,
        chat_id,
        user_id,
    })
}

fn recipient(value: &str) -> darling::Result<Recipient> {
    if let Ok(id) = value.parse::<i64>() {
        if id == 0 {
            return Err(darling::Error::custom("chat_id must not be zero"));
        }
        return Ok(Recipient::Id(id));
    }
    if let Some(username) = value.strip_prefix('@')
        && !username.is_empty()
        && username
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        return Ok(Recipient::Username(value.into()));
    }
    Err(darling::Error::custom(
        "chat_id must be a signed 64-bit integer string or @username",
    ))
}
