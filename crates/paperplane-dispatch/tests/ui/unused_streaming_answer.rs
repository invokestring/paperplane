#![deny(unused_must_use)]

use futures_util::stream::{self, Empty};
use paperplane_dispatch::{Ctx, StreamingAnswer};
use paperplane_types::Message;

fn prepared(message: &Ctx<Message>) -> StreamingAnswer<Empty<String>> {
    message.answer_streaming(stream::empty())
}

fn forgotten_shortcut(message: &Ctx<Message>) {
    message.answer_streaming(stream::empty::<String>());
}

fn forgotten_answer(message: &Ctx<Message>) {
    prepared(message);
}

fn main() {}
