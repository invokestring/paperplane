# Introduction

paperplane is a Telegram bot framework for Rust. It covers the whole Bot API and
offers the ergonomics aiogram users expect: a handler is a plain `async fn`, and
everything it needs arrives as arguments.

Here is a complete echo bot:

```rust
{{#include ../../../../examples/01_echo.rs:1:17}}
```

## What is inside

- **The whole Bot API.** 426 types and 194 methods of Bot API 10.5 are generated from
  a snapshot of the specification. Method and field names match the Telegram
  documentation in snake_case: `send_message`, `reply_markup`, `message_thread_id`.
  The only exception is the `type` field, which is called `kind`.
- **Handlers without boilerplate.** Handler arguments are extractors in any order:
  the event, its text, the sender, typed commands and callback data, shared
  dependencies, dialog state.
- **Shortcuts that know the address.** `Ctx<Message>` fills in the chat, the topic,
  the business connection and the message itself: `msg.answer(...)`,
  `msg.reply(...)`, `callback.edit_text(...)`.
- **Markup without escaping.** Text is assembled from entities by the `text!` macro,
  so `<`, `>` and `&` stay ordinary characters.
- **Tolerance for the unknown.** Unknown fields are ignored, unknown enum variants
  land in `Unknown`. Incoming JSON never panics.
- **The token is a secret.** It never reaches `Debug`, logs, traces or error texts.
- **Tests without the network.** The `paperplane-test` crate provides a fake
  Telegram, dialogs and transcript snapshots.

## Crates

An application needs a single crate — the `paperplane-tg` facade. In code it is
called `paperplane`.

| Crate | Purpose |
| --- | --- |
| `paperplane-tg` | Facade: re-exports, `prelude`, feature flags |
| `paperplane-types` | Bot API types |
| `paperplane-client` | `Bot`, methods, `Request`, transport, errors |
| `paperplane-dispatch` | `Dispatcher`, `Router`, filters, extractors, middleware, polling and webhook |
| `paperplane-fsm` | States, storages, scenes, broadcasts |
| `paperplane-macros` | The `BotCommands`, `CallbackData` and `States` derives and the `t!` macro |
| `paperplane-utils` | Formatting, keyboards, deep links, Mini App data validation |
| `paperplane-i18n` | Fluent-based localization |
| `paperplane-test` | Test kit for bots |

For Bot API 10.5, use [paperplane-tg](https://crates.io/crates/paperplane-tg)
version 1.1 or later. See [Quick start](quick-start.md) to build your first bot.

Facade feature flags:

| Flag | Default | What it enables |
| --- | --- | --- |
| `reqwest` | yes | HTTP transport |
| `dispatch` | yes | Dispatcher, router, filters, extractors |
| `macros` | yes | Derive macros |
| `fsm` | yes | States, scenes, broadcasts |
| `utils` | yes | Formatting, keyboards and other helpers |
| `webhook` | no | Receiving updates over an axum webhook |
| `throttle` | no | Client-side enforcement of Telegram limits |
| `metrics` | no | Metrics through the `metrics` crate |
| `i18n` | no | Localization |
| `redis`, `postgres`, `sqlite` | no | Persistent state storages |
| `chrono`, `time` | no | Dates in the types of the chosen library |

The flags enable each other where they must: `macros`, `fsm` and `webhook` require
`dispatch`; `i18n` requires `dispatch` and `macros`; `redis`, `postgres` and `sqlite` require
`fsm`. There is no need to list the dependencies by hand — the flag you want is
enough. The one flag that does not pull in `dispatch` is `utils`: keyboards,
`text!` and Mini App data validation work without a dispatcher too, in a web
application or a CLI.

The facade's `metrics` turns on the metrics of both the client and the dispatcher.
The `paperplane-test` test kit has a flag of its own with the same name — it turns
on metric assertions in tests and has nothing to do with the facade's flag.

The minimum supported Rust version is 1.94, edition 2024.

## How to read this book

- [Quick start](quick-start.md) — from an empty directory to a working bot with
  commands.
- The "Concepts" part explains the model piece by piece:
  [Bot and requests](concepts/bot-and-requests.md),
  [Router and handlers](concepts/router-and-handlers.md),
  [filters](concepts/filters.md), [extractors](concepts/extractors.md),
  [middleware](concepts/middleware.md), [state](concepts/state.md) and
  [errors](concepts/errors.md).
- The "Operations" part covers running the bot over [long polling](deploy/polling.md)
  and a [webhook](deploy/webhook.md), [Docker](deploy/docker.md),
  [systemd](deploy/systemd.md), [testing](testing.md) and
  [performance](performance.md).
- Coming from another framework? See the [aiogram](migration/aiogram.md) and
  [teloxide](migration/teloxide.md) chapters.
- [Recipes](recipes/README.md) hold ready answers to common tasks, and the
  [FAQ](faq.md) holds short ones.

## Where the code in this book comes from

Every Rust listing is included from the repository's examples and tests. They are
compiled and tested in CI, so the code in the book cannot drift away from the
library. Any example from `examples/` runs from a checkout:

```sh
cargo run -p paperplane-tg --example echo
```

To check every example without a token and without the network:

```sh
cargo test -p paperplane-tg --examples
```
