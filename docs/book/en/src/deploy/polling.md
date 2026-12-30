# Long polling

With long polling the bot asks Telegram for new updates itself, through
`getUpdates`. No public address and no certificate are needed, so this mode works
both during development and in production. If the bot has an HTTPS address and you
want the lowest latency, see the [Webhook](webhook.md) chapter.

## Starting

```rust
{{#include ../../../../../examples/01_echo.rs:3:8}}
```

`run_polling` accepts a single bot, an array or a `Vec<Bot>`. Before the first
`getUpdates` the dispatcher does the same thing for every bot:

1. `getMe` — checks the token and compares the bot id with the one in the token.
   The result is available to handlers as `Data<BotUser>`.
2. `setMyCommands` for every command set, if `publish_commands::<C>()` or
   `publish_command_sets(...)` is configured. A `false` answer or an error stops
   the start-up.
3. Router start-up handlers (`Router::on_startup`).
4. `deleteWebhook` — polling and a webhook are mutually exclusive, so a previous
   registration is removed.

After that the dispatcher reads updates: `getUpdates` with `limit=100`,
`timeout=30` and `allowed_updates` taken from the router, so Telegram only sends
the kinds of updates that have at least one route. The list is collected
automatically, including routes of nested routers and scenes; a kind can be added
by hand with `Router::allow_updates`.

`run_polling` returns only after the dispatcher stops. Start-up, polling and
shutdown failures come back as `DispatcherError`; when there are several,
`DispatcherError::Multiple` keeps the first one in `source` and the rest in
`other_errors`.

## Offset, retries and backpressure

- **Offset.** Only a contiguous prefix of finished updates is confirmed: if
  update 5 is still running while 6 has finished, the confirmed offset is still 4.
  On shutdown the dispatcher confirms that offset with a separate `getUpdates`, so
  handled updates are not delivered twice, while an unfinished one is delivered
  again after a restart.
- **Retries.** A `429` waits for `retry_after` from the response; `5xx`, timeouts
  and retryable transport errors wait an exponential delay with jitter, capped at
  30 seconds. Any other `getUpdates` error stops polling and is returned to the
  caller.
- **Backpressure.** The concurrency limit bounds the number of active handlers.
  Polling can read further album parts or a `stopped_message_generation` update
  while handlers are active. It uses the last confirmed offset, skips duplicates,
  and bounds outstanding updates to one Telegram response.

## Graceful shutdown

`run_polling` installs the OS signal handler itself: `SIGINT` and `SIGTERM` on
Unix, `Ctrl+C` on Windows. The same function is available separately as
`shutdown_signal()`.

On a signal the dispatcher:

1. stops reading new updates;
2. waits for running handlers for at most `shutdown_timeout` (30 seconds by
   default), then cancels the rest;
3. confirms the offset;
4. runs router shutdown handlers (`Router::on_shutdown`).

Useful methods:

- `Dispatcher::shutdown_timeout(duration)` — how long to wait for handlers. Align
  it with `TimeoutStopSec` in [systemd](systemd.md) and `stop_grace_period` in
  Docker: the outer timeout has to be larger.
- `Dispatcher::shutdown()` — stop from code, for example from an administrative
  command handler.
- `Dispatcher::shutdown_requested()` — a future that resolves when the dispatcher
  stops (the former name `shutdown_signal()` is kept as `#[deprecated]` so that the
  method is not confused with the free `shutdown_signal()` function).
- `Dispatcher::shutdown_on_signal()` — a future that waits for an OS signal itself
  and calls `shutdown()`. This is the one
  `axum::serve(..).with_graceful_shutdown(..)` takes when your own HTTP server runs
  next to the bot: `shutdown_requested()` would not resolve there until `shutdown()`
  is called from code.
- `Dispatcher::run_polling_until(bots, future)` — use your own signal instead of
  the OS ones: a supervisor, a channel, a timer in tests.
- `Dispatcher::handler_timeout(duration)` — a limit for a single handler. Without
  it a stuck handler holds the shutdown until `shutdown_timeout`.

An unhandled handler error stops polling and is returned from `run_polling`. In
production that is almost never what you want, so register error observers — see
the [Errors](../concepts/errors.md) chapter:

```rust
{{#include ../../../../../examples/06_settings.rs:82:92}}
```

## Pending updates

