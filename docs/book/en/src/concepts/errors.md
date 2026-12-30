# Errors

paperplane does not swallow errors: every one of them has a path to the code that
decides what to do about it. This chapter describes that path.

## Handler errors

A handler returns `HandlerResult` — `Result<(), HandlerError>`, where `HandlerError`
is `Box<dyn std::error::Error + Send + Sync>`. That is why the `?` operator accepts
any error: from the client, from the database, from the application's own type.

Your own errors are convenient to describe with `thiserror`:

```rust
{{#include ../../../../../examples/03_keyboards.rs:20:30}}
```

```rust
{{#include ../../../../../examples/03_keyboards.rs:97:104}}
```

If the item is missing, `shop.reserve(...)?` ends the handler before any request to
Telegram. The original error type is preserved: it can be reached through
`downcast_ref` and the `source()` chain.

The entry point uses `paperplane::Result<()>` with the same boxed error type, so `?`
in `main` works for environment, token and dispatcher errors. The alias lives at the
facade root and is deliberately kept out of the `prelude`: after
`use paperplane::prelude::*;` a plain `Result<T, E>` is still the standard one, and
the boxed type is spelled with its full path.

## An error or an answer to the user

Invalid user input is not a program error. The bot answers it itself and returns
`Ok(())`:

```rust
{{#include ../../../../../examples/04_fsm.rs:40:55}}
```

What is worth treating as an error is what the user cannot fix: a Telegram refusal, an
unreachable database, a broken invariant.

## Bot API errors

A request to Telegram returns `Result<T, paperplane::Error>`:

| `Error` variant | Cause |
| --- | --- |
| `Api` | Telegram rejected the request; inside is an `ApiError` with `code`, `description`, `parameters` |
| `Timeout` | The request did not finish within its timeout |
| `Transport` | A network or transport failure |
| `Encode`, `Decode` | The request could not be encoded or the response could not be parsed |
| `MissingResult` | Telegram reported success without a result |

Every variant carries a `method` — the Bot API method name; `Error::method()` returns
it without matching on the variant. `error.as_api()` returns `Option<&ApiError>`, and
`ApiError::kind()` returns the known cause:

| `ApiErrorKind` | When |
| --- | --- |
| `BotBlocked` | The user blocked the bot |
| `BotKicked` | The bot was removed from a group or a channel |
| `UserDeactivated` | The user account was deleted |
| `ChatNotFound` | The chat was not found |
| `MessageNotModified` | The edit does not change the message |
| `MessageToEditNotFound` | The message to edit was not found |
| `QueryTooOld` | The answer to a callback or inline query came too late |
| `NotEnoughRights` | The bot lacks rights in the chat |
| `Unauthorized` | The token is invalid |
| `RetryAfter` | The rate limit was exceeded, code 429 |
| `MigrateToChat` | The group became a supergroup |
| `Other` | Everything else |

The client retries a `429` itself after `retry_after` — see
[Bot and requests](bot-and-requests.md). `ApiError::retry_after()` and
`ApiError::migrate_to_chat_id()` give the response parameters.

Neither the token nor the request URL reaches an error text.

## Error handlers

`Router::error(filter, handler)` registers an error handler. It receives an
`ErrorEvent` and the same extractors an ordinary handler does:

```rust
{{#include ../../../../../examples/06_settings.rs:63:73}}
```

```rust
{{#include ../../../../../examples/06_settings.rs:82:92}}
```

- The `api_error(ApiErrorKind::BotBlocked)` filter finds a Telegram refusal of that
  kind anywhere in the cause chain.
- `any()` accepts every other error.
- Error handlers are checked in registration order, like ordinary routes.

`ErrorEvent` knows what happened and to which update:

| Method | Value |
| --- | --- |
| `error()` | The original error |
| `update()`, `update_id()` | The update it happened on |
| `user()`, `chat()` | The sender and the chat of the update |
| `context()` | The context of the failed route |

The rules:

- The error handler returned `Ok(())` — the error counts as handled and the update is
  done.
- The error handler returned `Err(Skip.into())` — the next matching error handler gets
  the error.
- The search goes from the router where the error happened up to its parents. Error
  handlers of sibling routers do not take part.
- The error handler failed itself — an `ErrorHandlingError` with both causes is
  returned outwards; error handlers are not invoked again.

Errors from filters, extractors and middleware reach error handlers too.

## What happens to an unhandled error

If no error handler accepted the error, it goes to whoever started the dispatcher:

| Update source | Outcome |
| --- | --- |
| `run_polling` | The dispatcher stops, `run_polling` returns `PollingRunError::Handler` |
| Webhook | HTTP 500 and a `tracing::error` record; Telegram will retry the delivery |
| `feed` | The error is returned from `feed` |

That is why a bot in production needs a general `error(any(), report)` handler on the
root router: it writes the error to the log and the bot keeps running.

## Panics and timeouts

A panic in a handler, a filter or middleware does not bring the process down. It
becomes an `ExecutionError::Panicked` error and travels the same path — into the error
handlers.

`Dispatcher::handler_timeout(duration)` limits how long a handler may run. When the
limit passes, the handler is cancelled and the update ends with an
`ExecutionError::TimedOut` error. There is no limit by default.

## Checking errors in tests

The fake Telegram from `paperplane-test` can answer a given method with an error, so
the error path is verified by an ordinary test — see [Testing](../testing.md).
