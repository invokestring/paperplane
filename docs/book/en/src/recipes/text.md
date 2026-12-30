# Text and formatting

Four recipes about text: building markup without escaping, long messages, reading
the markup of an incoming message and permanent links.

## A formatted card

Telegram accepts markup in two ways: as a string with a `parse_mode` (and then
everything that came from a user has to be escaped) or as a list of entities.
`text!` builds the text together with its entities, so `<`, `>`, `&` and `_` stay
ordinary characters — there is nothing to escape.

```rust
{{#include ../../../../../examples/recipes/rich_text.rs}}
```

The helpers `bold`, `italic`, `code`, `link`, `quote`, `expandable_quote` and the
rest nest inside each other and count lengths in UTF-16 code units, as the Bot
API requires — emoji and non-Latin text do not shift the offsets.
`user.mention()` produces a `tg://user?id=…` link that works for users without a
username too.

Pitfalls: `code` and `pre` accept text only — you cannot nest a link inside them,
that is a Telegram limitation. A `parse_mode` can still be set on the request if
you really need one, but then escaping is your responsibility again.

See also: [Bot and requests](../concepts/bot-and-requests.md).

## A long text in parts

A message is limited to 4096 UTF-16 code units. `split_text` cuts the text on
line and word boundaries and carries the entities into the right part — a heading
will not be bold in one half and plain in the other.

```rust
{{#include ../../../../../examples/recipes/long_text.rs}}
```

The concatenated parts give back the original text, and that is exactly what the
recipe's test checks. For media captions there is `CAPTION_LIMIT`.

Pitfalls: sending parts one after another runs into Telegram's rate limits — turn
on `Throttle` on the client for large reports. When the text comes from a user,
remember that the limit is counted in UTF-16: an emoji takes two units, not one.

See also: [Performance](../performance.md).

## The markup of an incoming message

To pass text on to an external system, or to show the user what the bot "saw",
you need the markup as a string. `html_text()` and `markdown_text()` from
`MessageTextExt` build one out of the message text and its entities, with the
right escaping.

```rust
{{#include ../../../../../examples/recipes/html_input.rs}}
```

Both methods work with media captions as well: when `text` is empty they fall
back to `caption` and `caption_entities`.

Pitfalls: MarkdownV2 escapes a lot of characters (`>`, `.`, `-`, `!` and others),
so the result looks noisy — that is normal and required by Telegram. The reverse
conversion is not perfect: some combinations of nested entities cannot be
expressed in MarkdownV2 at all, and HTML is the safer choice.

See also: [Extractors and data](../concepts/extractors.md).

## A permanent link to a message

A link to a message is handy in issues, logs and reports. `link()` from
`MessageLinkExt` builds one out of the chat and the `message_id`: through
`@username` for public chats and through `c/<internal_id>` for private
supergroups, forum topics included.

```rust
{{#include ../../../../../examples/recipes/message_link.rs}}
```

The method returns an `Option`, and that is not a formality: private chats and
basic groups have no permanent links at all — the recipe says so out loud.

Pitfalls: a link into a private supergroup only opens for members of that chat.
A basic group has no links whatsoever; once it is upgraded to a supergroup its
identifier changes and old links stop working.

See also: [Working with messages](messages.md).
