use xtask::spec::analyze::analyze_methods;
use xtask::spec::ir::{MethodDef, Spec, TypeDef, TypeExpr, TypeKind};
use xtask::spec::parse::parse;

fn method_spec(descriptions: &[(&str, &str)]) -> Spec {
    Spec {
        version: "10.3".into(),
        release_date: "2026-08-24".into(),
        sections: vec![],
        types: [
            "Message",
            "User",
            "File",
            "MessageId",
            "GameHighScore",
            "ForumTopic",
        ]
        .map(|name| TypeDef {
            name: name.into(),
            section: "types".into(),
            description: String::new(),
            kind: TypeKind::Marker,
        })
        .into(),
        methods: descriptions
            .iter()
            .map(|(name, description)| MethodDef {
                name: (*name).into(),
                section: "methods".into(),
                description: (*description).into(),
                params: vec![],
                returns: None,
            })
            .collect(),
    }
}

#[test]
fn recognizes_result_phrases_without_confusing_other_mentions_with_results() {
    let cases = [
        (
            "Returns the sent Message.",
            TypeExpr::Named("Message".into()),
        ),
        ("On success, True is returned.", TypeExpr::True),
        ("Returns _True_ on success.", TypeExpr::True),
        (
            "Returns an Array of [GameHighScore](https://core.telegram.org/bots/api#gamehighscore) objects.",
            TypeExpr::Array(Box::new(TypeExpr::Named("GameHighScore".into()))),
        ),
        (
            "On success, an Array of Message objects that were sent is returned.",
            TypeExpr::Array(Box::new(TypeExpr::Named("Message".into()))),
        ),
        (
            "On success, an Array of MessageId of the sent messages is returned.",
            TypeExpr::Array(Box::new(TypeExpr::Named("MessageId".into()))),
        ),
        (
            "On success, returns a File object.",
            TypeExpr::Named("File".into()),
        ),
        (
            "Returns basic information about the bot in form of a User object.",
            TypeExpr::Named("User".into()),
        ),
        (
            "Returns information about the bot in the form of a [User](https://core.telegram.org/bots/api#user) object.",
            TypeExpr::Named("User".into()),
        ),
        (
            "Returns information about the created topic as a ForumTopic object.",
            TypeExpr::Named("ForumTopic".into()),
        ),
        (
            "Returns the new invite link as String on success.",
            TypeExpr::String,
        ),
        ("Returns Integer on success.", TypeExpr::Integer),
        (
            "Use a Message to look up a User. Returns True on success.",
            TypeExpr::True,
        ),
        (
            "Returns the uploaded File on success.",
            TypeExpr::Named("File".into()),
        ),
    ];
    for (description, expected) in cases {
        let mut spec = method_spec(&[("method", description)]);
        analyze_methods(&mut spec).unwrap();
        assert_eq!(
            spec.methods[0].returns.as_ref(),
            Some(&expected),
            "{description}"
        );
    }
}

#[test]
fn combines_explicit_conditional_results_in_description_order() {
    let mut spec = method_spec(&[(
        "editMessageText",
        "On success, if the message is not an inline message, the edited Message is returned, otherwise True is returned. Returns an error on failure.",
    )]);
    analyze_methods(&mut spec).unwrap();
    assert_eq!(
        spec.methods[0].returns,
        Some(TypeExpr::OneOf(vec![
            TypeExpr::Named("Message".into()),
            TypeExpr::True
        ]))
    );
}

#[test]
fn recognizes_direct_result_alternatives_and_rejects_unrelated_multiple_results() {
    let mut spec = method_spec(&[("alternatives", "Returns Message or True on success.")]);
    analyze_methods(&mut spec).unwrap();
    assert_eq!(
        spec.methods[0].returns,
        Some(TypeExpr::OneOf(vec![
            TypeExpr::Named("Message".into()),
            TypeExpr::True
        ]))
    );
    let mut ambiguous = method_spec(&[(
        "ambiguous",
        "Use a photo or a video. Returns Message. Returns User.",
    )]);
    assert!(analyze_methods(&mut ambiguous).is_err());
}

#[test]
fn lists_every_unresolved_method_and_leaves_the_specification_unchanged() {
    let mut spec = method_spec(&[
        ("firstUnknown", "Returns an UnknownObject object."),
        ("known", "Returns True."),
        ("secondUnknown", "The result is undocumented."),
    ]);
    let original = spec.clone();
    let error = analyze_methods(&mut spec).unwrap_err();
    assert!(error.to_string().contains("firstUnknown"));
    assert!(error.to_string().contains("UnknownObject"));
    assert!(error.to_string().contains("secondUnknown"));
    assert_eq!(spec, original);
}

#[test]
fn preserves_explicit_result_annotations_for_overrides() {
    let mut spec = method_spec(&[("nonstandard", "Unusual result description.")]);
    spec.methods[0].returns = Some(TypeExpr::Boolean);
    analyze_methods(&mut spec).unwrap();
    assert_eq!(spec.methods[0].returns, Some(TypeExpr::Boolean));
}

#[test]
fn resolves_every_snapshot_method_result() {
    let mut spec = parse(include_str!("../../spec/bot-api.html")).unwrap();
    analyze_methods(&mut spec).unwrap();
    assert!(spec.methods.iter().all(|method| method.returns.is_some()));
    for (name, expected) in [
        ("getMe", TypeExpr::Named("BotFullInfo".into())),
        (
            "getUpdates",
            TypeExpr::Array(Box::new(TypeExpr::Named("Update".into()))),
        ),
        (
            "editMessageText",
            TypeExpr::OneOf(vec![TypeExpr::Named("Message".into()), TypeExpr::True]),
        ),
        ("getChatMemberCount", TypeExpr::Integer),
        ("createInvoiceLink", TypeExpr::String),
    ] {
        assert_eq!(
            spec.methods
                .iter()
                .find(|method| method.name == name)
                .unwrap()
                .returns
                .as_ref(),
            Some(&expected),
            "{name}"
        );
    }
}
