# Performance

This chapter is about the knobs paperplane actually has: how many updates run in
parallel, how the bot stays within Telegram's limits, and what can be measured instead
of guessed.

## Update concurrency

`Dispatcher::concurrency(policy)` sets how many updates are handled at once and in
what order:

```rust
{{#include ../../../../examples/06_settings.rs:63:73}}
```

| `Concurrency` | Behaviour |
| --- | --- |
| `Concurrency::per_chat(limit)` | Up to `limit` updates at once, but the updates of one chat run one after another. The default is `per_chat(256)` |
| `Concurrency::Unordered { limit }` | Up to `limit` at once with no ordering inside a chat |
| `Concurrency::Sequential` | One update at a time |
| `Concurrency::keyed(limit, key)` | Like `per_chat`, but your function computes the queue key |

`per_chat` is the default for correctness rather than speed: dialog steps, counters
and message edits in one chat cannot interleave. The key includes the bot, so several
bots in one dispatcher do not share queues. When a chat cannot be determined (an
inline query, for instance), the sender becomes the key.

`Unordered` makes sense for handlers with no per-chat state — a bot that only forwards
events into an external system, say. `Sequential` is for debugging.

`Dispatcher::handler_timeout(duration)` limits a single handler: when the limit passes
the handler is cancelled and the update ends with an `ExecutionError::TimedOut` error
(see [Errors](concepts/errors.md)). There is no limit by default, so a hung request to
an external service holds a queue slot until the request's own timeout fires.

## Telegram limits

Telegram limits how often a bot may send, and exceeding the limit arrives as a `429`
response with `retry_after`. The client retries such a request itself (see
[Bot and requests](concepts/bot-and-requests.md)), but waiting for the refusal is not
mandatory: the `throttle` feature makes the bot keep the limits on its own side.

```rust
{{#include ../../../../examples/19_broadcast.rs:37:49}}
```

`Throttle::new()` (and `Throttle::default()`) takes the limits from the Telegram
documentation:

| Limit | Default | Setter |
| --- | --- | --- |
| All messages from the bot | 30 per second | `global` |
| One chat | 1 per second | `chat` |
| Group, supergroup, channel | also 20 per minute | `group` |
| Paid broadcast (`allow_paid_broadcast`) | 1000 per second | `paid_broadcast` |

Any value is given as `Rate::per_second(n)` or `Rate::per_minute(n)`.

- The limits apply to methods that send messages into a chat: `send*`,
  `forwardMessage(s)`, `copyMessage(s)`. An album and a batch forward count by the
  number of messages. `sendChatAction`, drafts, edits, deletes and reads are not
  delayed.
- A request waits for its turn inside `.await`; the messages of one chat leave in the
  order they were sent, and a busy chat does not hold up the others.
- Answers to queries (`answerCallbackQuery`, `answerInlineQuery` and the other
  `answer*` methods) count towards the global limit but skip the queue: a broadcast
  will not make a user wait for the reaction to their button press.

## Broadcasts

A broadcast is the main source of load the bot creates itself. `Broadcast` walks a
list of chats with the given concurrency and returns a report: delivered, blocked the
bot, failed.

```rust
{{#include ../../../../examples/19_broadcast.rs:16:35}}
```

`concurrency(10)` is the number of simultaneous sends; the limits are still kept by
the throttle. A checkpoint is written to the `Storage` after every answer, so a
finished broadcast is not repeated after a restart.

## Observability

What happens in production is the best thing to measure.

- `TracingMiddleware` opens an `update{update_id, kind, chat_id, user_id, outcome,
  elapsed_ms}` span, and every Bot API request runs in a `request{method, attempts,
  outcome, elapsed_ms}` span inside it.
- The `metrics` feature publishes metrics through the `metrics` crate:
  `paperplane_updates_total`, `paperplane_update_duration_seconds`,
  `paperplane_handler_duration_seconds`, `paperplane_requests_total`,
  `paperplane_request_duration_seconds`, `paperplane_api_errors_total`,
  `paperplane_flood_wait_total` and `paperplane_flood_wait_seconds`. Chat and user ids
  are not used as labels.
