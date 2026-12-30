use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::Result;

const SPEC_URL: &str = "https://core.telegram.org/bots/api";
const VERSION_MARKER: &str = "<strong>Bot API ";

pub fn fetch(root: &Path) -> Result<()> {
    let html = ureq::get(SPEC_URL).call()?.body_mut().read_to_string()?;
    let version =
        extract_version(&html).ok_or("downloaded page does not announce a Bot API version")?;
    let path = snapshot_path(root);
    fs::write(&path, &html).map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    writeln!(
        io::stdout(),
        "saved Bot API {version} to {}",
        path.display()
    )?;
    Ok(())
}

pub fn print_version(root: &Path) -> Result<()> {
    let path = snapshot_path(root);
    let html = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let version = extract_version(&html).ok_or("snapshot does not announce a Bot API version")?;
    writeln!(io::stdout(), "{version}")?;
    Ok(())
}

fn snapshot_path(root: &Path) -> PathBuf {
    root.join("spec").join("bot-api.html")
}

pub(super) fn extract_version(html: &str) -> Option<&str> {
    let start = html.find(VERSION_MARKER)? + VERSION_MARKER.len();
    let rest = &html[start..];
    let version = &rest[..rest.find('<')?];
    let well_formed = version
        .split('.')
        .all(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()));
    well_formed.then_some(version)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_latest_version_from_recent_changes() {
        let html = "<h4>August 24, 2026</h4>\n<p><strong>Bot API 10.3</strong></p>\n<p><strong>Bot API 10.2</strong></p>";
        assert_eq!(extract_version(html), Some("10.3"));
    }

    #[test]
    fn rejects_malformed_versions() {
        assert_eq!(extract_version("<strong>Bot API </strong>"), None);
        assert_eq!(extract_version("<strong>Bot API 10.x</strong>"), None);
        assert_eq!(extract_version("<strong>Bot API 10..1</strong>"), None);
        assert_eq!(extract_version("no marker at all"), None);
    }
}
