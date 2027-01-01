<p align="center">
  <strong>English</strong> &nbsp;·&nbsp; <a href="README.ru.md">Русский</a>
</p>

<h1 align="center"><img src="docs/screenshots/paperplane-banner-en.png" width="100%" alt="paperplane — Telegram bots in Rust"></h1>

<p align="center">
  <strong>paperplane lets you build and test Telegram bots in Rust.</strong><br>
  Run the same handlers in a local test, over long polling, or behind a webhook.
</p>

<p align="center">
  <a href="#walkthrough">Walkthrough</a> &nbsp;·&nbsp;
  <a href="#quick-start">Quick start</a> &nbsp;·&nbsp;
  <a href="#inside-checkin">Code</a> &nbsp;·&nbsp;
  <a href="#testbot">TestBot</a> &nbsp;·&nbsp;
  <a href="#results">Results</a> &nbsp;·&nbsp;
  <a href="#limits">Limits</a>
</p>

---

## Walkthrough

The [check-in bot](examples/26_check_in.rs) offers two seats on a flight. Alex picks **12A** by the window. Telegram should stop showing the loading indicator, and the original message should turn into a boarding pass.

How do you check that without a bot token? Send `/checkin` to the real router through `TestBot`, click the button, then inspect the requests the bot made.

<a href="docs/media/paperplane-check-in-en.mp4">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/screenshots/check-in-demo-en.png">
    <img src="docs/screenshots/check-in-demo-en.gif" width="100%" alt="Four steps from /checkin to the edited boarding pass. Open the narrated walkthrough.">
  </picture>
</a>

<p align="center">
  <strong><a href="docs/media/paperplane-check-in-en.mp4">Watch with English narration and captions · 0:33</a></strong><br>
  <a href="docs/screenshots/check-in-demo-en.gif">Silent preview</a> &nbsp;·&nbsp; <a href="examples/26_check_in.rs">Source and test</a>
</p>

<br>

### Why three requests for one message?

`sendMessage` creates the seat picker. `answerCallbackQuery` acknowledges the click, and `editMessageText` updates message **#2** in place. Sending a second message would leave the old buttons in the chat.

![The three Bot API requests in the check-in transcript](docs/screenshots/request-log-en.png)

Run the example with Rust 1.94 or later. No Telegram credentials are needed.

```sh
git clone --depth 1 https://github.com/invokestring/paperplane.git
cd paperplane
cargo run -q -p paperplane-tg --example check_in -- 12A
```

```text
→ Alex: /checkin
← sendMessage: Window or aisle?
  [12A] [12C]
→ Alex: [click] 12A
← answerCallbackQuery: Seat selected
← editMessageText #2: Boarding pass: 12A
```

Try `12C` instead. The last line changes, but the message ID stays the same: the bot **edits** the seat picker instead of sending a second message. `TestBot` runs the real filters and handlers, while `FakeTelegram` handles the API calls locally.

---

## Quick start

### 1. Create a bot project

With Rust 1.94 or later installed, create a project:

```sh
cargo new flight-bot
cd flight-bot
```

Add these two dependencies to `Cargo.toml`. The package on crates.io is `paperplane-tg`; the crate you import in Rust is `paperplane`.

```toml
[dependencies]
paperplane-tg = "1.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Replace `src/main.rs` with:

```rust
use paperplane::prelude::*;

fn router() -> Router {
    Router::new().message(command("start"), welcome)
}

async fn welcome(msg: Ctx<Message>) -> HandlerResult {
    msg.answer("Welcome aboard! Where are we flying?").await?;
    Ok(())
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    Dispatcher::new(router()).run_polling(Bot::from_env()?).await?;
    Ok(())
}
```

### 2. Test the reply without Telegram

Add [paperplane-test](https://crates.io/crates/paperplane-test) as a development dependency:

```sh
cargo add --dev paperplane-test@1.1
```

Append this test to `src/main.rs` and run `cargo test`. No bot token is required.

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use paperplane_test::prelude::*;

    #[tokio::test]
    async fn start_sends_one_greeting() {
        let bot = TestBot::new(router());
        let mut chat = bot.private_chat(fake::user());

        chat.send("/start").await;
        chat.expect_message().text("Welcome aboard! Where are we flying?");
        chat.expect_no_more_requests();
    }
}
```

