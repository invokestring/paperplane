# Quick start

This chapter goes from an empty directory to a bot that answers commands.

## What you need

- Rust 1.94 or newer.
- A bot token from [@BotFather](https://t.me/BotFather).

## The project

```sh
cargo new echo-bot
cd echo-bot
```

Add the dependencies from crates.io to `Cargo.toml`.

```toml
[dependencies]
paperplane-tg = "1.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

The package is named `paperplane-tg` and is imported as `paperplane` in code.

## The echo bot

Replace the contents of `src/main.rs`:

```rust
{{#include ../../../../examples/01_echo.rs:1:17}}
```

What happens here:

- `paperplane::prelude::*` brings in everything needed: `Bot`, `Router`,
  `Dispatcher`, the Bot API types, filters and extractors.
- `Bot::from_env()` reads the token from the `BOT_TOKEN` environment variable.
- `Router::new().message(any(), echo)` registers the `echo` handler for `message`
  updates. The `any()` filter accepts any message.
- `echo` receives `Ctx<Message>` — the message together with the bot. `Ctx` derefs to
  the event, so `msg.chat.id` is just a `Message` field. The `copy_to` shortcut calls
  `copyMessage` and fills in the source chat and message id.
- `Dispatcher::new(router()).run_polling(bot)` starts long polling and runs until a
  shutdown signal arrives.

## Running it

Linux and macOS:

```sh
BOT_TOKEN=123456:your-token cargo run
```

PowerShell:

```powershell
$env:BOT_TOKEN = "123456:your-token"
cargo run
```

Send the bot any message and it sends a copy back. `Ctrl+C` stops it gracefully: the
dispatcher stops reading updates and waits for the handlers still running.

The same example lives in the repository:

```sh
cargo run -p paperplane-tg --example echo
```

## Commands

Commands are described by an enum with the `BotCommands` derive:

```rust
{{#include ../../../../examples/02_commands.rs:3:12}}
```

- `rename_all = "lowercase"` turns `Start` into `/start`.
- `description` goes into the command menu and into the help text.
- Variant fields are command arguments. `/mute spammer 15` parses into
  `Command::Mute { username: "spammer".into(), minutes: 15 }`.

The `commands::<Command>()` filter accepts messages carrying a known command, and the
command itself arrives as a handler argument:

```rust
{{#include ../../../../examples/02_commands.rs:14:34}}
```

- `msg.answer(...)` sends a message to the same chat, `msg.reply(...)` replies to the
  incoming message.
- `Command::help_text()` builds the help text from the descriptions.
- `text![...]` concatenates text with markup. `bold(username)` sets bold through
  entities, so a name containing `<`, `>` or `&` needs no escaping.
- An unknown command and plain text stay unhandled. A command with invalid arguments
  (`/mute spammer soon`) produces an error rather than silence — see
  [Errors](concepts/errors.md) for how to handle it.

The entry point publishes the command menu at startup:

```rust
{{#include ../../../../examples/02_commands.rs:36:43}}
```

`publish_commands::<Command>()` calls `setMyCommands` before polling begins, and the
commands show up in the Telegram client menu.

## Checking it without Telegram

The router can be checked without a token and without the network. Add the test kit
to the dev-dependencies:

```toml
[dev-dependencies]
paperplane-test = "1.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

The test holds a conversation with the bot and checks its answers:

```rust
{{#include ../../../../examples/02_commands.rs:145:167}}
```

See [Testing](testing.md) for the details.

## Where to go next

- [Bot and requests](concepts/bot-and-requests.md) — how the client and method calls
  work.
- [Router and handlers](concepts/router-and-handlers.md) — update routing.
- [State](concepts/state.md) — multi-step dialogs.
- [Long polling](deploy/polling.md) and [webhook](deploy/webhook.md) — running in
  production.
- [Recipes](recipes/README.md) — ready answers to common tasks.
