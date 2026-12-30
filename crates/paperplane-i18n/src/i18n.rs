use std::collections::BTreeSet;
use std::fmt;
use std::path::Path;
use std::sync::Arc;

use paperplane_dispatch::{
    BotCommands, CommandSet, Context, Extension, Extensions, FromContext, Rejection, Router,
};
use paperplane_types::{BotCommand, Update, User};

use crate::catalog::{Catalog, Source, directory_sources};
use crate::{Argument, I18nError};

type Selector = Arc<dyn Fn(&Update) -> Option<String> + Send + Sync>;

const COMMAND_PREFIX: &str = "command-";

#[derive(Clone)]
pub struct I18n {
    catalog: Arc<Catalog>,
    default: usize,
    current: usize,
    selector: Option<Selector>,
    #[cfg(feature = "fsm")]
    stored: Option<crate::stored::StoredLocale>,
}

impl fmt::Debug for I18n {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("I18n")
            .field("locale", &self.locale())
            .field("default", &self.catalog.tag(self.default))
            .field("locales", &self.locales().collect::<Vec<_>>())
            .field("custom_selector", &self.selector.is_some())
            .finish_non_exhaustive()
    }
}

impl I18n {
    fn with_catalog(catalog: Catalog) -> Self {
        Self {
            catalog: Arc::new(catalog),
            default: 0,
            current: 0,
            selector: None,
            #[cfg(feature = "fsm")]
            stored: None,
        }
    }

    pub fn from_sources<L: Into<String>, S: Into<String>>(
        sources: impl IntoIterator<Item = (L, S)>,
    ) -> Result<Self, I18nError> {
        let sources = sources
            .into_iter()
            .enumerate()
            .map(|(index, (locale, text))| Source {
                locale: locale.into(),
                origin: format!("source {}", index + 1),
                text: text.into(),
            })
            .collect();
        Catalog::new(sources).map(Self::with_catalog)
    }

    pub fn from_dir(path: impl AsRef<Path>) -> Result<Self, I18nError> {
        Catalog::new(directory_sources(path.as_ref())?).map(Self::with_catalog)
    }

    #[must_use]
    pub fn default_locale(self, locale: impl AsRef<str>) -> Self {
        let locale = locale.as_ref();
        let Some(index) = self.catalog.find(locale) else {
            tracing::warn!(
                locale,
                kept = self.catalog.tag(self.default),
                "default locale is not in the catalog"
            );
            return self;
        };
        self.with_default(index)
    }

    pub fn try_default_locale(self, locale: impl AsRef<str>) -> Result<Self, I18nError> {
        let index = self.locale_index(locale.as_ref())?;
        Ok(self.with_default(index))
    }

    fn with_default(mut self, index: usize) -> Self {
        self.default = index;
        self.current = index;
        self
    }

    fn locale_index(&self, locale: &str) -> Result<usize, I18nError> {
        self.catalog
            .find(locale)
            .ok_or_else(|| I18nError::UnknownLocale {
                locale: locale.to_owned(),
            })
    }

    #[must_use]
    pub fn locale_with(
        mut self,
        select: impl Fn(&Update) -> Option<String> + Send + Sync + 'static,
    ) -> Self {
        self.selector = Some(Arc::new(select));
        self
    }

    pub fn locale(&self) -> &str {
        self.catalog.tag(self.current)
    }

    pub fn locales(&self) -> impl Iterator<Item = &str> {
        (0..self.catalog.len()).map(|index| self.catalog.tag(index))
    }

    #[must_use]
    pub fn with_locale(&self, locale: &str) -> Self {
        self.switched_to(self.catalog.find(locale).unwrap_or(self.default))
    }

    pub fn try_with_locale(&self, locale: impl AsRef<str>) -> Result<Self, I18nError> {
        let index = self.locale_index(locale.as_ref())?;
        Ok(self.switched_to(index))
    }

