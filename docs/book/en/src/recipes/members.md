# Chat members

Three recipes about who is in a chat: welcoming new members, reacting to the bot
itself being added and screening join requests.

## Welcoming new members

When someone joins a group, Telegram sends a service message with a
`new_chat_members` field. The `content(ContentType::NewChatMembers)` filter picks
such messages and the `Vec<User>` extractor hands over the list of arrivals —
there can be several at once.

```rust
{{#include ../../../../../examples/recipes/welcome_member.rs}}
```

Bots end up in that list too, so they are worth filtering out: there is no point
greeting somebody else's bot. When nobody is left after filtering, the handler
simply does nothing.

Pitfalls: in large groups Telegram stops sending join service messages — there
you need the `chat_member` observer and administrator rights. The service message
itself is visible to everyone, so keep the greeting in the chat short and send
the details in private.

See also: [Filters](../concepts/filters.md),
[Extractors and data](../concepts/extractors.md).

## The bot was added to a chat or removed from it

The `my_chat_member` observer receives status changes of the bot itself. It is
the only reliable way to learn that the bot was added to a group: you can say
hello right away and list the commands, and on removal drop the chat from your
database.

```rust
{{#include ../../../../../examples/recipes/my_chat_member.rs}}
```

The `chat_member_transition(ChatMemberTransitions::JOIN)` filter compares the old
and the new status and only matches the "not a member → member" transition;
`ChatMemberTransitions::LEAVE` is the opposite and `ChatMemberTransitions::PROMOTED`
fires on a rights upgrade. The flags combine with `|`.

Pitfalls: `my_chat_member` also arrives for private chats — when a user blocks
and unblocks the bot. Do not confuse it with `chat_member`, which watches the
other members and requires the bot to be an administrator. It is worth checking
the rights in `new_chat_member` before the first request into the chat: the bot
may have been added without permission to post.

See also: [Filters](../concepts/filters.md),
[Bot infrastructure](infrastructure.md).

## Join requests

When a group requires approval, an administrator bot can handle the requests
itself. `Ctx<ChatJoinRequest>` knows the request, so `approve()` and `decline()`
take no parameters, and `user_chat_id` lets the bot write to the user in private
even before they have written to the bot.

```rust
{{#include ../../../../../examples/recipes/join_request.rs}}
```

The check lives in its own function, which makes it easy to replace with your
own: a captcha, a database lookup, a language restriction.

Pitfalls: `user_chat_id` only works inside this update and only while the request
is still pending — send the private message right away. A declined user can
apply again; to shut the door for good use `ban_chat_member`. The `bio` field is
not always present, which is why the check works with an `Option`.

See also: [Bot and requests](../concepts/bot-and-requests.md),
[Errors](../concepts/errors.md).
