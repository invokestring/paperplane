use paperplane_client::Bot;
use paperplane_dispatch::filters::{any, regex};
use paperplane_dispatch::{
    Captures, Context, Data, Filter, FilterOutcome, FromContext, Handler, HandlerResult, Rejection,
};
use paperplane_test::MockTransport;
use paperplane_types::{Message, UpdateKind};
use serde_json::json;

fn context(text: Option<&str>, caption: Option<&str>) -> Context {
    let mut value = json!({"message_id":1,"date":1,"chat":{"id":7,"type":"private"}});
    if let Some(text) = text {
        value["text"] = text.into();
    }
    if let Some(caption) = caption {
        value["caption"] = caption.into();
    }
    let bot =
        Bot::with_transport("42:regex-secret".parse().unwrap(), MockTransport::new([])).build();
    Context::new(
        bot,
        serde_json::from_value(json!({"update_id":1,"message":value})).unwrap(),
    )
}

fn message(context: &Context) -> &Message {
    let UpdateKind::Message(event) = &context.update().kind else {
        panic!("expected message")
    };
    event
}

async fn captures(filter: impl Filter<Message>, context: &Context) -> Captures {
    let FilterOutcome::Matched(data) = filter.check(message(context), context).await.unwrap()
    else {
        panic!("expected a match")
    };
    data.get::<Captures>().unwrap().clone()
}

#[test]
fn invalid_patterns_return_a_compile_error_before_filtering() {
    let error = regex("(").unwrap_err();
    assert!(error.to_string().contains("unclosed group"));
}

#[tokio::test]
async fn captures_keep_numbered_named_unmatched_and_unicode_groups_after_the_input_drops() {
    let context = context(Some("prefix: Анна 🦀 42 suffix"), None);
    let filter =
        regex(r"(?P<name>Анна) (?P<emoji>🦀) (?P<number>\d+)(?: (?P<optional>absent))?").unwrap();
    let captures = captures(filter, &context).await;
    drop(context);
    assert_eq!(captures.len(), 5);
    assert!(!captures.is_empty());
    assert_eq!(captures.get(0), Some("Анна 🦀 42"));
    assert_eq!(captures.get(1), Some("Анна"));
    assert_eq!(captures.get(2), Some("🦀"));
    assert_eq!(captures.get(3), Some("42"));
    assert_eq!(captures.get(4), None);
    assert_eq!(captures.get(5), None);
    assert_eq!(captures.get(usize::MAX), None);
    assert_eq!(captures.name("name"), Some("Анна"));
    assert_eq!(captures.name("emoji"), Some("🦀"));
    assert_eq!(captures.name("optional"), None);
    assert_eq!(captures.name("absent"), None);
    assert_eq!(captures.clone(), captures);
}

#[tokio::test]
async fn regex_rejects_missing_text_and_captions_without_modifying_extensions() {
    let filter = regex("needle").unwrap();
    for (text, caption) in [
        (None, None),
        (None, Some("needle")),
        (Some("other"), Some("needle")),
    ] {
        let context = context(text, caption);
        assert!(matches!(
            filter.check(message(&context), &context).await.unwrap(),
            FilterOutcome::Rejected
        ));
        assert!(context.extensions().is_empty());
    }
}

#[tokio::test]
async fn empty_matches_are_present_and_inline_flags_control_matching() {
    let empty = context(Some(""), None);
    let capture = captures(regex("").unwrap(), &empty).await;
    assert_eq!(capture.len(), 1);
    assert!(!capture.is_empty());
    assert_eq!(capture.get(0), Some(""));
    let context = context(Some("x RUST y"), None);
    assert!(matches!(
        regex("rust")
            .unwrap()
            .check(message(&context), &context)
            .await
            .unwrap(),
        FilterOutcome::Rejected
    ));
    assert_eq!(
        captures(regex("(?i)rust").unwrap(), &context).await.get(0),
        Some("RUST")
    );
}

#[tokio::test]
async fn matched_captures_are_extracted_by_a_real_handler() {
    let mut context = context(Some("order:42"), None);
    let filter = regex(r"order:(?P<id>\d+)").unwrap();
    let outcome = filter.check(message(&context), &context).await.unwrap();
    let FilterOutcome::Matched(data) = outcome else {
        panic!("expected match")
    };
    assert!(context.extensions().is_empty());
    context.extensions_mut().extend(data);
    let handler = (|captures: Captures, shared: Data<Captures>| async move {
        assert_eq!(captures.name("id"), Some("42"));
        assert_eq!(shared.get(0), Some("order:42"));
        Ok(()) as HandlerResult
    })
    .erase();
    handler.call(context).await.unwrap();
}

#[tokio::test]
async fn capture_extraction_reports_absence_and_option_preserves_it() {
    let context = context(Some("text"), None);
    assert!(matches!(
        Captures::from_context(&context).await,
        Err(Rejection::MissingField {
            field: "regex captures"
        })
    ));
    assert_eq!(
        Option::<Captures>::from_context(&context).await.unwrap(),
        None
    );
    let wrapped = Result::<Captures, Rejection>::from_context(&context)
        .await
        .unwrap();
    assert!(matches!(
        wrapped,
        Err(Rejection::MissingField {
            field: "regex captures"
        })
    ));
}

#[tokio::test]
async fn composed_regex_filters_keep_only_successful_branch_captures() {
    let context = context(Some("left:1 right:2"), None);
    let both = regex(r"left:(\d+)").unwrap() & regex(r"right:(\d+)").unwrap();
    assert_eq!(captures(both, &context).await.get(1), Some("2"));
    let fallback = (regex(r"left:(\d+)").unwrap() & regex("missing").unwrap()) | any();
    let FilterOutcome::Matched(data) = fallback.check(message(&context), &context).await.unwrap()
    else {
        panic!("expected fallback")
    };
    assert!(data.is_empty());
    assert!(context.extensions().is_empty());
    let negated = !regex("missing").unwrap();
    let FilterOutcome::Matched(data) = negated.check(message(&context), &context).await.unwrap()
    else {
        panic!("expected negation")
    };
    assert!(data.is_empty());
}

#[tokio::test]
async fn concurrent_checks_of_one_filter_keep_captures_separate() {
    let filter = regex(r"(?P<value>\d+)").unwrap();
    let first = context(Some("11"), None);
    let second = context(Some("22"), None);
    let (left, right) = tokio::join!(
        filter.check(message(&first), &first),
        filter.check(message(&second), &second)
    );
    let FilterOutcome::Matched(left) = left.unwrap() else {
        panic!("expected first match")
    };
    let FilterOutcome::Matched(right) = right.unwrap() else {
        panic!("expected second match")
    };
    assert_eq!(left.get::<Captures>().unwrap().name("value"), Some("11"));
    assert_eq!(right.get::<Captures>().unwrap().name("value"), Some("22"));
}