`Dispatcher::drop_pending_updates(true)` passes `drop_pending_updates` to
`deleteWebhook` on start-up, and everything that piled up while the bot was down
is discarded by Telegram.

That is useful when old messages are pointless to handle: the bot answers button
presses, reminds about a meeting, confirms short-lived payments. If losing an
update is unacceptable, leave the flag off: Telegram keeps updates for up to 24
hours and delivers them after a restart.

## Concurrency

```rust
{{#include ../../../../../examples/06_settings.rs:63:73}}
```

- `Concurrency::per_chat(limit)` — the default is `per_chat(256)`. Up to `limit`
  updates run at the same time, but updates of one chat are processed strictly in
  order. For events without a chat the key is the user.
- `Concurrency::Sequential` — one update at a time. The simplest mode for a bot
  that writes to a shared file or to a database without transactions.
- `Concurrency::Unordered { limit }` — no ordering, only the overall limit.
- `Concurrency::keyed(limit, |ctx| ...)` — your own queue key. It is what the
  `GlobalUser` FSM strategy needs, when the order matters per user rather than per
  chat: `Concurrency::keyed(1_000, |ctx| ctx.sender().map(|user| user.id.0))`.

The concurrency limit also bounds how many updates the dispatcher holds in memory:
it never reads more than that.

## Several bots

One dispatcher serves any number of bots with a shared router:

```rust
{{#include ../../../../../examples/18_multibot.rs:33:45}}
```

Every bot can have its own dependencies:

```rust
{{#include ../../../../../examples/18_multibot.rs:17:31}}
```

- `bot_data(bot_id, value)` is visible only to the handlers of that bot and
  overrides a value of the same type from the shared `data`.
- The same bot twice is `DispatcherError::DuplicateBot`, an empty list is
  `DispatcherError::NoBots`.
- The `Bots` extractor adds and removes bots at runtime: `bots.add(bot)` checks
  the bot with `getMe`, publishes commands, runs start-up handlers and starts
  polling; `bots.remove(bot_id)` stops polling for that bot and runs its shutdown
  handlers. An error from such a bot is returned to the caller and does not stop
  the dispatcher — unlike an error from a bot passed to `run_polling`.

## Logs and tracing

The `tracing` subscriber is installed at the beginning of `main`:

```rust
{{#include ../../../../../examples/06_settings.rs:32:39}}
```

- `Router::layer(TracingMiddleware)` opens the span
  `update{update_id, kind, chat_id, user_id, outcome, elapsed_ms}`, and every Bot
  API request runs in a `request{method, attempts, outcome, elapsed_ms}` span
  inside it. The token, the request URL and message texts never reach the spans.
- Your own measurement is an ordinary middleware:

```rust
{{#include ../../../../../examples/06_settings.rs:75:80}}
```

- The `metrics` feature publishes counters and histograms for updates, requests,
  Bot API errors and flood waits through the `metrics` crate; the exporter is
  chosen by the application. Details and a ready Grafana dashboard are in the
  [Performance](../performance.md) chapter.

In a container and under systemd the logs go to stdout and stderr and end up in
journald or a log collector, so it is convenient to pick the format with an
environment variable: human-readable during development, JSON in production.
Levels are filtered by the usual `RUST_LOG`/`EnvFilter` of `tracing-subscriber`.

## Configuration from the environment

`Bot::from_env()` reads the token from `BOT_TOKEN`. When the variable is missing
or the value does not look like a token, it returns `BotFromEnvError` — neither
the token nor a part of it appears in the error text. The same holds for `Token`:
it is absent from `Debug`, `Display`, logs and HTTP client error messages.

When there is more than one variable, read them explicitly:

```rust
{{#include ../../../../../examples/06_settings.rs:41:54}}
```

The rest of the client settings come from the builder:

```rust
{{#include ../../../../../examples/06_settings.rs:56:61}}
```

- `defaults(..)` — default values for outgoing requests (`parse_mode`, link
  previews, `protect_content` and others).
- `retry(..)` — the number of attempts, backoff and jitter for retries.
- `timeout(..)` — the limit for a single HTTP request, 30 seconds by default.
- `api_url(..)` — your own Bot API server, see
  [Webhook](webhook.md#local-bot-api-server).
- `environment(Environment::Test)` — the Telegram test environment.

Next: [Docker](docker.md) for building an image and running in a container,
[systemd](systemd.md) for running as a service on the host.
