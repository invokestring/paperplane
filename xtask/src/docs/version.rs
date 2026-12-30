use std::sync::LazyLock;

use regex::Regex;

pub const DOCUMENTS: [&str; 6] = [
    "README.md",
    "README.ru.md",
    "docs/book/ru/src/introduction.md",
    "docs/book/en/src/introduction.md",
    "site/index.html",
    "site/en/index.html",
];

static MENTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"Bot API (\d+\.\d+)").expect("the Bot API version pattern is a valid regex")
});

pub fn snapshot_version(snapshot: &str) -> Result<Option<String>, serde_json::Error> {
    let spec: serde_json::Value = serde_json::from_str(snapshot)?;
    Ok(spec["version"].as_str().map(str::to_owned))
}

pub fn problems(text: &str, version: &str) -> Vec<String> {
    let mentioned: Vec<&str> = MENTION
        .captures_iter(text)
        .filter_map(|captures| captures.get(1))
        .map(|found| found.as_str())
        .collect();
    if mentioned.is_empty() {
        return vec!["the document does not name the Bot API version".to_owned()];
    }
    mentioned
        .into_iter()
        .filter(|found| *found != version)
        .map(|found| format!("names Bot API {found}, the specification snapshot is {version}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_is_read_from_the_specification_snapshot() {
        let version = snapshot_version(r#"{"version": "10.3", "types": []}"#).unwrap();
        assert_eq!(version.as_deref(), Some("10.3"));
        assert_eq!(snapshot_version(r#"{"types": []}"#).unwrap(), None);
        assert!(snapshot_version("not json").is_err());
    }

    #[test]
    fn every_mention_must_match_the_snapshot_version() {
        assert_eq!(
            problems("Supports Bot API 10.3. Badge: Bot API 10.3", "10.3"),
            Vec::<String>::new()
        );
        assert_eq!(
            problems("Bot API 10.3 here, Bot API 9.4 there", "10.3"),
            ["names Bot API 9.4, the specification snapshot is 10.3"]
        );
        assert_eq!(
            problems("no version at all", "10.3"),
            ["the document does not name the Bot API version"]
        );
    }
}