- A ready Grafana dashboard lives in the repository: `examples/grafana/paperplane.json`.

## The webhook load test

The repository carries its own load test: it starts a webhook server as a separate
process on `127.0.0.1` and sends it updates on a schedule over keep-alive connections.
The handler answers every message through `WebhookReply`, so update parsing, the
secret, routing, the handler and response serialization are all exercised.

```sh
cargo xtask load
cargo xtask load --rate 20000 --seconds 60 --connections 128
```

The defaults are 10,000 updates per second for 30 seconds after a 3-second warmup over
64 connections. The JSON report is written to `target/load/webhook.json` and holds the
throughput, the latency measured from the scheduled send time (so a lagging generator
cannot hide latency), the service time from the actual send to the answer, and the
server's resident memory before the load, at the peak and at the end. A run counts as
passed with no failures and at least 95% of the target rate.

The result of a local run at 10,000 updates per second:

| Run | Result |
| --- | --- |
| 30 seconds | 300,000 updates, no failures |
| 120 seconds | 1,200,000 updates, no failures |
| Service time | p99 2.18 ms |
| Server memory (before / peak / end) | 9 / 17 / 14 MiB, no growth |

## Benchmarks

Two sets of `divan` microbenchmarks measure what the library does on every update.

Update parsing (`crates/paperplane-types/benches/parse_update.rs`):

```sh
cargo bench -p paperplane-types --bench parse_update -- --test
cargo xtask bench
```

Local medians (2026-11-10, `x86_64-pc-windows-msvc`, rustc 1.98.1, AMD Ryzen 7 5700X,
1000 samples of 100 iterations):

| Case | Median |
| --- | ---: |
| `callback_query` | 1.652 µs |
| `photo` | 4.411 µs |
| `text` | 3.342 µs |
| `unknown` | 541.7 ns |

Routing (`crates/paperplane-dispatch/benches/dispatch.rs`) measures the real `Router`
and `Dispatcher::feed` with `Ctx<Message>` and a `text_eq` filter, one update per
iteration, single-threaded runtime, no I/O:

```sh
cargo bench -p paperplane-dispatch --bench dispatch -- --test
cargo xtask bench dispatch
```

A local run from 2026-11-11 on the same machine:

| Case | Median | Updates/s at the median | Allocations per update |
| --- | ---: | ---: | ---: |
| `Router`, 1 route | 5.754 µs | 173,700 | 9 |
| `Router`, first of 100 | 5.559 µs | 179,800 | 9 |
| `Router`, last of 100 | 13.97 µs | 71,550 | 108 |
| `Router`, no match among 100 | 8.28 µs | 120,700 | 102 |
| `Dispatcher::feed`, last of 100 | 16.43 µs | 60,860 | 112 |

These numbers are an initial local measurement. They are not a threshold for other
hardware, another compiler or different sampling parameters: `cargo xtask bench`
compares the result with the baseline in `benches/baselines/<target>.json` and warns
on a deviation above 10%, but the warning does not fail the build — measurement noise
and a change of hardware need a human to look.

Both benchmark sets are part of `cargo xtask ci --full`.

## What follows from this

- Routing and update parsing cost microseconds, while a single request to Telegram
  costs tens of milliseconds. The bottleneck is almost always the network and the
  limits, not the routing.
- Since 1.2, the router indexes exact text, callback data and case-sensitive
  command filters. Registration order still decides which handler runs first.
  Outer event middleware still sees every candidate. For custom filters, group
  routes under a shared filter to skip an entire subtree on a miss.
- Heavy work does not belong inside a handler that holds the chat's queue: hand it to
  a background task and leave the handler with the answer to the user.
- For long operations set a `handler_timeout` and an action indicator
  (`ChatActionMiddleware`), so that a hung external service does not look like the bot
  going silent.
