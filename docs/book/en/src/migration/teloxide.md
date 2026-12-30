# From teloxide

teloxide and paperplane solve the same problem and look alike wherever Rust
dictates it: a handler is an `async fn`, requests are typed, errors are returned
rather than thrown. What differs is how routing is described and how handlers get
their dependencies.

The main things to rework:

- **The `dptree` tree becomes a router of observers.** Instead of
  `Update::filter_message().endpoint(..)` there is
  `Router::message(filter, handler)`. Route order is registration order, nesting
  is `Router::include`.
- **`deps![]` becomes extractors.** Dependencies are registered on the dispatcher
  and extracted as `Data<T>`; the event arrives as `Ctx<Message>` with the
  `answer`, `reply` and `edit_text` shortcuts.
- **Adaptors become builder settings.** There are no `Throttle<CacheMe<Bot>>`
  wrappers: there is one `Bot` type, and throttling, retries, defaults and the
  timeout are configured when it is built.
- **One state set becomes state plus data.** `Fsm<S, D>` keeps the state variant
  and your data structure separately, so variants never turn into "a state with
  fields".

## Concept mapping

| teloxide | paperplane |
| --- | --- |
| `Bot::from_env()` | `Bot::from_env()` — also `BOT_TOKEN`, but it returns a `Result` |
| `Bot::new(token)` | `Bot::new(token)`, where `Token` comes from a string through `parse()` |
| the `Requester` trait, `bot.send_message(..)` | generated `Bot` methods for all 194 Bot API methods |
| payload structs and setters | `Request<M>` with the same setters, awaited directly |
| `RequestError`, `ApiError` | `paperplane::Error`, `ApiError`, classification through `ApiErrorKind` |
| `.throttle(Limits::default())` | the `throttle` feature, `Bot::builder(token).throttle(Throttle::new())` |
| `.cache_me()` | the dispatcher calls `getMe` on start-up, and the result is available as `Data<BotUser>` |
| `.parse_mode(ParseMode::Html)` | `defaults(Defaults::new().parse_mode(..))`; with `text!` no parse mode is needed |
| adaptor wrappers in the bot type | one `Bot` type, settings in `Bot::builder` |
| `teloxide::repl(bot, handler)` | `Dispatcher::new(Router::new().message(any(), handler)).run_polling(bot)` |
| `Dispatcher::builder(bot, handler).build().dispatch()` | `Dispatcher::new(router).run_polling(bot)` |
| `dptree::entry().branch(...)` | a `Router` with an observer per update kind |
| `Update::filter_message()`, `Update::filter_callback_query()` | `Router::message(...)`, `Router::callback_query(...)` |
| `.endpoint(handler)` | the second argument of an observer |
| `dptree::filter(...)` | a closure filter `Fn(&E) -> bool` or a built-in filter |
| `dptree::filter_async(...)` | your own type implementing `Filter` (its `check` is async) |
| `dptree::filter_map(...)` | a `Filter` returning `FilterOutcome::Matched(extensions)` with a value for the handler |
| `dptree::case![State::Receive]` | `state(State::Receive)`, `state_in::<State>()`, `no_state()` |
| `dptree::deps![database, config]` | `Dispatcher::data(database)` and the `Data<Database>` extractor |
| argument injection by type | the `FromContext` trait: `Ctx<Message>`, `Bot`, `Data<T>`, `Text`, `User`, `Chat`, `Fsm<S, D>` |
| `#[derive(BotCommands)]`, `filter_command::<Command>()` | `#[derive(BotCommands)]`, the `commands::<Command>()` filter |
| `Command::descriptions()` | `Command::help_text()`, `Command::commands()` |
| calling `bot.set_my_commands(...)` by hand | `Dispatcher::publish_commands::<Command>()` |
| `Dialogue<State, S>`, `.enter_dialogue::<...>()` | `Fsm<S, D>` and `FsmExtension::new(storage)` |
| `InMemStorage`, `RedisStorage`, `SqliteStorage` | `MemoryStorage`, `RedisStorage`, `SqliteStorage`. `PostgresStorage` is also available |
| serializers `Json`, `Bincode`, `Cbor` | JSON only |
| `type HandlerResult = Result<(), Box<dyn Error + Send + Sync>>` in your own code | `HandlerResult` is already in the prelude, with the same error type |
| `.default_handler(...)` | no direct equivalent: `Dispatcher::feed` returns `RouteOutcome::Unhandled`, and a catch-all is a last route with `any()` |
| `.error_handler(LoggingErrorHandler::with_custom_text(...))` | `Router::error(filter, handler)` observers with `ErrorEvent` |
| `.enable_ctrlc_handler()` | always on: `run_polling` listens for `SIGINT` and `SIGTERM` |
| `shutdown_token()` | `Dispatcher::shutdown()`, `shutdown_requested()`, `shutdown_on_signal()`, `run_polling_until(bots, future)` |
| `InlineKeyboardMarkup::new(vec![vec![...]])` | `InlineKeyboard` with `button`, `buttons`, `row`, `adjust` and `build()?` |
| `InlineKeyboardButton::callback(text, data)` | `Button::callback(text, data)` with typed data |
| callback data as a string, parsed by hand | `#[derive(CallbackData)]` and the `callback::<T>()` filter |
| `KeyboardMarkup`, `KeyboardButton` | `ReplyKeyboard`, `ReplyButton` |
| `teloxide::utils::markdown::escape` | not needed with `text![...]`; `markdown::escape` and `html::escape` exist anyway |
| `msg.text()` | the `msg.text` field of type `Option<String>` and the `Text` extractor |
| `bot.send_message(msg.chat.id, ...)` | the shortcuts `msg.answer(...)`, `msg.reply(...)`, `msg.copy_to(...)` |
| `update_listeners::webhooks::axum` | `dispatcher.webhook(bot, url)` and `run_webhook`, the `webhook` feature |
| `update_listeners::polling_default` | `run_polling`; `Polling::new(bot, &router)` for a custom loop |
| several bots as several dispatchers | one dispatcher, an array of bots, `bot_data`, the `Bots` extractor |
| `log` and `pretty_env_logger` in the examples | `tracing`, `TracingMiddleware`, the `metrics` feature |
| tests through a third-party crate | `paperplane-test` in the workspace: `TestBot`, conversations, `MockTransport` |

