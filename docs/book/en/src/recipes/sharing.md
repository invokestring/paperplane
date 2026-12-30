# Asking the user for data

Two recipes about buttons that ask the user for data: a location and a phone
number. Such buttons only live on a reply keyboard — an inline button cannot do
this.

## Requesting a location

`ReplyButton::request_location` asks the Telegram client for a location: a press
sends the bot an ordinary message with a `location` field. The
`content(ContentType::Location)` filter picks such messages and the `Location`
extractor hands over the coordinates.

```rust
{{#include ../../../../../examples/recipes/request_location.rs}}
```

`one_time_keyboard(true)` hides the keyboard after the first press but does not
remove it, which is why the bot sends `ReplyKeyboardRemove` once it has the
answer.

Pitfalls: the button only works in private chats. The user can also send an
arbitrary point from the map instead of their own — when you need the actual
position, look at `live_period` and `horizontal_accuracy`. Coordinates are
personal data: store them only if you cannot do without them.

See also: [Keyboards and buttons](keyboards.md),
[Extractors and data](../concepts/extractors.md).

## Requesting a phone number

`ReplyButton::request_contact` works the same way but sends a contact with a
phone number. Checking that the contact belongs to the sender is up to you: a
user can forward somebody else's contact from their address book.

```rust
{{#include ../../../../../examples/recipes/request_contact.rs}}
```

Comparing `contact.user_id` with `user.id` is the whole check: a foreign contact
from an address book either has no `user_id` or carries a different one.

Pitfalls: the button is only available in private chats. Some clients send the
number without a leading `+` — normalise it before storing. A phone number is
personal data: keep it out of logs and error messages.

See also: [Keyboards and buttons](keyboards.md),
[State and forms](state.md).
