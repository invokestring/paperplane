# Bot infrastructure

Five recipes about the scaffolding around handlers: shared dependencies,
middleware, the "typing" indicator, handling a block and replying straight from
the webhook.

## Shared data through `Data<T>`

A database, an HTTP client and a cache have no business living in a global.
`Dispatcher::data` puts a value into the context and the `Data<T>` extractor
pulls it out in any handler — by type, without names and without singletons.

```rust
{{#include ../../../../../examples/recipes/shared_data.rs}}
```

The value lives in an `Arc`, so `Data<T>` is cheap to clone, while `T` has to be
`Send + Sync` and mutate itself: through atomics, as here, or through tokio's
`Mutex` and `RwLock`.

Pitfalls: the type is the key. Two different `Data<String>` values cannot be told
apart, so wrap them in your own newtypes. When a dependency is not registered the
handler fails with `MissingData` — visible on the very first update rather than
in production a month later.

See also: [Extractors and data](../concepts/extractors.md).

## Middleware: skipping stale updates

After a long outage Telegram hands over the accumulated queue, and the bot starts
answering questions asked yesterday. Middleware sees an update before the filters
and can refuse to pass it on: here the layer looks at the message date and
returns `Skip` when it is older than ten minutes.

```rust
{{#include ../../../../../examples/recipes/ignore_old_updates.rs}}
```

`layer` attaches middleware to a whole router, ahead of the route filters;
`Next::run` continues the processing, while `Err(Skip.into())` tells the router
that the update is none of its business and the dispatch ends as `Unhandled`.

Pitfalls: in production such a layer belongs on the root router — on a nested one
it only filters that router's routes while the sibling routers still get the
update. The date comes from Telegram in seconds and depends on the server clock,
so a threshold of a few seconds is unreliable. The alternative is
`drop_pending_updates(true)` when registering the webhook, which drops the queue
on Telegram's side.

See also: [Middleware](../concepts/middleware.md),
[Long polling](../deploy/polling.md).

## A "typing" indicator on a slow handler

While the bot is assembling a report, the user sees nothing happening. Telegram
shows the "typing" status for five seconds, so it has to be repeated.
`Handler::with` attaches `ChatActionMiddleware` to a single handler: the status
goes out immediately, refreshes every 4.5 seconds and stops as soon as the
handler is done.

```rust
{{#include ../../../../../examples/recipes/typing_action.rs}}
```

Instead of `ChatAction::Typing` there are `UploadPhoto`, `UploadDocument`,
`RecordVoice` and the rest — pick the one that matches what the user will get.
For a whole router there is `event_layer(ChatActionMiddleware::new(..))`.

Pitfalls: the status is not sent to channels or direct message chats — the
middleware knows that and simply does nothing there. If the status request fails,
the handler is aborted with `ChatActionError`: the status is part of the work, not
a background task. Write tests that involve waiting on a paused clock.

See also: [Middleware](../concepts/middleware.md),
[Testing](../testing.md).

## A user blocked the bot

A broadcast always runs into people who blocked the bot. That error does not mean
something is broken: instead of logging a stack trace, remember the user and stop
writing to them. An error handler with the
`api_error(ApiErrorKind::BotBlocked)` filter catches exactly this case.

```rust
{{#include ../../../../../examples/recipes/blocked_user.rs}}
```

`ErrorEvent` knows the update the error grew out of, so `error.user()` returns
the person the bot failed to reach. The handler returns `Ok(())`: the error is
handled and the update counts as served.

Pitfalls: an error handler covers its own subtree of routers, so attach it where
this reaction belongs. Other Bot API errors do not pass this filter — add
`error(any(), ..)` for everything else or they surface out of the dispatcher. It
is worth clearing the blocked flag on a successful answer: people do come back.

See also: [Errors](../concepts/errors.md).

## Replying straight from the webhook

A webhook lets you return a single Bot API request in the body of the HTTP
response, and Telegram performs it without a separate round-trip. The
`WebhookReply` extractor makes that transparent: `reply.send(request)` puts the
request into the response when it can and sends it the ordinary way when it
cannot.

```rust
{{#include ../../../../../examples/recipes/webhook_reply.rs}}
```

The same handler works both under long polling and under a webhook: without a
webhook `WebhookReply` simply performs the request. That is why the recipe's test
sees an ordinary `sendMessage`.

Pitfalls: only one request fits into the response — the second and later ones go
the ordinary way, so the order ends up different from the code. The result of
such a request never comes back to the bot: there is no way to learn the
`message_id` of the sent message. It does not work for requests that upload
files.

See also: [Webhook](../deploy/webhook.md),
[Performance](../performance.md).