## Entry point

```rust,ignore
use teloxide::prelude::*;

#[tokio::main]
async fn main() {
    let bot = Bot::from_env();

    teloxide::repl(bot, |bot: Bot, msg: Message| async move {
        bot.send_message(msg.chat.id, "hello").await?;
        Ok(())
    })
    .await;
}
```

```rust
{{#include ../../../../../examples/01_echo.rs:1:17}}
```

- There is no `repl` equivalent: a router with one route plus `run_polling` takes
  the same number of lines, and from there the bot grows without rewriting the
  entry point.
- `main` returns `paperplane::Result<()>`, so a start-up or shutdown failure is
  not lost.
- There is no `Ctrl+C` handler to enable; it is always there.

## The dptree tree becomes a router

```rust,ignore
let handler = dptree::entry()
    .branch(
        Update::filter_message()
            .filter_command::<Command>()
            .endpoint(answer),
    )
    .branch(Update::filter_callback_query().endpoint(on_click));

Dispatcher::builder(bot, handler)
    .dependencies(dptree::deps![shop])
    .enable_ctrlc_handler()
    .build()
    .dispatch()
    .await;
```

```rust
{{#include ../../../../../examples/03_keyboards.rs:72:76}}
```

```rust
{{#include ../../../../../examples/03_keyboards.rs:106:115}}
```

- The update kind is chosen by a router method, not by a filter:
  `Router::message`, `Router::callback_query`, `Router::inline_query` and so on
  for every kind — they are generated from the specification, so a new update kind
  appears together with a Bot API update.
- Filters compose with operators: `command("ban") & is_reply()`, `!forwarded()`,
  `text() | content(ContentType::Photo)`.