`TestBot` runs the real dispatcher. The test catches both an incorrect greeting and an accidental second reply.

In [the shop example](examples/11_testing.rs), the test sends a command, clicks a product button, and checks the updated cart. Run it from the repository root with `cargo test -p paperplane-tg --example testing`.

### 3. Run the bot

Get a token from [@BotFather](https://t.me/BotFather). The bot reads `BOT_TOKEN` from the environment. In Bash, use a hidden prompt to keep the value out of your shell history:

```bash
read -rs -p 'BOT_TOKEN: ' BOT_TOKEN && BOT_TOKEN="$BOT_TOKEN" cargo run
```

<details>
<summary>PowerShell 7</summary>

```powershell
$env:BOT_TOKEN = Read-Host -MaskInput 'BOT_TOKEN'
cargo run
```

</details>

Send `/start` to your bot in a private chat. To add another command, chain another `.message(...)` call in `router()`.

> [!TIP]
> To run the check-in example against Telegram, set `BOT_TOKEN` and run `cargo run -p paperplane-tg --example check_in -- --live` from the repository root. Send `/checkin` to the bot.

---

## Inside `/checkin`

### From a button click to a Rust enum

The check-in example has two routes. `/checkin` displays a keyboard. A tap produces a `CallbackQuery` and the selected `Seat` — the handler doesn't have to parse the button's wire format.

![12A maps to Seat::Window, 12C to Seat::Aisle. Both buttons use select_seat.](docs/screenshots/seat-branch-en.png)

```rust
#[derive(Clone, Copy, CallbackData)]
#[callback(prefix = "seat")]
enum Seat {
    Window,
    Aisle,
}

fn check_in_router() -> Router {
    Router::new()
        .message(command("checkin"), offer_seats)
        .callback_query(callback::<Seat>(), select_seat)
}

async fn offer_seats(msg: Ctx<Message>) -> HandlerResult {
    let keyboard = InlineKeyboard::new().row([
        Button::callback("12A", Seat::Window),
        Button::callback("12C", Seat::Aisle),
    ]);
    msg.answer("Window or aisle?").reply_markup(keyboard.build()?).await?;
    Ok(())
}

async fn select_seat(query: Ctx<CallbackQuery>, seat: Seat) -> HandlerResult {
    let number = match seat {
        Seat::Window => "12A",
        Seat::Aisle => "12C",
    };
    query.answer().text("Seat selected").await?;
    query.edit_text(format!("Boarding pass: {number}")).await?;
    Ok(())
}
```

The acknowledgement dismisses Telegram's loading indicator. The edit replaces the keyboard with the result. Add `.include(check_in_router())` to the quick-start router to try it in your own bot.

[Runnable example](examples/26_check_in.rs) · [Inline pagination](examples/recipes/inline_pagination.rs) · [Button recipes](docs/book/en/src/recipes/keyboards.md)

<a href="docs/screenshots/check-in-code-en.gif">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/screenshots/check-in-code-en.png">
    <img src="docs/screenshots/check-in-code-en.gif" width="100%" alt="Trace a button through the router, keyboard and handler alongside the request log.">
  </picture>
</a>

### Extend the bot

The seat picker only needs the callback payload. Baggage allowance needs numbers from a command, while a destination search needs to remember the previous question. Each route below can be added independently.

<details>
<summary><b>Typed arguments · /bags 2 18 → Total: 36 kg</b></summary>

`/bags 2 18` is a command with two numbers. `BotCommands` parses both arguments before calling your handler. The same descriptions power `/help` and Telegram's command menu.

```rust
#[derive(Clone, BotCommands)]
enum Trip {
    #[command(description = "Show available commands")]
    Help,
    #[command(description = "Total baggage weight: /bags <count> <kg>")]
    Bags { count: u16, kg: u16 },
}

fn trip_router() -> Router {
    Router::new().message(commands::<Trip>(), trip)
}

async fn trip(msg: Ctx<Message>, cmd: Trip) -> HandlerResult {
    let answer = match cmd {
        Trip::Help => Trip::help_text(),
        Trip::Bags { count, kg } => format!("Total: {} kg", u32::from(count) * u32::from(kg)),
    };
    msg.answer(answer).await?;
    Ok(())
}
```

Include `trip_router()` and call `.publish_commands::<Trip>()` on the dispatcher before `.run_polling(...)`. Put specific routes before a catch-all `text()` route: the first match wins.

[Typed commands](examples/02_commands.rs) · [Filters and routing](docs/book/en/src/concepts/filters.md) · [Localized menus](examples/12_localization.rs)

</details>

<details>
<summary><b>Conversation state · /where → destination</b></summary>

An airport search should only interpret a message as a destination **after** the user sends `/where`. A state filter makes that condition explicit.

```rust
#[derive(States, Clone, Copy, PartialEq, Eq)]
enum Search {
    Destination,
}

fn search_router() -> Router {
    Router::new()
        .message(command("where"), ask_destination)
        .message(state(Search::Destination) & text(), show_destination)
}

async fn ask_destination(msg: Ctx<Message>, fsm: Fsm<Search>) -> HandlerResult {
    fsm.set(Search::Destination).await?;
    msg.answer("Where are you headed?").await?;
    Ok(())
}

async fn show_destination(msg: Ctx<Message>, Text(city): Text, fsm: Fsm<Search>) -> HandlerResult {
    fsm.clear().await?;
    msg.answer(text!["Destination: ", bold(city)]).await?;
    Ok(())
}
```

Register `search_router()` and add `.extension(FsmExtension::new(MemoryStorage::new()))` to the dispatcher. The `text!` macro formats the city with Telegram entities, so input like `A&B` stays literal.

[Multi-step forms](examples/04_fsm.rs) · [Scenes](examples/17_scenes.rs) · [Choosing a storage backend](docs/book/en/src/concepts/state.md)

</details>

<details>
<summary><b>Run all three routes together</b></summary>

Keep `use paperplane::prelude::*;` and the quick-start handlers. Append the three snippets above and replace only `main` with:

```rust
#[tokio::main]
async fn main() -> paperplane::Result<()> {
    let routes = router()
        .include(check_in_router())
        .include(trip_router())
        .include(search_router());

    Dispatcher::new(routes)
        .extension(FsmExtension::new(MemoryStorage::new()))
        .publish_commands::<Trip>()
        .run_polling(Bot::from_env()?)
        .await?;
    Ok(())
}
```

Try `/checkin`, `/bags 2 18`, and `/where`. Only commands declared in `Trip` appear in the published menu.

</details>

---

## TestBot

### Before the click

The input is a message with `/checkin`. The router selects `offer_seats`, and the handler sends two typed buttons. The illustrations follow the test case, not a live Telegram account.

<p align="center">
  <a href="docs/screenshots/check-in-start-en.png"><img src="docs/screenshots/check-in-start-en.png" width="24%" alt="Start without a token"></a>
  <a href="docs/screenshots/check-in-route-en.png"><img src="docs/screenshots/check-in-route-en.png" width="24%" alt="Match the command"></a>
  <a href="docs/screenshots/check-in-seat-en.png"><img src="docs/screenshots/check-in-seat-en.png" width="24%" alt="Show the keyboard"></a>
  <a href="docs/screenshots/check-in-click-en.png"><img src="docs/screenshots/check-in-click-en.png" width="24%" alt="Decode the button"></a>
</p>

### After the click

The callback answer and edit appear separately in the journal. `chat.expect_no_more_requests()` catches accidental duplicates. The last panel shows an independent measurement of the JSON parser, not the latency of this interaction.

<p align="center">
  <a href="docs/screenshots/check-in-ack-en.png"><img src="docs/screenshots/check-in-ack-en.png" width="24%" alt="Acknowledge the callback"></a>
  <a href="docs/screenshots/check-in-change-en.png"><img src="docs/screenshots/check-in-change-en.png" width="24%" alt="Edit the original message"></a>
  <a href="docs/screenshots/check-in-test-en.png"><img src="docs/screenshots/check-in-test-en.png" width="24%" alt="Verify the three requests"></a>
  <a href="docs/screenshots/check-in-stats-en.png"><img src="docs/screenshots/check-in-stats-en.png" width="24%" alt="Compare parsing times"></a>
</p>

[Test a signup flow](examples/11_testing.rs) · [Inspect outgoing requests](docs/book/en/src/testing.md) · [Run all 39 recipes](docs/book/en/src/recipes/README.md)

---

## How it works

![An update goes through filters and extractors, then a handler sends a typed request](docs/screenshots/how-it-works-en.png)

The `Dispatcher` receives an `Update` from polling, a webhook, or a test. It checks matching routes in registration order. A handler can ask for typed arguments like `User`, `Text`, or `Data<T>` without reading raw JSON.

`Ctx<Message>` supplies the chat and topic. Awaiting a request sends it through the configured transport. In a test, `FakeTelegram` records the same request instead of calling the network.

### What happens to each event?

| Event | Route | Result |
| --- | --- | --- |
| `/checkin` | `command("checkin")` | `offer_seats` creates the keyboard. |
| **12A** or **12C** | `callback::<Seat>()` | `select_seat` acknowledges the click and edits the message. |
| `/bags 2 18` | `commands::<Trip>()` | The handler receives two integers and returns the total weight. |
| `/where`, then `Paris` | `state(Search::Destination) & text()` | The handler clears the state and formats the city with Telegram entities. |

> [!NOTE]
> **The first matching route wins.** Put commands and state filters above a general `text()` handler. By default the dispatcher keeps messages in one chat in order and processes different chats concurrently.

---

## Results

### Benchmarks

#### Update processing · 1.1.1 vs 1.2.0

With 100 exact text routes, paperplane 1.2.0 processed 100,000 messages in **390 ms instead of 1,354 ms**. The first chart includes JSON parsing, routing and the handler. The second measures a burst of already parsed updates waiting for their turn per chat.

![Time per batch: 2.60× faster with one route and 3.47× with 100 routes. Draining 4,000 queued updates was 29.48× faster in one chat, 32.66× in four chats and 1.32× in 256 chats.](benches/dispatch/dispatch.png)

Medians of five offline runs per version. The two panels have different scales. Neither measures Telegram response time. [Workloads and raw samples](benches/dispatch) · [Reproduce the measurements](benches/README.md#dispatch-120)

#### JSON parsing · library comparison

**JSON → `Update`**. Time to parse one update and drop the resulting object, in microseconds. Lower is better. All three charts use the same scale.

![Text: paperplane 1.997 µs, teloxide-core 2.288 µs, aiogram 11.595 µs](benches/compare/text.svg)

![Photo: paperplane 2.404 µs, teloxide-core 2.767 µs, aiogram 13.952 µs](benches/compare/photo.svg)

![Callback: paperplane 0.696 µs, teloxide-core 0.624 µs, aiogram 7.161 µs](benches/compare/callback_query.svg)

On these inputs paperplane was fastest for text and photos, and teloxide-core for callbacks. These measurements exclude network requests, handlers, and databases.

<details>
<summary>Method and reproduction</summary>

`paperplane-types 1.1.0` and `teloxide-core 0.13.0` use `serde_json::from_slice`. `aiogram 3.34.0` uses `Update.model_validate_json`. Each parser receives the same [JSON bytes](fixtures/updates/generated). The harness checks the update kind and payload before timing it.

One logical CPU on an AMD Ryzen 7 5700X, Linux x86-64, Rust 1.101.0 in release mode, CPython 3.14.10. After a warm-up batch, the harness runs 15 batches of 1,000 parses, rotating the order of the libraries. Each bar shows the median batch duration divided by 1,000.

From the repository root with Cargo and [uv](https://docs.astral.sh/uv/):

```sh
cargo build --release --locked --manifest-path benches/compare/Cargo.toml
uv run --isolated --no-project --python 3.14.10 --with-requirements benches/compare/requirements.txt python benches/compare/run.py
```

</details>

[Raw samples](benches/compare/results.json) · [Benchmark code](benches/compare) · [Chart generator](benches/compare/charts.py)

### Bot API coverage

`cargo xtask spec coverage` checks the generated Rust API against the [Bot API 10.5 snapshot](spec/bot-api.json). The registry contains [194 methods](https://docs.rs/paperplane-client/1.1.0/paperplane_client/struct.Bot.html) and [426 types](https://docs.rs/paperplane-types/1.1.0/paperplane_types/).

| Check | Covered | What the check compares |
| --- | ---: | --- |
| Types | **426 / 426** | Data structures and unions in the snapshot |
| Fields | **1,992 / 1,992** | Field names and their Rust types |
| Methods | **194 / 194** | API method payloads and client methods |
| Parameters | **997 / 997** | Required and optional method arguments |

[Continuous integration](https://github.com/invokestring/paperplane/actions/workflows/ci.yml) · [Bot API watch](https://github.com/invokestring/paperplane/actions/workflows/bot-api-watch.yml) · [Fixtures](fixtures/README.md)

---

## Limits

**Offline tests check what the bot sends.** They cannot prove that a live bot has permission to post in a particular chat or that Telegram will accept a payment. Use a separate test bot for live checks.

**A local benchmark does not measure a conversation.** A production bot also waits for its database, the network and Telegram's rate limits.

**The API snapshot is versioned.** Unknown update types keep their original JSON. Using a new method with typed arguments requires a crate version that supports it.

### FAQ

<details>
<summary><b>Why install paperplane-tg but import paperplane?</b></summary>

`paperplane-tg` is the package name on crates.io. The library name is `paperplane`, so `use paperplane::prelude::*;` works without a dependency alias.

</details>

<details>
<summary><b>My test passes, but the bot does not reply to /start. What should I check?</b></summary>

`cargo test` never starts polling. Run `cargo run` with `BOT_TOKEN`. Make sure no second process is polling the same bot and no webhook is registered. See the [polling guide](docs/book/en/src/deploy/polling.md).

</details>

<details>
<summary><b>Do I need Redis or PostgreSQL?</b></summary>

No. Start with `MemoryStorage`. For persistence without a separate server, use SQLite. Redis and PostgreSQL also have [built-in storage backends](docs/book/en/src/concepts/state.md).

If you prefer a standalone database for conversation state, we recommend [Tarantool](https://www.tarantool.io/) with [tarant](https://github.com/voilecx/tarant), an asynchronous Rust client built on Tokio. Unlike the built-in backends, Tarantool needs a custom [Storage](https://docs.rs/paperplane-fsm/1.1.0/paperplane_fsm/trait.Storage.html) implementation. Pass it to `FsmExtension::new`.

</details>

<details>
<summary><b>What happens when Telegram adds a new update type?</b></summary>

An unrecognized update lands in `UpdateKind::Unknown` with its original JSON. [Bot API watch](https://github.com/invokestring/paperplane/actions/workflows/bot-api-watch.yml) tracks new versions of the specification. You do not need to run the generator when using a published crate.

</details>

---

## Explore the project

[Client](crates/paperplane-client) · [Router](crates/paperplane-dispatch) · [State](crates/paperplane-fsm) · [Test kit](crates/paperplane-test) · [Examples](examples) · [Template](templates/bot) · [Changelog](CHANGELOG.md)

Built with [Tokio](https://tokio.rs/), [Serde](https://serde.rs/), [reqwest](https://docs.rs/reqwest/), and [axum](https://docs.rs/axum/). Install [paperplane-tg on crates.io](https://crates.io/crates/paperplane-tg) or browse [API docs](https://docs.rs/paperplane-tg/latest/paperplane/).

### Examples

| Scenario | Source | What it shows |
| --- | --- | --- |
| Shop | [Catalog and buttons](examples/03_keyboards.rs) · [Telegram Stars](examples/09_payments.rs) | Typed callback data, message edits, and payments |
| Signup | [FSM](examples/04_fsm.rs) · [Scenes](examples/17_scenes.rs) | Multi-step forms, cancellation, and navigation |
| Assistant | [Commands](examples/02_commands.rs) · [Streaming](examples/13_streaming.rs) | Argument parsing and a stop button for streaming replies |
| Publishing | [Formatting](examples/05_formatting.rs) · [Albums](examples/07_albums.rs) | Text entities without manual escaping and media groups |
| Service | [axum webhook](examples/10_webhook.rs) · [Multiple bots](examples/18_multibot.rs) | Shared routes and separate dependencies for each bot |
| Testing | [Dialogs](examples/11_testing.rs) | Button clicks, state transitions, and transcript snapshots |

[All examples](examples) · [39 recipes](docs/book/en/src/recipes/README.md) · [Bot template with Docker and CI](templates/bot)

<details>
<summary><b>Feature flags and a client-only build</b></summary>

The defaults are `reqwest`, `dispatch`, `macros`, `fsm`, and `utils`. Enable additional features on the same dependency:

```toml
paperplane-tg = { version = "1.1", features = ["webhook", "redis", "i18n"] }
```

| Feature | Adds |
| --- | --- |
| `webhook` | Webhooks on axum instead of long polling |
| `redis`, `postgres`, `sqlite` | Persistent conversation state |
| `i18n` | Fluent localization |
| `throttle`, `metrics` | Rate limiting and metrics |
| `chrono`, `time` | Time conversions |

For a [client-only application](examples/14_client_only.rs), keep the HTTP transport and skip the dispatcher and FSM:

```toml
paperplane-tg = { version = "1.1", default-features = false, features = ["reqwest"] }
```

</details>

<details>
<summary><b>Coming from aiogram or teloxide?</b></summary>

| You know | In paperplane |
| --- | --- |
| aiogram's `@router.message(Command("start"))` | `.message(command("start"), welcome)` |
| aiogram's `FSMContext` | `Fsm<State, Data>` with typed state and data |
| teloxide's `Update::filter_message().endpoint(...)` | A message route with a filter and an async function |
| teloxide's `dptree::deps!` | Register `.data(value)` and receive `Data<T>` in the handler |

[Migration guide for aiogram 3](docs/book/en/src/migration/aiogram.md) · [Migration guide for teloxide](docs/book/en/src/migration/teloxide.md)

</details>

<details>
<summary><b>Project layout</b></summary>

```text
crates/
├── paperplane-tg         public API and prelude
├── paperplane-types      Telegram Bot API types
├── paperplane-client     Bot, requests, and transport
├── paperplane-dispatch   routing, filters, and middleware
├── paperplane-fsm        state machines and storage
├── paperplane-macros     derives for commands, buttons, and states
├── paperplane-utils      formatting, keyboards, and Mini Apps
├── paperplane-i18n       Fluent localization
└── paperplane-test       TestBot and FakeTelegram
examples/                 runnable bots and recipes
spec/                     snapshot of the Telegram specification
xtask/                    parser, code generator, and checks
benches/                  benchmark code and results
```

</details>

### Documentation

- **Learn:** [The book](docs/book/en/src/introduction.md) · [Testing](docs/book/en/src/testing.md) · [API reference](https://docs.rs/paperplane-tg/latest/paperplane/).
- **Migrate:** [From aiogram](docs/book/en/src/migration/aiogram.md) · [From teloxide](docs/book/en/src/migration/teloxide.md).
- **Deploy:** [Polling](docs/book/en/src/deploy/polling.md) · [Webhooks](docs/book/en/src/deploy/webhook.md) · [Docker](docs/book/en/src/deploy/docker.md) · [systemd](docs/book/en/src/deploy/systemd.md).
- **Operations:** [Performance](docs/book/en/src/performance.md) · [Troubleshooting](docs/book/en/src/faq.md).

### Contributing

Pull requests are open to everyone. A good first contribution is a regression test that reproduces a real conversation without a bot token.

1. [Fork paperplane](https://github.com/invokestring/paperplane/fork) and create a branch from `main`.
2. Run the tests for your change. For the check-in bot, use `cargo test -p paperplane-tg --example check_in`.
3. [Open a pull request](https://github.com/invokestring/paperplane/compare) with the expected behavior and the command you used to verify it.

[Report a bug or suggest a feature](https://github.com/invokestring/paperplane/issues/new/choose) · [Contributor guide](CONTRIBUTING.md) (Russian) · [Report a security issue privately](SECURITY.md)

### License

Choose either [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE).
