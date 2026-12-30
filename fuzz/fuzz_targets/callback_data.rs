#![no_main]

use arbitrary::Unstructured;
use libfuzzer_sys::fuzz_target;
use paperplane_fuzz::{Cart, cart, word};
use paperplane_types::{CallbackData as _, CallbackDataReader};

const SEPARATORS: [&str; 5] = [":", "|", "::", ";", "я"];

fuzz_target!(|data: &[u8]| {
    let mut source = Unstructured::new(data);
    let Ok(payload) = word(&mut source) else {
        return;
    };
    unpacking_round_trips(&payload);
    text_payloads_round_trip(&payload);
    if let Ok(value) = cart(&mut source) {
        packing_round_trips(value);
    }
    let _ = read_fields(&mut source, &payload);
});

fn unpacking_round_trips(payload: &str) {
    let Ok(Some(value)) = Cart::unpack(payload) else {
        return;
    };
    let packed = value.pack().unwrap_or_else(|error| {
        panic!("callback data unpacked from {payload:?} must pack again: {error}")
    });
    assert_eq!(
        Cart::unpack(&packed).ok(),
        Some(Some(value)),
        "packing and unpacking callback data must be inverse: {packed:?}"
    );
}

fn packing_round_trips(value: Cart) {
    let Ok(packed) = value.pack() else {
        return;
    };
    assert_eq!(
        Cart::unpack(&packed).ok(),
        Some(Some(value)),
        "packed callback data must unpack into the same value: {packed:?}"
    );
}

fn text_payloads_round_trip(payload: &str) {
    let unpacked = String::unpack(payload).ok().flatten();
    let packed = String::from(payload).pack().ok();
    assert_eq!(
        unpacked.as_deref(),
        packed.as_deref(),
        "text callback data must pack and unpack under the same limit"
    );
    if let Some(unpacked) = unpacked {
        assert_eq!(
            unpacked, payload,
            "text callback data must survive unpacking unchanged"
        );
    }
}

fn read_fields(source: &mut Unstructured<'_>, payload: &str) -> arbitrary::Result<()> {
    let prefix = word(source)?;
    let separator = *source.choose(&SEPARATORS)?;
    let Ok(Some(mut reader)) = CallbackDataReader::new(payload, &prefix, separator) else {
        return Ok(());
    };
    assert!(
        payload == prefix || payload.starts_with(&format!("{prefix}{separator}")),
        "a reader must only accept data that starts with its own prefix: {payload:?}"
    );
    for _ in 0..source.int_in_range(0..=4)? {
        if reader.parse::<i64>("field").is_err() {
            return Ok(());
        }
    }
    let _ = reader.finish();
    Ok(())
}
