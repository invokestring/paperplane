# Middleware

Middleware is code that runs around the handling of an update: before the handler,
after it, or instead of it. Middleware is how logging, measurements, access checks
and transactions are done.

## A function as middleware

Middleware is an `async fn` that receives a `Context` and a `Next`. Calling
`next.run(ctx)` passes control on — to the next layer or to the handler:

```rust
{{#include ../../../../../examples/06_settings.rs:75:80}}
```

`from_fn` turns the function into a layer and `Router::layer` attaches it:

```rust
{{#include ../../../../../examples/06_settings.rs:63:73}}
```

What middleware can do:

- run code before and after `next.run(ctx)`;
- skip `next.run` and return its own result — the handler then never runs;
- put a value into the context before the call: `ctx.extensions_mut().insert(value)`
  makes it available to the handler through `Data<T>`;
- look at the result: `Ok(())`, a handler error, or `Skip` if no route matched.

Layers run in registration order: the first one attached is entered first and left
last.

## Four attachment points

| Router method | When it runs |
| --- | --- |
| `layer` | For every update, before the router's own filters |
| `inner_layer` | After the router's filters, around its routes and nested routers |
| `event_layer` | Around every route, before its filter |
| `inner_event_layer` | Only when the route filter matched, around the handler |

How to choose:

- measurements, tracing, a log of every update — `layer`;
- anything that must run only for updates that passed the router filter (an
  administrators subtree, for instance) — `inner_layer`;
- anything that must run only when a handler is actually invoked (a transaction, a
  "typing" indicator) — `inner_event_layer`.

A layer applies to its own router and to everything nested in it. Route-level layers
are inherited from parent routers and also wrap error handlers.

A `layer` on the root router also surrounds error handling: the `Router::error`
handler runs before `next.run` returns control to the layer.

## Built-in middleware

- `TracingMiddleware` opens an `update` span with the fields `update_id`, `kind`,
  `chat_id`, `user_id`, `outcome` and `elapsed_ms`. Bot API requests made by the
  handler end up inside that span. Attach it as `layer(TracingMiddleware)`.
- `CallbackAnswerMiddleware` answers a `callback_query` with an empty
  `answerCallbackQuery` if the handler did not answer itself, so the user is not left
  with a spinning button. `Dispatcher` attaches it by default. When calling a
  `Router` directly, attach it as `layer(CallbackAnswerMiddleware)`.
- `ChatActionMiddleware::new(action)` shows an action indicator ("typing", "sending
  photo") while the handler works and refreshes it on a timer; `interval(duration)`
  sets the period. For a single route the same thing is done by
  `handler.with(ChatAction::Typing)` at registration time.

`TracingMiddleware` and `ChatActionMiddleware` are attached explicitly. Callback
answers and tracing follow these rules:

- `Dispatcher::callback_autoanswer(false)` disables automatic answers. In this
  mode the handler sends its own answer on each required branch. Successful
  manual answers and explicitly attached layers still produce only one answer;
- `tracing` without `TracingMiddleware` gives only the `request{method}` span that
  the client opens for every Bot API call. The `update{..}` span with `update_id`,
  the update kind and the outcome appears only together with the layer, so until it
  is attached the requests in the log are not grouped per update.

## Your own middleware type

When a layer needs settings of its own, implement the `Middleware` trait for your
struct: its `handle(&self, context, next)` method works exactly like the function
passed to `from_fn`.

## Extensions

An extension is a ready bundle of middleware, data and lifecycle handlers. It is
attached with a single `Dispatcher::extension` call:

```rust
{{#include ../../../../../examples/17_scenes.rs:72:76}}
```

| Extension | What it adds |
| --- | --- |
| `FsmExtension` | The state storage and the `Fsm<S, D>` extractor |
| `SceneRegistry` | Scenes and the `Scenes` and `WizardSteps` extractors |
| `I18n` | Localization and the `I18n` extractor |
| `BusinessConnections` | Business connection tracking and the `Business` extractor |

Your own extension implements the `Extension` trait: its `register(self, router, data)`
method receives the router and the data store and returns the router with the added
layers.

## Middleware or a filter

A filter picks a route and has no side effects. Middleware wraps the execution.
Restricting access to a group of commands is simpler with a router filter
(`Router::filter(from_users(ADMINS))`), while measuring time or opening a transaction
belongs in a layer.
