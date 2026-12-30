use crate::LinkPreviewOptions;

pub type LinkPreview = LinkPreviewOptions;

impl LinkPreviewOptions {
    #[must_use]
    pub fn disabled() -> Self {
        Self::new().is_disabled(true)
    }
}