- Instead of nested `branch` there is `Router::include(child)`, and a shared
  filter for a whole branch is `child.filter(from_users(ADMINS))`.
- paperplane computes `allowed_updates` from the router itself: Telegram only
  sends the kinds that have a route.

## Commands

```rust,ignore
#[derive(BotCommands, Clone)]
#[command(description = "Supported commands:")]
enum Command {
    #[command(description = "start the bot")]
    Start,
    #[command(description = "mute a user", parse_with = "split")]
    Mute { username: String, minutes: u32 },
}
```

```rust
{{#include ../../../../../examples/02_commands.rs:3:12}}
```

```rust
{{#include ../../../../../examples/02_commands.rs:36:43}}
```

- The derive and the filter mean the same thing; the attributes differ: group
  settings live in `#[commands(...)]`, variant settings in `#[command(...)]`.
- Argument parsing is built in and needs no strategy to be chosen: words are split
  on whitespace, quotes allow a space inside a word, and `#[command(rest)]` takes
  the remainder. A parsing failure is a typed `CommandParseError`, not a string.
- The command menu is published by the dispatcher on start-up, together with
  localized descriptions from `description_for`.

## Dialogues

```rust,ignore
type MyDialogue = Dialogue<State, InMemStorage<State>>;

#[derive(Clone, Default)]
enum State {
    #[default]
    Start,
    ReceiveAge { name: String },
}

async fn receive_name(bot: Bot, dialogue: MyDialogue, msg: Message) -> HandlerResult {
    let name = msg.text().unwrap().to_owned();
    dialogue.update(State::ReceiveAge { name }).await?;
    bot.send_message(msg.chat.id, "How old are you?").await?;
    Ok(())
}
```

```rust
{{#include ../../../../../examples/04_fsm.rs:3:13}}
```

```rust
{{#include ../../../../../examples/04_fsm.rs:23:38}}
```

```rust
{{#include ../../../../../examples/04_fsm.rs:65:67}}
```

- The state is a fieldless enum, and the collected answers are a separate struct
  with `Serialize`/`Deserialize`. There is no need to carry `name` inside a state
  variant and to rewrite the variant when a field is added.
- `state(Signup::Name)` is an ordinary filter and composes with `text()` and
  anything else, the way `case!` does in a tree.
- The storage key is configured by a strategy: `UserInChat` by default, plus
  `Chat`, `GlobalUser`, `UserInTopic`, `ChatTopic`.
- `MemoryStorage` corresponds to `InMemStorage`, `RedisStorage` to the Redis
  backend and `SqliteStorage` to file-backed SQLite with the `sqlite` feature.
  connect through `SqliteStorage::connect(path).await`.

## Dependencies and errors

```rust,ignore
Dispatcher::builder(bot, handler)
    .dependencies(dptree::deps![database])
    .error_handler(LoggingErrorHandler::with_custom_text("handler failed"))
    .build()
    .dispatch()
    .await;
```

```rust
{{#include ../../../../../examples/06_settings.rs:63:73}}
```

```rust
{{#include ../../../../../examples/06_settings.rs:82:92}}
```

- The error handler is not one per dispatcher: observers are registered like
  routes, with filters. `api_error(ApiErrorKind::BotBlocked)` picks out "the bot
  was blocked", and `any()` takes the rest.
- `ErrorEvent` gives the original error, the update, its `update_id` and the user,
  so an observer can both write to a database and send a message.
- `HandlerError` is the same `Box<dyn Error + Send + Sync>`, so `?` works with any
  error of yours.
- An error that no observer accepted stops polling and is returned from
  `run_polling`. If the bot has to keep running, a final `.error(any(), ...)` is
  mandatory — see [Errors](../concepts/errors.md).

## Keyboards

```rust,ignore
let keyboard = InlineKeyboardMarkup::new(vec![vec![
    InlineKeyboardButton::callback("Coffee", "buy:1:1"),
    InlineKeyboardButton::callback("Tea", "buy:2:1"),
]]);
bot.send_message(msg.chat.id, "Catalog:")
    .reply_markup(keyboard)
    .await?;
```

