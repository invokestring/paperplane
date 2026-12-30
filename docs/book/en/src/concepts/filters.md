# Filters

A filter decides whether an event belongs to a route. It is the first argument of a
router method: `Router::new().message(filter, handler)`.

## Built-in filters

Every built-in filter is a function from `paperplane::prelude`.

| Filter | Event | Matches when |
| --- | --- | --- |
| `any()` | any | Always |
| `text()` | `Message` | The message has text |
| `text_eq(s)`, `starts_with(s)`, `contains(s)` | `Message` | The text equals, starts with, or contains the string |
| `regex(pattern)` | `Message` | The text matches the regular expression |
| `command(name)` | `Message` | The message is the `/name` command |
| `commands::<C>()` | `Message` | The message is one of the commands of enum `C` |
| `deep_link()` | `Message` | `/start` with a parameter |
| `content(kind)` | `Message` | Content of the given `ContentType` |
| `has_entity(kind)` | `Message` | The text or the caption has an entity of that kind |
| `forwarded()`, `is_reply()` | `Message` | A forwarded message, a reply to a message |
| `successful_payment()` | `Message` | A successful payment message |
| `guest()`, `ephemeral()` | `Message` | A guest message and an ephemeral message |
| `from_users(ids)` | any with a sender | The sender is in the list |
| `in_chats(ids)` | any with a chat | The chat is in the list |
| `chat_type(kind)` | any with a chat | A chat of the given type |
| `callback::<T>()` | `CallbackQuery` | The callback data parses into type `T` |
| `callback_data_eq(s)`, `callback_prefix(s)` | `CallbackQuery` | The callback data equals or starts with the string |
| `chat_member_transition(ChatMemberTransitions::JOIN)` | `ChatMemberUpdated` | A member joined, left (`LEAVE`) or was promoted (`PROMOTED`) |
| `api_error(kind)` | `ErrorEvent` | A Bot API error of the given kind |
| `state(S::Variant)`, `state_in::<S>()`, `no_state()` | any | The FSM state, see [State](state.md) |

Text filters look at `text` only — not at a media caption — and are case-sensitive.
`has_entity` is the only one that also looks into `caption_entities`.

## Combining

Filters combine with the `&`, `|` and `!` operators:

```rust
{{#include ../../../../../examples/04_fsm.rs:15:21}}
```

`state(Signup::Name) & text()` matches when the user is in the `Signup::Name` state
and sent text. Another example — a command for administrators only:

```rust
{{#include ../../../../../examples/21_moderation.rs:5:9}}
```

`&` checks the right side only if the left side matched, `|` stops at the first
match, `!` inverts the result.

## Filters that pass data on

Some filters do not only answer yes or no, they also hand the handler the parsed
result. `commands::<Command>()` passes the parsed command:

```rust
{{#include ../../../../../examples/02_commands.rs:14:34}}
```

`callback::<Buy>()` parses callback data into a struct:

```rust
{{#include ../../../../../examples/03_keyboards.rs:6:11}}
```

```rust
{{#include ../../../../../examples/03_keyboards.rs:72:76}}
```

The `buy` handler receives `Buy` as an argument — see [Extractors](extractors.md). A
press of a button carrying somebody else's callback data does not touch this route.
A condition on the contents is added with
`callback::<Buy>().when(|buy| buy.quantity > 0)`.

`regex` (the `Captures` extractor with the expression's groups), `deep_link` (the
`DeepLink` extractor) and `command` (the `CommandMatch` extractor) work the same way.

## A filter for the whole router

`Router::filter` puts a filter on the router together with everything nested in it:

```rust
{{#include ../../../../../examples/06_settings.rs:63:73}}
```

If the filter did not match, the whole subtree is skipped.

## Your own filters

The simplest filter is a closure or function of type `Fn(&Event) -> bool`. It can be
passed to the router directly. To combine a closure with the operators, wrap it in
`filter_fn(...)`.

A filter that needs asynchronous work or access to the context implements the
`Filter<E>` trait. Its `check(&self, event, context)` method returns
`FilterOutcome::Matched(extensions)`, `FilterOutcome::Rejected` or an error. Values
put into `extensions` become available to the handler of that route — that is how the
built-in filters with data work.

A filter error is not treated as a mismatch: it goes into the regular error handling.

## A filter or a check in the handler

A filter answers the question "whose update is this". A check on the contents that the
user has to be told about is better left in the handler:

```rust
{{#include ../../../../../examples/04_fsm.rs:40:55}}
```

A non-numeric age is no reason to skip the route: the bot answers with a hint and the
state stays as it was.
