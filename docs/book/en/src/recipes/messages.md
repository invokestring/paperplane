# Working with messages

Five recipes: editing in place, deleting, pinning, forwarding with a copy and
mentions in a reply.

## Editing a message in place

A counter, a cart, the status of a task — all of these update inside one message
rather than producing a new one on every press.
`Ctx<CallbackQuery>::edit_text` already knows the chat and the `message_id` of
the pressed button, and `reply_markup` on the same request updates the keyboard.

```rust
{{#include ../../../../../examples/recipes/edit_message.rs}}
```

The current value travels in the callback data of the new button, so no state is
stored anywhere: every message knows what will happen when it is pressed.

Pitfalls: Telegram answers `message is not modified` when both the new text and
the keyboard equal the old ones — in this recipe the text always changes. A bot
cannot edit messages older than 48 hours, and a deleted message produces
`message to edit not found`.

See also: [Errors](../concepts/errors.md),
[Keyboards and buttons](keyboards.md).

## Deleting messages

A cleanup command deletes both the replied-to message and the command itself, so
no traces are left in the chat. `msg.delete()` is a shortcut for the current
message; for someone else's you need `delete_message` with a `message_id`.

```rust
{{#include ../../../../../examples/recipes/delete_messages.rs}}
```

Without a reply the recipe deletes only the command: the `if let` is the whole
branching.

Pitfalls: only messages younger than 48 hours can be deleted; in groups the bot
needs the `can_delete_messages` right or it gets `not enough rights`. A bot can
always delete its own message in a private chat, but never someone else's there.

See also: [Errors](../concepts/errors.md).

## Pinning a message

Pinning notifies every member by default, which is too much for housekeeping
pins. `disable_notification(true)` makes it quiet. Unpinning everything is
simpler than looking up the previous `message_id`.

```rust
{{#include ../../../../../examples/recipes/pin_message.rs}}
```

Pitfalls: groups and channels require the `can_pin_messages` and
`can_edit_messages` rights respectively; in a private chat no rights are needed.
`unpin_all_chat_messages` removes every pin rather than the last one — when a
chat has several pinned messages, use `unpin_chat_message` with a specific
`message_id`.

See also: [Chat members](members.md).

## Forwarding and copying

A forward keeps the authorship and the link to the original message; a copy does
not. They are different tools: an archive is better served by a forward, while
an anonymous repost needs a copy.

```rust
{{#include ../../../../../examples/recipes/forward_and_copy.rs}}
```

The shortcuts `msg.forward(chat)` and `msg.copy_to(chat)` work on the current
message; for someone else's message use `forward_message` and `copy_message`
with a `message_id`, as here.

Pitfalls: forwarding out of a chat with protected content is forbidden and
Telegram answers with an error. `copy_message` returns a `MessageId`, not a
`Message`: the bot never learns the content of the copy. A quiz poll can only be
copied if the bot knows the correct answer.

See also: [Bot and requests](../concepts/bot-and-requests.md).

## A mention in a reply

An `@username` mention does not work for everyone: a username may not exist. A
`tg://user?id=…` link always does, and `UserExt::mention()` builds one out of the
user's name and identifier.

```rust
{{#include ../../../../../examples/recipes/reply_with_mention.rs}}
```

`text!` composes an existing `StyledText` with new parts, so the answer is built
conditionally without branching into two different messages.

Pitfalls: a mention does not create a notification when the user has never seen
the bot and the chat — Telegram decides that on its own. `full_name()` joins the
first and last name and returns an empty string when neither exists, so it is
worth substituting something of your own for the link label.

See also: [Text and formatting](text.md),
[Extractors and data](../concepts/extractors.md).