```rust
{{#include ../../../../../examples/03_keyboards.rs:6:11}}
```

```rust
{{#include ../../../../../examples/03_keyboards.rs:78:95}}
```

```rust
{{#include ../../../../../examples/03_keyboards.rs:97:104}}
```

- Row layout is the builder's job: `buttons(...)` adds one button per row,
  `adjust([2])` rearranges them two per row, `row(...)` adds a prepared row.
- `build()` returns a `Result`: data longer than 64 bytes or containing the
  separator inside a field produces an error naming the button, instead of a
  truncated callback.
- The `"buy:1:1"` string never has to be parsed by hand: `callback::<Buy>()`
  hands a ready `Buy` to the handler.
- `callback.answer()` can be skipped entirely by attaching
  `CallbackAnswerMiddleware`.

## Client settings instead of adaptors

```rust,ignore
let bot = Bot::from_env()
    .throttle(Limits::default())
    .cache_me()
    .parse_mode(ParseMode::Html);
```

```rust
{{#include ../../../../../examples/06_settings.rs:56:61}}
```

- The bot type does not change with its settings, so `Bot` sits comfortably in
  structs, is passed to functions and is cloned.
- `throttle(Throttle::new())` under the `throttle` feature keeps Telegram limits
  on its own; `retry(...)` controls retries after `429` and transport failures;
  `timeout(...)` is the limit for a single HTTP request; `api_url(...)` points at
  a local Bot API server.
- `cache_me` is unnecessary: `getMe` is called once on start-up and the result is
  available to handlers as `Data<BotUser>`.
- `parse_mode` still lives in `Defaults`, but with `text![bold(name)]` the markup
  is built from entities and the text needs no escaping.

## Webhook

```rust,ignore
let listener = webhooks::axum(bot.clone(), webhooks::Options::new(addr, url)).await?;

Dispatcher::builder(bot, handler)
    .build()
    .dispatch_with_listener(listener, LoggingErrorHandler::new())
    .await;
```

```rust
{{#include ../../../../../examples/10_webhook.rs:30:41}}
```

- Receiving updates over HTTP is enabled by the `webhook` feature.
  `dispatcher.webhook(bot, url).secret_token(..).register()` registers the address
  and returns the handler, and `into_router()` nests it into your axum
  application.
- Without an application of your own,
  `dispatcher.run_webhook(bot, Webhook::new(url).listen("0.0.0.0:8080"))` is
  enough.
- The first answer can be delivered in the HTTP response itself through the
  `WebhookReply` extractor, without a separate request to Telegram.
- Details, response statuses and the Telegram network filter are in the
  [Webhook](../deploy/webhook.md) chapter.

## Tests

teloxide has no test kit of its own; bots are usually checked by hand or with a
third-party crate. In paperplane a test holds a conversation with the bot while a
fake Telegram answers its requests:

```rust
{{#include ../../../../../examples/11_testing.rs:166:175}}
```

`chat.click("Кофе")` finds a button by its text in the last keyboard,
`expect_edit` checks a message edit, and `bot.transcript()` produces a
conversation transcript for a snapshot test. Details are in the
[Testing](../testing.md) chapter.

## Other visible differences

- Unknown fields and enum variants do not break parsing: a new update kind arrives
  as `UpdateKind::Unknown`, an unknown variant as `Unknown`, and the bot keeps
  working until the dependency is updated.
- Updates of one chat are processed in order by default
  (`Concurrency::per_chat`), not in whatever order they finish.
- Incoming albums are collected into a single `Ctx<MediaGroup>` event.
- The workspace includes broadcasts with a report (`Broadcast`), LLM answer
  streaming (`answer_streaming`), localization on Fluent with compile-time key
  checks, and scenes with a wizard.
- Public enums and errors are `#[non_exhaustive]`, so a `match` over them needs a
  `_` arm — in exchange, new variants do not break the build.
