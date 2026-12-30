use std::env::VarError;

use paperplane::{Bot, Dispatcher, DispatcherError, Webhook, WebhookError};

const WEBHOOK_URL: &str = "WEBHOOK_URL";
const WEBHOOK_LISTEN: &str = "WEBHOOK_LISTEN";
const WEBHOOK_SECRET: &str = "WEBHOOK_SECRET";
const DEFAULT_LISTEN: &str = "0.0.0.0:8080";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Launch {
    Polling,
    Webhook {
        url: String,
        listen: String,
        secret: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{variable} is not valid Unicode")]
pub struct LaunchError {
    variable: &'static str,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum RunError {
    #[error("long polling failed")]
    Polling(#[source] DispatcherError),
    #[error("webhook failed")]
    Webhook(#[source] WebhookError),
}

impl Launch {
    pub fn from_env() -> Result<Self, LaunchError> {
        Self::detect(std::env::var)
    }

    fn detect(
        lookup: impl Fn(&'static str) -> Result<String, VarError>,
    ) -> Result<Self, LaunchError> {
        let read = |variable| match lookup(variable) {
            Ok(value) => Ok(Some(value)),
            Err(VarError::NotPresent) => Ok(None),
            Err(VarError::NotUnicode(_)) => Err(LaunchError { variable }),
        };
        let Some(url) = read(WEBHOOK_URL)? else {
            return Ok(Self::Polling);
        };
        Ok(Self::Webhook {
            url,
            listen: read(WEBHOOK_LISTEN)?.unwrap_or_else(|| DEFAULT_LISTEN.to_owned()),
            secret: read(WEBHOOK_SECRET)?,
        })
    }
}

pub async fn run(dispatcher: &Dispatcher, bot: Bot, launch: Launch) -> Result<(), RunError> {
    match launch {
        Launch::Polling => {
            tracing::info!("receiving updates with long polling");
            dispatcher.run_polling(bot).await.map_err(RunError::Polling)
        }
        Launch::Webhook {
            url,
            listen,
            secret,
        } => {
            tracing::info!(url = %url, listen = %listen, "serving the webhook");
            let mut webhook = Webhook::new(url).listen(listen);
            if let Some(secret) = secret {
                webhook = webhook.secret_token(secret);
            }
            dispatcher
                .run_webhook(bot, webhook)
                .await
                .map_err(RunError::Webhook)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lookup(
        variables: &'static [(&'static str, &'static str)],
    ) -> impl Fn(&'static str) -> Result<String, VarError> {
        move |variable| {
            variables
                .iter()
                .find(|(name, _)| *name == variable)
                .map(|(_, value)| (*value).to_owned())
                .ok_or(VarError::NotPresent)
        }
    }

    #[test]
    fn without_a_webhook_url_the_bot_uses_long_polling() {
        assert_eq!(Launch::detect(lookup(&[])).unwrap(), Launch::Polling);
        assert_eq!(
            Launch::detect(lookup(&[(WEBHOOK_SECRET, "s3cret")])).unwrap(),
            Launch::Polling
        );
    }

    #[test]
    fn a_webhook_url_switches_the_bot_to_the_webhook_with_a_default_address() {
        assert_eq!(
            Launch::detect(lookup(&[(WEBHOOK_URL, "https://bot.example.com/telegram")])).unwrap(),
            Launch::Webhook {
                url: "https://bot.example.com/telegram".to_owned(),
                listen: DEFAULT_LISTEN.to_owned(),
                secret: None,
            }
        );
    }

    #[test]
    fn the_address_and_the_secret_token_come_from_the_environment() {
        assert_eq!(
            Launch::detect(lookup(&[
                (WEBHOOK_URL, "https://bot.example.com/telegram"),
                (WEBHOOK_LISTEN, "127.0.0.1:3000"),
                (WEBHOOK_SECRET, "s3cret"),
            ]))
            .unwrap(),
            Launch::Webhook {
                url: "https://bot.example.com/telegram".to_owned(),
                listen: "127.0.0.1:3000".to_owned(),
                secret: Some("s3cret".to_owned()),
            }
        );
    }

    #[test]
    fn a_broken_variable_names_itself_without_showing_the_value() {
        let error = Launch::detect(|variable| {
            if variable == WEBHOOK_SECRET {
                Err(VarError::NotUnicode("s3cret".into()))
            } else {
                Ok("https://bot.example.com/telegram".to_owned())
            }
        })
        .unwrap_err();
        assert_eq!(error.to_string(), "WEBHOOK_SECRET is not valid Unicode");
        assert!(!format!("{error:?}").contains("s3cret"));
    }
}
