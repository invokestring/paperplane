# About the recipes

A recipe is a small, finished piece of a bot: one file, one task, a `router()` on
the way out. Every recipe lives in `examples/recipes/` as a module of a single
example target named `recipes`, compiles with the rest of the code and is covered
by tests built on `paperplane-test`. If a recipe is in the book, it works against
the current version of the framework: the pages include whole files instead of
retelling them.

You do not have to adopt a recipe as a whole — copy the handlers you need. Every
module is laid out the same way:

- `pub(crate) fn router() -> Router` — the routes of the recipe;
- handlers are plain `async fn` with arguments in any order
  (see [Extractors and data](../concepts/extractors.md));
- shared dependencies arrive through `Data<T>`, state through `Fsm`.

## Running it

```sh
cargo test -p paperplane-tg --all-features --example recipes
cargo run -p paperplane-tg --example recipes
```

The tests never talk to Telegram: the dispatcher runs on top of `FakeTelegram`
from the test kit, and the assertions look at real Bot API requests — text,
keyboards, parameters. See the [Testing](../testing.md) chapter for details.

`cargo run` builds one dispatcher out of every recipe at once, which is handy for
poking at the behaviour by hand; in production take only the routes you need. The
commands of the recipes are chosen so that they do not clash with each other.

## Contents

| Page | What it covers |
| --- | --- |
| [Keyboards and buttons](keyboards.md) | reply and inline keyboards, pagination, typed callback data, alerts |
| [Commands and routing](commands.md) | command arguments, deep links, regular expressions, chat type, permissions, passing an update on |
| [Text and formatting](text.md) | `text!`, long messages, HTML and MarkdownV2 of incoming text, message links |
| [Files and albums](media.md) | three file sources, sending and receiving an album, downloading a document |
| [Working with messages](messages.md) | editing, deleting, pinning, forwarding and copying, mentions |
| [Chat members](members.md) | welcoming new members, the bot added to a chat, join requests |
| [Reactions, polls, inline](interactions.md) | reactions and their counters, polls, inline mode, dice |
| [Asking the user for data](sharing.md) | buttons that request a location and a phone number |
| [State and forms](state.md) | validating a form step, cancelling from any state |
| [Bot infrastructure](infrastructure.md) | shared data, middleware, chat actions, delivery errors, replying inside the webhook |
