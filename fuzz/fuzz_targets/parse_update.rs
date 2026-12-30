#![no_main]

use libfuzzer_sys::fuzz_target;
use paperplane_types::Update;

fuzz_target!(|data: &[u8]| {
    if let Ok(update) = serde_json::from_slice::<Update>(data) {
        let encoded = serde_json::to_vec(&update)
            .expect("an Update deserialized from JSON must serialize to JSON");
        let reparsed: Update = serde_json::from_slice(&encoded)
            .expect("serialized Update JSON must deserialize again");
        assert_eq!(update, reparsed);
    }
});
