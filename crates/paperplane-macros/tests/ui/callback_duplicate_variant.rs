#[derive(Clone, paperplane_macros::CallbackData)]
#[callback(prefix = "payload")]
enum Payload {
    #[callback(rename = "same")]
    First,
    #[callback(rename = "same")]
    Second,
}

fn main() {}
