#![no_main]

use libfuzzer_sys::fuzz_target;
use paperplane_fuzz::word;
use paperplane_utils::deep_link;

const ENCODED_START_PAYLOAD_BYTES: usize = 48;

fuzz_target!(|data: &[u8]| {
    let mut source = arbitrary::Unstructured::new(data);
    let Ok(username) = word(&mut source) else {
        return;
    };
    let Ok(payload) = word(&mut source) else {
        return;
    };
    let name = username.strip_prefix('@').unwrap_or(&username);
    for link in [
        deep_link::start(&username, &payload),
        deep_link::startgroup(&username, &payload),
        deep_link::startapp(&username, &payload),
    ] {
        let Ok(link) = link else {
            continue;
        };
        assert!(
            link.starts_with(&format!("https://t.me/{name}")),
            "a deep link must address the requested bot: {link:?}"
        );
        assert!(
            payload.is_empty() || link.ends_with(&payload),
            "a deep link must carry the whole payload: {link:?}"
        );
    }
    let _ = deep_link::decode_payload(&payload);
    let Ok(bytes) = source.arbitrary::<Vec<u8>>() else {
        return;
    };
    let encoded = deep_link::encode_payload(&bytes);
    assert_eq!(
        deep_link::decode_payload(&encoded).ok().as_ref(),
        Some(&bytes),
        "encoding and decoding a payload must be inverse: {encoded:?}"
    );
    if bytes.len() <= ENCODED_START_PAYLOAD_BYTES {
        deep_link::start("fuzzbot", &encoded).unwrap_or_else(|error| {
            panic!("an encoded payload of at most 48 bytes fits a start link: {error}")
        });
    }
});
