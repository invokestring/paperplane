# Keyboards and buttons

Four recipes: a reply keyboard and its removal, page-by-page pagination, typed
callback data and answering a press with a pop-up.

## A reply keyboard and its removal

A reply keyboard replaces the user's input field with a set of buttons: a press
sends the bot an ordinary text message. That is why the handler for a button is a
text filter, not a callback data one. Such a keyboard stays in the chat until the
bot sends `ReplyKeyboardRemove`, so an exit button is part of the design.

```rust
{{#include ../../../../../examples/recipes/reply_keyboard.rs}}
```

`buttons` adds one button per row and `adjust([2, 1])` regroups them: two buttons
in the first row, one per row afterwards. `resize_keyboard(true)` shrinks the
keyboard to its content, and `input_field_placeholder` hints at what is expected.

Pitfalls: button labels become part of your protocol — rename a button and
clients with the old keyboard still open will send the previous text, so the
`text_eq` filter stops matching. In groups a reply keyboard is shown to everyone,
so either add `selective(true)` or use inline buttons.

See also: [Filters](../concepts/filters.md),
[Asking the user for data](sharing.md).

## Page-by-page pagination

A long list does not fit into one message. `Pagination` computes the number of
pages and the item range of the current one, and `InlineKeyboard::pagination`
appends a row of arrows — only the ones that exist. Turning a page edits the same
message instead of sending a new one.

```rust
{{#include ../../../../../examples/recipes/inline_pagination.rs}}
```

`Pagination::page` clamps the number into the valid range, so a button from an
old message cannot walk off the end of the list. The page number travels inside
the callback data, so nothing is stored anywhere and it survives a restart.

Pitfalls: always call `callback.answer()`, otherwise the user is left with a
spinner on the button forever. Telegram answers `message is not modified` when
the new text equals the old one — which is why the page number is part of the
message text.

See also: [Router and handlers](../concepts/router-and-handlers.md).

## Typed callback data

Callback data is 64 bytes of string, and parsing it by hand gets old fast.
`#[derive(CallbackData)]` turns a struct into such a string and back, while the
`callback::<T>()` filter only lets through presses that parse into `T` and hands
the ready value to the handler.

```rust
{{#include ../../../../../examples/recipes/typed_callback.rs}}
```

The prefix from `#[callback(prefix = "rate")]` separates this type from every
other one: foreign presses simply do not match the filter and go to another
route. The keyboard is assembled with `build()?`, so data that does not fit into
64 bytes becomes an error at build time rather than a truncated button.

Pitfalls: never put secrets or untrusted identifiers into callback data — the
user can see it and can send anything back. Check permissions in the handler
instead of assuming that only the right people ever saw the button.

See also: [Filters](../concepts/filters.md),
[Extractors and data](../concepts/extractors.md).

## Answering a press with a pop-up

Sometimes the answer to a press should not stay in the chat history: a promo
code, a hint or a warning is better shown as a window on top of the interface.
`show_alert(true)` turns the callback answer into a modal dialog, with no new
message and no edit.

```rust
{{#include ../../../../../examples/recipes/callback_alert.rs}}
```

`cache_time` asks the client not to come back to the bot for the same answer. For
simple buttons without fields `callback_data_eq` is enough: no type required.

Pitfalls: the answer text is limited to 200 characters, and the press itself
lives for about a minute — Telegram answers `query is too old` for a stale
`callback_query_id`. So answer first and do the slow work afterwards.

See also: [Errors](../concepts/errors.md), [Testing](../testing.md).
