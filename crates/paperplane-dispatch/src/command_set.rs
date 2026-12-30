use paperplane_types::{BotCommand, BotCommandScope};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct CommandSet {
    pub commands: Vec<BotCommand>,
    pub scope: Option<BotCommandScope>,
    pub language_code: Option<String>,
}

impl CommandSet {
    #[must_use]
    pub fn new(commands: impl IntoIterator<Item = BotCommand>) -> Self {
        Self {
            commands: commands.into_iter().collect(),
            scope: None,
            language_code: None,
        }
    }

    #[must_use]
    pub fn scope(mut self, scope: impl Into<BotCommandScope>) -> Self {
        self.scope = Some(scope.into());
        self
    }

    #[must_use]
    pub fn language_code(mut self, language_code: impl Into<String>) -> Self {
        self.language_code = Some(language_code.into());
        self
    }

    pub fn help_text(&self) -> String {
        self.commands
            .iter()
            .map(|command| format!("/{} — {}", command.command, command.description))
            .collect::<Vec<_>>()
            .join("\n")
    }
}
