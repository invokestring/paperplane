use paperplane_dispatch::{CommandArguments, CommandMatch, DeepLink, DeepLinkKind};

#[test]
fn a_command_match_starts_without_mention_and_without_arguments() {
    let command = CommandMatch::new('/', "remind");
    assert_eq!(command.prefix, '/');
    assert_eq!(command.name, "remind");
    assert_eq!(command.mention, None);
    assert_eq!(command.args, "");
    assert_eq!(command, CommandMatch::new('/', String::from("remind")));
}

#[test]
fn a_command_match_carries_the_mention_and_the_arguments_it_is_given() {
    let command = CommandMatch::new('!', "remind")
        .mention("paperplane_bot")
        .args("10 'buy milk'");
    assert_eq!(command.prefix, '!');
    assert_eq!(command.mention.as_deref(), Some("paperplane_bot"));
    let mut arguments = CommandArguments::new(&command);
    assert_eq!(arguments.parse::<u32>("minutes").unwrap(), 10);
    assert_eq!(arguments.parse::<String>("text").unwrap(), "buy milk");
    assert!(arguments.finish().is_ok());
}

#[test]
fn a_deep_link_is_built_from_its_kind_and_payload() {
    let link = DeepLink::new(DeepLinkKind::StartGroup, "ref_42");
    assert_eq!(link.kind, DeepLinkKind::StartGroup);
    assert_eq!(link.payload, "ref_42");
    assert_eq!(
        link,
        DeepLink::new(DeepLinkKind::StartGroup, String::from("ref_42"))
    );
    assert_ne!(link, DeepLink::new(DeepLinkKind::Start, "ref_42"));
}
