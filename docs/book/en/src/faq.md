# FAQ

Short answers to frequent questions. The details live in the matching chapters.

## Why is the crate called `paperplane-tg` but `paperplane` in code?

The crate is named `paperplane-tg` and the library inside it is `paperplane`. The
`Cargo.toml` says `paperplane-tg`, the code says `use paperplane::prelude::*;`.

## Are the crates on crates.io?

Yes. Use [paperplane-tg](https://crates.io/crates/paperplane-tg) for the bot
and [paperplane-test](https://crates.io/crates/paperplane-test) for tests.
See [Quick start](quick-start.md) for the dependency declarations.

## Which Rust version is required?

The MSRV is 1.94, edition 2024. An async runtime is required: paperplane is built on
tokio.

## Which features should I enable?

`reqwest`, `dispatch`, `macros`, `fsm` and `utils` are on by default, which is enough
for an ordinary bot. `webhook`, `throttle`, `metrics`, `i18n`, `redis`, `postgres`,
`chrono` and `time` are opt-in. The table is in the [introduction](introduction.md).

## How do I guess the name of a method the book does not mention?

The same as in the Telegram documentation, in snake_case: `sendMessage` →
`send_message`, `messageThreadId` → `message_thread_id`. The only exception is the
`type` field: it is called `kind` and serializes back to `type`.

## Do I need `parse_mode` and escaping?

No. `text![...]` assembles text with markup as entities, so `<`, `>` and `&` stay
ordinary characters. `parse_mode` remains an available parameter if existing templates
need it.

## Why is my handler never called?

In order:

1. The update kind. The router's `message` method sees only `message`; edits, channel
   posts and business messages go to their own methods.
2. Route order. The first matching filter takes the update and the rest are not
   called — a general `text()` above the commands will swallow them all:

```rust
{{#include ../../../../examples/05_formatting.rs:18:23}}
```

3. The router filter. If the filter on a parent router did not match, the whole
   subtree is skipped.
4. The bot's rights in Telegram: with privacy mode on, a bot does not see every
   message in a group, and Telegram sends the `message_reaction` and `chat_member`
   updates only to a bot that administers the chat.

## How do I find out whether the update arrived at all?

Attach `TracingMiddleware` to the root router: it opens an `update` span with the
`update_id`, the update kind, the chat, the user and the outcome. See
[Middleware](concepts/middleware.md).

## Do I have to list `allowed_updates`?

No. The dispatcher derives the list from the registered routes, and Telegram sends only
the update kinds that have handlers.

## How do I keep state across restarts?

`MemoryStorage` lives in process memory. For production there are `RedisStorage`
(feature `redis`), `PostgresStorage` (feature `postgres`) and file-backed `SqliteStorage`
(feature `sqlite`), attached through the same
`FsmExtension::new(storage)`. See [State](concepts/state.md).

## FSM or scenes?

Two or three steps and a shared set of commands — FSM. Many steps, going back, actions
on entering a step — scenes. A linear survey is shorter to write with `Wizard`.

## Polling or a webhook?

Long polling needs no domain and no certificate and suits development and small bots.
A webhook is for when latency matters and when the bot lives behind an HTTP service.
See [Long polling](deploy/polling.md) and [Webhook](deploy/webhook.md).

## How do I avoid `429`?

The client retries a `429` itself after `retry_after`. To avoid provoking the refusal,
enable the `throttle` feature and the bot will keep Telegram's limits on its own side.
See [Performance](performance.md).

## Can one process serve several bots?

Yes. `run_polling` accepts an array of bots, and `Dispatcher::bot_data(bot_id, value)`
sets data for one bot. The `Bot` extractor in a handler is the bot that received the
update.

## Will the token end up in the logs?

No. `Token` does not show its value in `Debug` or `Display`, and client errors are
stripped of the URL. This is a project rule, not a recommendation.

## What happens when Telegram adds a new field or a new update kind?

Nothing breaks. Unknown fields are ignored, unknown enum variants land in `Unknown`,
new update kinds land in `UpdateKind::Unknown`, which can be observed with the
`Router::unknown` method. Data from Telegram never causes a panic.

## How do I test a bot without Telegram?

`paperplane-test` provides a fake Telegram and dialogs: the test writes messages to the
bot, presses buttons and checks the answers. See [Testing](testing.md).

## Does my application need `serde` as a dependency?

Yes, if you store dialog data: `#[derive(Serialize, Deserialize)]` expands into code
that refers to the `serde` crate itself. The derive macros themselves come from the
`prelude`.

## Can I use the client alone, without a dispatcher?

Yes. `Bot` is self-contained: build the facade with `default-features = false` and the
`reqwest` feature (plus `utils` if you need `text!`). See
[Bot and requests](concepts/bot-and-requests.md).

## Does a local Bot API server work?

Yes: `Bot::builder(token).api_url(url)`. Before moving over, the bot must leave the
cloud API with the `log_out` method.

## Where do I find ready solutions?

In the [recipes](recipes/README.md) and in the repository's `examples/` directory — 25
examples, each with tests. Coming from another framework? See the
[aiogram](migration/aiogram.md) and [teloxide](migration/teloxide.md) chapters.
