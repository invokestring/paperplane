#[derive(Clone, Copy, paperplane_macros::CallbackData)]
#[callback(prefix = "payload")]
union Payload { id: u32, value: u64 }

fn main() {}
