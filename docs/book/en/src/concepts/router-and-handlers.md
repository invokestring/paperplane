# Router and handlers

`Router` decides which handler receives an update. `Dispatcher` receives updates from
Telegram, builds a context for each one and hands it to the router.

## A route

A route is an update kind, a filter and a handler:

```rust
{{#include ../../../../../examples/01_echo.rs:10:17}}
```

The router method is named after the `Update` field in the Bot API: `message`,
`edited_message`, `callback_query`, `inline_query`, `pre_checkout_query`,
`chat_join_request`, `message_reaction`, `poll_answer` and so on — one method per
update kind. The `message` method sees only `message`: edited messages, channel posts
and business messages go to their own methods.

One router serves different update kinds:

```rust
{{#include ../../../../../examples/09_payments.rs:3:8}}
```

Besides the Bot API kinds there are three special methods:

- `media_group(filter, handler)` — a whole album as a single `MediaGroup` event;
- `unknown(filter, handler)` — updates of a kind the library does not know yet;
- `error(filter, handler)` — handler errors, see [Errors](errors.md).

## A handler

A handler is an `async fn` returning `HandlerResult`. Its arguments are
[extractors](extractors.md), up to 16 of them, in any order:

```rust
{{#include ../../../../../examples/03_keyboards.rs:97:104}}
```

`Ctx<E>` is the event together with the bot. It derefs to the event and adds
shortcuts that fill in the chat, the topic, the business connection and the message
id:

| Shortcut | What it does |
| --- | --- |
| `msg.answer(text)` | A new message in the same chat |
| `msg.reply(text)` | A reply to the incoming message |
| `msg.copy_to(chat)`, `msg.forward(chat)` | Copy and forward |
| `msg.answer_photo(...)`, `msg.answer_media_group(...)`, `msg.answer_invoice(...)` | The rest of the `send*` methods |
| `msg.react()` | A reaction on the message |
| `msg.delete()`, `msg.pin()` | Deleting and pinning |
| `callback.answer()` | `answerCallbackQuery` |
| `callback.edit_text(text)`, `callback.edit_reply_markup()` | Editing the message with the button |
| `query.answer(results)` | Answering an inline query |
| `request.approve()`, `request.decline()` | Chat join requests and `pre_checkout_query` |

A shortcut returns the same `Request` a `Bot` method does: optional parameters go
through setters, and the request is sent on `.await`. Methods without a shortcut are
reachable through `msg.bot()`.

An error leaves a handler through the `?` operator — any type implementing
`std::error::Error` will do.

## Route order

A router checks the routes of the matching update kind in registration order. The
first route whose filter matches receives the update; the rest are not called:

```rust
{{#include ../../../../../examples/05_formatting.rs:18:23}}
```

Here `/order` and `/report` stand above the general `text()`, otherwise the text route
would swallow the commands.

If no filter matched, the update stays unhandled — that is the regular
`RouteOutcome::Unhandled` outcome, not an error. A handler can also give the update up
after its filter matched: `return Err(Skip.into())` resumes the search at the next
route.

The flip side of "the first match wins": a broad filter placed above silently
devalues everything registered below it. A `Router::new()` whose first line is
`.message(any(), handler)` makes the router's remaining message routes dead, and
the message routes of every child router attached with `include` dead as well.
Nothing warns about it — an unreachable route looks exactly like a route whose
filter never matched. So `any()` goes last, and unreachability is caught by a
test: the [test kit](../testing.md) shows which handler answered. A broad route
that has to come first must hand control back explicitly with
`return Err(Skip.into())`.

## Nested routers

A large bot is easier to split into modules, each with its own router. `include`
attaches a child router, `filter` puts a shared filter on the whole subtree:

```rust
{{#include ../../../../../examples/06_settings.rs:63:73}}
```

```rust
{{#include ../../../../../examples/06_settings.rs:94:128}}
```

Only the users in `ADMINS` reach `/stats`; for everyone else the `admin` subtree does
not exist. The traversal order is: the router's own routes first, then the child
routers in `include` order.

## Dispatcher

`Dispatcher` connects the router with an update source and with shared data:

```rust
{{#include ../../../../../examples/11_testing.rs:124:131}}
```

| Method | Purpose |
| --- | --- |
| `data(value)` | A shared dependency for the `Data<T>` extractor |
| `bot_data(bot_id, value)` | A dependency for one bot only |
| `extension(ext)` | An extension: FSM, scenes, localization, business connections |
| `concurrency(policy)` | How many updates run at once and in what order |
| `handler_timeout(duration)` | The time limit for one handler |
| `media_group_timeout(duration)` | How long to wait for the remaining album parts |
| `publish_commands::<C>()` | Publishing the command menu at startup |
| `drop_pending_updates(true)` | Skip the updates that piled up before startup |
| `shutdown_timeout(duration)` | How long to wait for handlers on shutdown, 30 seconds by default |

Running it:

- `run_polling(bot)` — long polling, see [Long polling](../deploy/polling.md). Instead
  of a single bot you can pass an array, and one dispatcher will serve several bots.
- `run_webhook(bot, webhook)` and `webhook(bot, url)` — the webhook, see
  [Webhook](../deploy/webhook.md).
- `feed(bot, update)` — feeding a single update by hand; the tests are built on it.

The dispatcher derives `allowed_updates` from the registered routes itself: Telegram
sends only the update kinds that have handlers.

## Startup and shutdown

`Router::on_startup(handler)` and `Router::on_shutdown(handler)` register lifecycle
handlers. They receive a `LifecycleContext` instead of an update, so `Bot` and
`Data<T>` are available to them but the event is not. An error in `on_startup`
cancels the startup; every `on_shutdown` handler runs even if one of them fails.

On a shutdown signal (`Ctrl+C`, and `SIGTERM` on Unix) the dispatcher stops reading
updates, waits for the running handlers within `shutdown_timeout` and calls
`on_shutdown`.
