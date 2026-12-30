# Extractors and data

An extractor is the type of a handler argument. Before calling a handler, paperplane
obtains the value of every argument from the update context. Argument order does not
matter, and there can be up to 16 of them.

```rust
{{#include ../../../../../examples/03_keyboards.rs:78:104}}
```

Three kinds of extractors appear here: the event (`Ctx<Message>`,
`Ctx<CallbackQuery>`), a shared dependency (`Data<Shop>`) and typed callback data
(`Buy`).

## What can be extracted

| Extractor | Value |
| --- | --- |
| `Ctx<E>` | Event `E` together with the bot and the shortcuts |
| `Message`, `CallbackQuery`, `InlineQuery`, ... | The event itself, without the bot |
| `Text` | The message text (`Message.text`, not the caption) |
| `User` | The sender of the update |
| `Chat` | The chat the event happened in |
| `SuccessfulPayment`, `Contact`, `Location`, `Document`, ... | Message content |
| `MediaGroup` | A whole album |
| `Bot` | The client that received the update |
| `Update` | The whole update |
| `Context` | The context: the bot, the update and the registered data |
| `Data<T>` | A dependency registered in the dispatcher |
| a type with `#[derive(BotCommands)]` | The parsed command |
| a type with `#[derive(CallbackData)]` | The parsed callback data |
| `Fsm<S, D>`, `Scenes`, `WizardSteps` | Dialog state, see [State](state.md) |
| `I18n` | Localization for the user's language |
| `Business` | The business connection of the update |
| `Captures`, `DeepLink`, `CommandMatch` | Data from the `regex`, `deep_link` and `command` filters |
| `ErrorEvent` | The error — in `Router::error` handlers |

## The event and its parts

`Text` is a tuple struct, convenient to destructure right in the signature:

```rust
{{#include ../../../../../examples/04_fsm.rs:29:38}}
```

`User` is the sender of the update, whatever kind it is:

```rust
{{#include ../../../../../examples/06_settings.rs:111:128}}
```

Message content is extracted by type. A handler behind the `successful_payment()`
filter receives the payment without any `Option` checks:

```rust
{{#include ../../../../../examples/09_payments.rs:27:35}}
```

`Bot` is needed when the `Ctx` shortcuts are not enough — for example, to write to a
different chat:

```rust
{{#include ../../../../../examples/22_reactions.rs:17:25}}
```

## Shared dependencies

A database pool, the configuration, a client of an external service are registered by
`Dispatcher::data`, and a handler receives them through `Data<T>`:

```rust
{{#include ../../../../../examples/05_formatting.rs:64:66}}
```

```rust
{{#include ../../../../../examples/05_formatting.rs:44:50}}
```

`Data<T>` derefs to `T` and does not require `T` to be `Clone`: the value is kept in
an `Arc`. A dependency is looked up by type, so wrap two values of the same type in
different structs. Keep mutable state behind a `Mutex` or an `RwLock` inside your own
type.

When one dispatcher serves several bots, `bot_data` sets a value for one specific bot:

```rust
{{#include ../../../../../examples/18_multibot.rs:11:31}}
```

## Optional arguments

If the value is missing, the handler is not called and the update ends with a
`Rejection` — for example `Rejection::MissingData` when a dependency was never
registered, or `Rejection::MissingField` when the message has no such field. Two
wrappers change that behaviour:

- `Option<T>` yields `None` when the event, the field, the dependency or the
  extension is missing;
- `Result<T, Rejection>` passes any outcome to the handler, including a parse error.

`Option<T>` hides a missing value only. A value that is present but did not parse
(`Rejection::Invalid`) stays an error.

## Localization and other extensions

Some extractors appear only after an extension is registered through
`Dispatcher::extension`. `I18n` works this way:

```rust
{{#include ../../../../../examples/12_localization.rs:18:22}}
```

```rust
{{#include ../../../../../examples/12_localization.rs:32:37}}
```

`I18n::from_dir` reads the directory of `.ftl` files synchronously, through
`std::fs`. That is fine at startup — the catalog is loaded once before the
dispatcher runs, as in the example above — but `from_dir` must not be called from a
handler: the blocking read stalls a runtime worker thread. If translations have to
be reloaded while the bot runs, do it through `tokio::task::spawn_blocking`.

The values `t!` interpolates are not escaped: Fluent inserts them into the message
as they are. As long as the message goes out without `parse_mode` — which is the
default — that is safe. But once the bot sets `parse_mode` in `Defaults` or on the
call itself, a user name like `<b>` or `_` breaks the markup, or injects its own.
The options, in order of preference:

- set no `parse_mode` and build the markup as entities with `text!` — then both the
  translated text and the user's data are safe by construction;
- for HTML, pass the value as `Argument::html(value)`: it escapes `&`, `<`, `>` and
  `"` before the interpolation, that is `t!(i18n, "greeting", name =
  Argument::html(&user.first_name))`;
- for MarkdownV2, escape it yourself with `markdown::escape`.

The FSM and scene extensions are described in [State](state.md), the rest in
[Middleware](middleware.md).

## Your own extractor

Implement the `FromContext` trait: its `from_context(&Context)` method asynchronously
returns a value or a `Rejection`. After that the type can be a handler argument and
can be wrapped in `Option` and `Result`.
