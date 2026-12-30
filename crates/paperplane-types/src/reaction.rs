use crate::{ReactionType, ReactionTypeEmoji, ReactionTypeEmojiEmoji};

impl ReactionType {
    #[must_use]
    pub fn emoji(emoji: impl Into<ReactionTypeEmojiEmoji>) -> Self {
        ReactionTypeEmoji::new(emoji).into()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::ReactionType;

    #[test]
    fn emoji_builds_a_standard_emoji_reaction() {
        assert_eq!(
            serde_json::to_value(ReactionType::emoji("🔥")).unwrap(),
            json!({"type": "emoji", "emoji": "🔥"})
        );
    }
}
