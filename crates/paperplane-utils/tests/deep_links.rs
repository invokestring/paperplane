use paperplane_utils::deep_link::{self, DeepLinkError};
use proptest::prelude::*;

#[test]
fn links_carry_the_payload_in_the_parameter_named_after_their_kind() {
    assert_eq!(
        deep_link::start("paperplane_bot", "ref_42-A").unwrap(),
        "https://t.me/paperplane_bot?start=ref_42-A"
    );
    assert_eq!(
        deep_link::startgroup("@paperplane_bot", "team").unwrap(),
        "https://t.me/paperplane_bot?startgroup=team"
    );
    assert_eq!(
        deep_link::startapp("paperplane_bot", "order-7").unwrap(),
        "https://t.me/paperplane_bot?startapp=order-7"
    );
    assert_eq!(
        deep_link::start("paperplane_bot", "").unwrap(),
        "https://t.me/paperplane_bot"
    );
    assert_eq!(
        deep_link::startgroup("paperplane_bot", "").unwrap(),
        "https://t.me/paperplane_bot?startgroup"
    );
    assert_eq!(
        deep_link::startapp("paperplane_bot", String::new()).unwrap(),
        "https://t.me/paperplane_bot?startapp"
    );
}

#[test]
fn payloads_longer_than_the_telegram_limit_or_with_other_characters_are_errors() {
    let exact = "a".repeat(64);
    assert!(deep_link::start("bot", &exact).unwrap().ends_with(&exact));
    assert!(deep_link::startgroup("bot", &exact).is_ok());
    let links: [fn(String) -> Result<String, DeepLinkError>; 2] = [
        |payload| deep_link::start("bot", payload),
        |payload| deep_link::startgroup("bot", payload),
    ];
    for link in links {
        assert_eq!(
            link("a".repeat(65)),
            Err(DeepLinkError::PayloadTooLong {
                length: 65,
                limit: 64
            })
        );
    }
    assert!(deep_link::startapp("bot", "a".repeat(512)).is_ok());
    assert_eq!(
        deep_link::startapp("bot", "a".repeat(513)),
        Err(DeepLinkError::PayloadTooLong {
            length: 513,
            limit: 512
        })
    );
    for (payload, character) in [("a b", ' '), ("a=b", '='), ("приз", 'п'), ("a+b", '+')] {
        assert_eq!(
            deep_link::start("bot", payload),
            Err(DeepLinkError::InvalidPayloadCharacter { character })
        );
    }
}

#[test]
fn bot_usernames_are_checked_before_a_link_is_built() {
    for username in ["", "@", "my bot", "бот", "a/b", &"a".repeat(33)] {
        assert_eq!(
            deep_link::start(username, "x"),
            Err(DeepLinkError::InvalidUsername {
                username: username.trim_start_matches('@').to_owned()
            }),
            "{username}"
        );
    }
    assert!(deep_link::start("a".repeat(32), "x").is_ok());
}

#[test]
fn arbitrary_data_travels_as_unpadded_base64url() {
    let encoded = deep_link::encode_payload("заказ №7 😀");
    assert_eq!(encoded, "0LfQsNC60LDQtyDihJY3IPCfmIA");
    assert_eq!(
        deep_link::decode_payload(&encoded).unwrap(),
        "заказ №7 😀".as_bytes()
    );
    assert_eq!(deep_link::encode_payload([0xfb, 0xff, 0xfe]), "-__-");
    assert_eq!(
        deep_link::decode_payload("-__-").unwrap(),
        [0xfb, 0xff, 0xfe]
    );
    assert_eq!(deep_link::decode_payload("YQ==").unwrap(), b"a");
    assert_eq!(deep_link::decode_payload("YQ").unwrap(), b"a");
    assert_eq!(deep_link::decode_payload("").unwrap(), b"");
    assert_eq!(deep_link::decode_payload("YQ=").unwrap(), b"a");
    for invalid in ["a", "a+b/", "!!!!", "Y=Q="] {
        assert!(
            matches!(
                deep_link::decode_payload(invalid),
                Err(DeepLinkError::InvalidEncoding { .. })
            ),
            "{invalid}"
        );
    }
    let fits = deep_link::encode_payload([7_u8; 48]);
    assert_eq!(fits.len(), 64);
    assert!(deep_link::start("bot", &fits).is_ok());
    assert_eq!(
        deep_link::start("bot", deep_link::encode_payload([7_u8; 49])),
        Err(DeepLinkError::PayloadTooLong {
            length: 66,
            limit: 64
        })
    );
}

proptest! {
    #[test]
    fn encoded_data_is_always_a_valid_payload_and_decodes_back(
        data in prop::collection::vec(any::<u8>(), 0..300),
    ) {
        let encoded = deep_link::encode_payload(&data);
        prop_assert!(encoded
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '_' | '-')));
        prop_assert_eq!(deep_link::decode_payload(&encoded).unwrap(), data.clone());
        let link = deep_link::startapp("bot", &encoded);
        prop_assert_eq!(link.is_ok(), encoded.len() <= 512);
        prop_assert_eq!(deep_link::start("bot", &encoded).is_ok(), data.len() <= 48);
    }

    #[test]
    fn arbitrary_payload_text_never_panics(payload in any::<String>(), username in any::<String>()) {
        let link = deep_link::start(&username, &payload);
        if let Ok(link) = link {
            prop_assert!(link.starts_with("https://t.me/"));
            prop_assert!(link.is_ascii());
        }
        let _decoded = deep_link::decode_payload(&payload);
    }
}
