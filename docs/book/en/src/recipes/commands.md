# Commands and routing

Six recipes about how an update finds its handler: parsing arguments, deep links,
regular expressions, chat type, permissions and passing an update on.

## Command arguments

`commands::<Command>()` parses arguments into the fields of an enum, but
sometimes you want the parsing in your own hands: to show a hint instead of an
error, to take the rest of the line as a whole, or to parse the remainder
differently depending on the first argument. `CommandMatch` gives you the command
name and the argument string, and `CommandArguments` turns it into values with
readable errors.

```rust
{{#include ../../../../../examples/recipes/command_arguments.rs}}
```

`parse` reads a single word (quotes and escapes are supported), `rest` takes
everything that is left. `CommandParseError` names the command and the argument,
so it can be shown to the user as is.

Pitfalls: parsing lives in its own function for a reason — the handler then does
not repeat the usage hint in every branch. Return the error from the handler
instead and the user gets silence while the error handler gets the message.

See also: [Filters](../concepts/filters.md), [Errors](../concepts/errors.md).

## Deep links: `/start` with a payload

A link like `https://t.me/bot?start=ref-77` opens the chat with the bot and sends
`/start ref-77`. That is how a referral source, an invite code or a product id
gets in. The `deep_link()` filter only matches a `/start` that carries a valid
payload and hands it to the handler inside `DeepLink`.

```rust
{{#include ../../../../../examples/recipes/deep_links.rs}}
```

`deep_link::start` builds the link back and validates the username and the
payload along the way: up to 64 characters of `A-Z`, `a-z`, `0-9`, `_` and `-`.
For arbitrary data there are `deep_link::encode_payload` and `decode_payload`
(base64url).

Pitfalls: a bare `/start` does not match this filter — it needs its own route
with `command("start")`. The payload comes from the user, so validate it instead
of trusting it. The bot username is a constant in the recipe; in a real bot take
it from `get_me()` or from configuration.

See also: [Bot and requests](../concepts/bot-and-requests.md).

## A regular expression with capture groups

A bot can react to mentions in free text rather than to commands: an issue
number, a SKU, an order code. `regex()` filters messages by a pattern and the
`Captures` extractor hands over the captured groups — by index or by name.

```rust
{{#include ../../../../../examples/recipes/regex_captures.rs}}
```

The pattern is compiled once while the router is being built, which is what makes
`expect` safe here: a string literal either always compiles or never does. The
named group `(?<number>...)` reads better than an index.

Pitfalls: the filter only looks at `text`, it does not see media captions. A
pattern without word boundaries starts matching everything sooner or later — here
the number is limited to six digits and `\b`.

See also: [Filters](../concepts/filters.md),
[Extractors and data](../concepts/extractors.md).

## Different behaviour in private chats and groups

The same command should behave differently in a private chat and in a group: in
private the bot sends a new message, in a group it replies to a specific one so
that the answer is not lost in the stream. `chat_type` splits the routes by chat
type, and `|` joins group and supergroup into one condition.

```rust
{{#include ../../../../../examples/recipes/chat_types.rs}}
```

`title_or_name()` from `ChatExt` gives a human-readable chat name: the title, the
peer's name, `@username` or, when nothing else is available, the identifier.

Pitfalls: a basic group turns into a supergroup as soon as anyone touches its
permissions, so checking only `ChatType::Group` is not enough. In groups the bot
sees only the commands addressed to it by default — the rest is hidden by privacy
mode in `@BotFather`.

See also: [Filters](../concepts/filters.md).

## Commands for administrators only

Permissions are better checked once, at the router level, than in every handler.
A nested router with `filter(from_users(ADMINS))` receives no updates from anyone
else: not a single one of its routes is even evaluated.

```rust
{{#include ../../../../../examples/recipes/admin_only.rs}}
```

A router filter runs before the route filters, so adding a command to a
restricted group is one line rather than one more permission check.

Pitfalls: a list in a constant is fine for one or two owners; for group
permissions ask `get_chat_member` and look at the status, which changes without
the bot's involvement. An update that fails the filter stays `Unhandled` — if it
deserves a "not allowed" answer, add a catch-all route after the restricted
router.

See also: [Router and handlers](../concepts/router-and-handlers.md).

## Passing an update to the next route

Sometimes whether a handler fits is only clear inside it: the answer is in the
cache, so answer; it is not, so let the next route work. For that the handler
returns `Err(Skip.into())`: the router treats the route as not triggered and
keeps looking, exactly as if the filter had not matched.

```rust
{{#include ../../../../../examples/recipes/skip_route.rs}}
```

Two routes with the same filter make a simple chain: a quick FAQ answer, and
behind it a hand-off to an operator. The order of routes is the order in which
they are declared.

Pitfalls: `Skip` is not a way to swallow errors. When the work fails, return a
real error so it reaches the error handler. `Skip` means "this update is not
mine", and if there is no next route the update simply stays unhandled.

See also: [Errors](../concepts/errors.md),
[Router and handlers](../concepts/router-and-handlers.md).