    fn switched_to(&self, index: usize) -> Self {
        let mut chosen = self.clone();
        chosen.current = index;
        chosen
    }

    pub fn message(&self, key: &str, arguments: &[(&str, Argument)]) -> String {
        self.catalog
            .format(self.current, key, arguments)
            .or_else(|| self.catalog.format(self.default, key, arguments))
            .unwrap_or_else(|| {
                tracing::warn!(key, locale = self.locale(), "fluent message is missing");
                key.to_owned()
            })
    }

    pub fn command_sets<C: BotCommands>(&self) -> Vec<CommandSet> {
        let commands = C::commands();
        let mut sets = vec![CommandSet::new(self.localized(self.default, &commands))];
        let mut languages = BTreeSet::new();
        for index in 0..self.catalog.len() {
            let language = self.catalog.language(index);
            if languages.insert(language) {
                sets.push(
                    CommandSet::new(self.localized(index, &commands)).language_code(language),
                );
            }
        }
        sets
    }

    fn localized(&self, index: usize, commands: &[BotCommand]) -> Vec<BotCommand> {
        commands
            .iter()
            .map(|command| {
                let key = format!("{COMMAND_PREFIX}{}", command.command);
                let description = self
                    .catalog
                    .format(index, &key, &[])
                    .unwrap_or_else(|| command.description.clone());
                BotCommand::new(command.command.clone(), description)
            })
            .collect()
    }

    #[cfg(feature = "fsm")]
    #[must_use]
    pub fn locale_storage(mut self, storage: impl paperplane_fsm::Storage + 'static) -> Self {
        self.stored = Some(crate::stored::StoredLocale::new(storage));
        self
    }

    #[cfg(feature = "fsm")]
    pub async fn set_locale(&mut self, locale: &str) -> Result<(), I18nError> {
        let stored = self.stored.as_ref().ok_or(I18nError::NoLocaleStorage)?;
        let index = self.locale_index(locale)?;
        stored.save(self.catalog.tag(index)).await?;
        self.current = index;
        Ok(())
    }

    #[cfg(feature = "fsm")]
    async fn remembered(
        &mut self,
        bot: paperplane_types::UserId,
        user: Option<&User>,
    ) -> Result<Option<String>, I18nError> {
        let (Some(stored), Some(user)) = (&self.stored, user) else {
            return Ok(None);
        };
        let owned = stored.owned_by(bot, user.id);
        let locale = owned.load().await?;
        self.stored = Some(owned);
        Ok(locale)
    }

    fn chosen_for(&self, update: &Update, user: Option<&User>, remembered: Option<&str>) -> usize {
        let selected = self
            .selector
            .as_ref()
            .and_then(|select| select(update))
            .and_then(|locale| self.catalog.find(&locale));
        selected
            .or_else(|| remembered.and_then(|locale| self.catalog.find(locale)))
            .or_else(|| {
                user.and_then(|user| user.language_code.as_deref())
                    .and_then(|code| self.catalog.find(code))
            })
            .unwrap_or(self.default)
    }
}

impl Extension for I18n {
    fn register(self, router: Router, data: &mut Extensions) -> Router {
        data.insert(self);
        router
    }
}

impl FromContext for I18n {
    async fn from_context(context: &Context) -> Result<Self, Rejection> {
        let registered = context
            .extensions()
            .get::<Self>()
            .ok_or(Rejection::MissingExtension { extension: "I18n" })?;
        let user = Option::<User>::from_context(context).await?;
        let mut chosen = registered.clone();
        #[cfg(feature = "fsm")]
        let remembered = chosen
            .remembered(context.bot().id(), user.as_ref())
            .await
            .map_err(|source| Rejection::Invalid {
                extractor: "I18n",
                source: Box::new(source),
            })?;
        #[cfg(not(feature = "fsm"))]
        let remembered: Option<String> = None;
        chosen.current =
            registered.chosen_for(context.update(), user.as_ref(), remembered.as_deref());
        Ok(chosen)
    }
}
