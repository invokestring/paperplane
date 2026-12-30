/// A placeholder, currently holds no information. Use [BotFather](https://t.me/botfather) to set up your game.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#callbackgame)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct CallbackGame {}
impl CallbackGame {
    /// A placeholder, currently holds no information. Use [BotFather](https://t.me/botfather) to set up your game.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#callbackgame)
    #[must_use]
    pub fn new() -> Self {
        Self {}
    }
}
impl Default for CallbackGame {
    fn default() -> Self {
        Self::new()
    }
}
/// This object represents a game. Use `BotFather` to create and edit games; their short names will act as unique identifiers.
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#game)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct Game {
    /// Title of the game
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#game)
    pub title: String,
    /// Description of the game
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#game)
    pub description: String,
    /// Photo that will be displayed in the game message in chats
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#game)
    #[serde(default)]
    pub photo: Vec<crate::PhotoSize>,
    /// _Optional_. Brief description of the game or high scores included in the game message. Can be automatically edited to include current high scores for the game when the bot calls [setGameScore](https://core.telegram.org/bots/api#setgamescore), or manually edited using [editMessageText](https://core.telegram.org/bots/api#editmessagetext). 0-4096 characters.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#game)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// _Optional_. Special entities that appear in _text_, such as usernames, `URLs`, bot commands, etc.
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#game)
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub text_entities: Vec<crate::MessageEntity>,
    /// _Optional_. Animation that will be displayed in the game message in chats. Upload via [BotFather](https://t.me/botfather).
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#game)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<crate::Animation>,
}
/// This object represents one row of the high scores table for a game.
///
/// And that's about all we've got for now.
/// If you've got any questions, please check out our [**Bot FAQ »**](https://core.telegram.org/bots/faq)
///
/// [Telegram Bot API](https://core.telegram.org/bots/api#gamehighscore)
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub struct GameHighScore {
    /// Position in high score table for the game
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#gamehighscore)
    pub position: i64,
    /// User
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#gamehighscore)
    pub user: crate::User,
    /// Score
    ///
    /// [Telegram Bot API](https://core.telegram.org/bots/api#gamehighscore)
    pub score: i64,
}
