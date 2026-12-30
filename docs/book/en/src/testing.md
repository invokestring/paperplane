# Testing

A bot can be checked as a whole without going to the network and without a token. The
`paperplane-test` crate provides a fake Telegram, update factories and dialogs:
handlers, filters, middleware and state work exactly as in production, while the
requests stay inside the process.

It is added as a dev-dependency:

```toml
[dev-dependencies]
paperplane-test = "1.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

The `dispatch` feature (`TestBot` itself) and `fsm` (the default state storage) are
enabled by default; without them the fake Telegram, the mocks and the factories for
client tests remain.

## TestBot

`TestBot::new(router)` builds a dispatcher on top of the fake Telegram:

```rust
{{#include ../../../../examples/01_echo.rs:94:105}}
```

- `paperplane_test::prelude::*` brings in `TestBot`, `Dialog`, `FakeTelegram`, `fake`,
  the journal and the mocks.
- `data` and `extension` mirror the `Dispatcher` methods of the same name.
  `TestBot::from_dispatcher(dispatcher)` takes a ready dispatcher with nothing added —
  that is how a bot is tested together with its own extensions.
- The context already holds the bot itself (`@test_bot`, id 42) and, with the `fsm`
  feature, an `FsmExtension` over `MemoryStorage`. Your own extension replaces it.
- `bot()` is a client without retries, `journal()` is a strict journal of every
  request, `telegram()` is the fake itself, and `feed(update)` feeds a single update.

## The dialog

A dialog is a chat as the user sees it. `private_chat(user)` opens a private chat,
`group(user)` a supergroup, `channel()` a channel, and `with_user(user)` gives a
second participant of the same chat.

```rust
{{#include ../../../../examples/11_testing.rs:145:164}}
```

What the user can do:

| Action | What it sends |
| --- | --- |
| `send("text")` | A message; a command also gets a `bot_command` entity |
| `send_photo()` | A photo |
| `send_message(fake::message()...)` | Any message from a factory; a `channel_post` in a channel |
| `send_photos(n)`, `send_album(parts)` | An album: the parts share a `media_group_id` |
| `click("Coffee")` | A `callback_query` for the button with that text |

`click` looks for an inline button in the latest message of the chat that has one. A
button without `callback_data` and a missing button both panic, with the list of
visible buttons. A handler error panics too, with the cause chain; the regular routing
outcome is returned as a `RouteOutcome` value.

Assertions look at the requests the bot made after the last action and take the first
unmarked matching one:

| Assertion | What it looks for |
| --- | --- |
| `expect_message()` | A new message in this chat: any `send*`, a copy or a forward |
| `expect_edit()` | `editMessage*` |
| `expect_callback_answer()` | The answer to the last click |
| `expect::<M>()` | Method `M` with a typed payload |
| `expect_no_more_requests()` | Fails if unmarked requests are left |

A message is checked with `text` (the whole text or caption), `text_contains`,
`replies_to_last` and `button`; a callback answer with `text`, `without_text` and
`alert`. The order between different kinds of requests does not matter.

A button press and a message edit are checked the same way:

```rust
{{#include ../../../../examples/11_testing.rs:166:175}}
```

## Scripting the fake Telegram

`FakeTelegram` answers send methods with a `Message` assembled from the request
parameters: text and entities, caption, attachment, inline keyboard,
`reply_to_message`. Message ids are sequential within each chat. `editMessage*` edits
the stored message and can answer with the real Telegram errors `message to edit not
found` and `message is not modified`. For the remaining methods there is no built-in
answer: the fake replies with a 501 error naming the method.

The answer you need is queued by `telegram.script(response)`: a `MockResponse`
replaces the built-in answer of its method once. That is how `getChat`, `getFile`,
download bytes and errors are set up — including to verify the error path:

```rust
{{#include ../../../../examples/06_settings.rs:269:298}}
```

Here `MockResponse::error::<SendMessage>(403, ...)` makes Telegram refuse, and the
test checks that the `BotBlocked` error handler marked the user.

## Time

Tests involving albums, throttling and timeouts are written on a paused tokio clock:
`#[tokio::test(start_paused = true)]`. Waiting then takes no real time.

```rust
{{#include ../../../../examples/07_albums.rs:122:138}}
```

The album parts are fed at the same time and are collected into a single `MediaGroup`
event after the assembly pause — which passes instantly on a paused clock.

- `bot.advance(duration)` moves the clock forward by `duration` plus one timer tick
  and returns once everything scheduled for that interval has run: delayed reminders,
  background tasks, periodic work.
- `telegram.set_latency(duration)` sets the fake's response delay — that is how the
  request timeout and `handler_timeout` are verified.
- `TestBot::configure_bot(|bot| bot.throttle(..).timeout(..).defaults(..))` configures
  the client with the same methods `BotBuilder` has.

## Transcript and snapshots

`bot.transcript()` returns the whole conversation as text: updates and bot requests in
the order they appeared. It is convenient to pin down with an `insta` snapshot:

```rust
{{#include ../../../../examples/11_testing.rs:177:202}}
```

`→` is an update: the sender, attachments in brackets, the text or the caption; a
click shows the button text. `←` is a bot request: the method, the chat if it differs
from the chat of the last update, the message `#id`, `↩ #id` for a reply,
`(parse_mode)`, the remaining parameters as one line of JSON and, after the colon, the
text. Multi-line text continues on `  | ` lines, inline button rows are indented and
reply keyboard rows are marked with `⌨`. Button `callback_data` and callback query ids
do not reach the transcript.

The snapshot can live in the test itself (`@r"..."`, as here) or in a separate file:
`insta::assert_snapshot!(bot.transcript())` without the second argument writes a
`.snap` into the `snapshots/` directory next to the test. `cargo insta` is the
convenient way to update snapshots.

## Client tests without a dispatcher

If the code under test only calls methods, no dispatcher is needed: a bot on top of
the fake and the typed journal are enough.

```rust
{{#include ../../../../examples/14_client_only.rs:38:65}}
```

`journal.expect::<SendMessage>()` asserts that the next request is exactly that method
and returns its payload after defaults have been applied and files prepared.
`try_expect` returns the assertion error while keeping the position, and `snapshot`
gives the whole history.

When a strict script of answers is needed, use `MockTransport::new` instead of the
fake: it takes a sequence of `MockResponse` values, checks the order of methods
strictly, and `assert_finished()` requires that every prepared answer was used.
`MockResponse::ok::<M>` encodes a typed result, `json::<M>` sets the HTTP status and
the JSON envelope, `error::<M>` a Bot API error, `failure::<M>` a transport failure,
and `download` the download bytes.

## How to run it

The repository's examples are verified without a token and without the network:

```sh
cargo test -p paperplane-tg --examples
```

Your own tests run with a plain `cargo test`. Every example carries a `tests` module
next to the code (updates through `Dispatcher::feed` and `MockTransport`) and a
`dialogs` module (the same scenarios on `TestBot`), so any example works as a
template.
