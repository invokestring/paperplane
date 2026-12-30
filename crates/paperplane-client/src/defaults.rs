use paperplane_types::{LinkPreviewOptions, ParseMode};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Defaults {
    pub parse_mode: Option<ParseMode>,
    pub link_preview_options: Option<LinkPreviewOptions>,
    pub protect_content: Option<bool>,
    pub allow_paid_broadcast: Option<bool>,
    pub disable_notification: Option<bool>,
}

impl Defaults {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    #[must_use]
    pub fn link_preview_options(mut self, value: impl Into<LinkPreviewOptions>) -> Self {
        self.link_preview_options = Some(value.into());
        self
    }

    #[must_use]
    pub fn link_preview(self, value: impl Into<LinkPreviewOptions>) -> Self {
        self.link_preview_options(value)
    }

    #[must_use]
    pub fn protect_content(mut self, value: impl Into<bool>) -> Self {
        self.protect_content = Some(value.into());
        self
    }

    #[must_use]
    pub fn allow_paid_broadcast(mut self, value: impl Into<bool>) -> Self {
        self.allow_paid_broadcast = Some(value.into());
        self
    }

    #[must_use]
    pub fn disable_notification(mut self, value: impl Into<bool>) -> Self {
        self.disable_notification = Some(value.into());
        self
    }
}

pub(crate) trait ApplyDefaults {
    fn apply_defaults(&mut self, defaults: &Defaults);
}

crate::visit::containers!(ApplyDefaults, apply_defaults, defaults: &Defaults);

include!("generated/defaults.rs");
