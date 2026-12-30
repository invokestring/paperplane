use scraper::{ElementRef, Node};

pub(super) fn render(element: ElementRef<'_>) -> String {
    let contents = children(element);
    let trimmed = contents.trim();
    match element.value().name() {
        "em" | "i" => format!("_{trimmed}_"),
        "strong" | "b" => format!("**{trimmed}**"),
        "a" => link(element, trimmed),
        "code" => inline_code(trimmed),
        "pre" => format!("```\n{trimmed}\n```"),
        "br" => "  \n".into(),
        "img" => element.attr("alt").unwrap_or_default().to_owned(),
        "li" => format!("- {trimmed}\n"),
        "blockquote" => trimmed
            .lines()
            .map(|line| format!("> {line}"))
            .collect::<Vec<_>>()
            .join("\n"),
        _ => contents,
    }
}

fn children(element: ElementRef<'_>) -> String {
    let mut output = String::new();
    for child in element.children() {
        match child.value() {
            Node::Text(text) => {
                let mut whitespace = false;
                for character in text.chars() {
                    if character.is_whitespace() {
                        if !whitespace {
                            output.push(' ');
                        }
                        whitespace = true;
                    } else {
                        output.push(character);
                        whitespace = false;
                    }
                }
            }
            Node::Element(_) => {
                if let Some(element) = ElementRef::wrap(child) {
                    output.push_str(&render(element));
                }
            }
            _ => {}
        }
    }
    output
}

fn link(element: ElementRef<'_>, text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let Some(href) = element.attr("href") else {
        return text.into();
    };
    let url = if href.starts_with('#') {
        format!("https://core.telegram.org/bots/api{href}")
    } else if href.starts_with('/') {
        format!("https://core.telegram.org{href}")
    } else {
        href.into()
    };
    format!("[{text}]({url})")
}

fn inline_code(text: &str) -> String {
    let longest = text
        .split(|character| character != '`')
        .map(str::len)
        .max()
        .unwrap_or(0);
    let fence = "`".repeat(longest + 1);
    if text.starts_with('`') || text.ends_with('`') {
        format!("{fence} {text} {fence}")
    } else {
        format!("{fence}{text}{fence}")
    }
}
