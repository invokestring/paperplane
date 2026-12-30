# Bot and requests

`Bot` is the Bot API client. It holds the token, the transport and the settings, and
it can call any of the 194 methods. A dispatcher is optional: the client works on its
own.

## Creating a bot

Three ways, from the simplest to the most configurable:

- `Bot::from_env()` reads the token from the `BOT_TOKEN` environment variable;
- `Bot::new(token)` takes a ready `Token`;
- `Bot::builder(token)` opens a builder with settings and ends with `build()`.

A `Token` comes from parsing a string: `"123:abc".parse()`. It validates the format
and never shows its value in `Debug`, in logs or in error texts.

`Bot` is cheap to clone: clones share the transport and the settings. Pass it by
value.

## A request is a value

Every Bot API method is a `Bot` method with the same name in snake_case. Required
parameters are arguments, optional ones are setters named after the Telegram
documentation. The request goes out on `.await`:

```rust
{{#include ../../../../../examples/14_client_only.rs:3:17}}
```

- `bot.get_me()` takes no parameters and returns a `User`.
- `bot.get_me_full()` calls the same `getMe` method and returns `BotFullInfo`
  with all active usernames and settings such as `has_topic_sidebar`.
- `bot.send_message(chat, text)` builds a `Request<SendMessage>`; the
  `disable_notification(true)` setter sets an optional parameter; `.await` sends the
  request and returns a `Message`.
- The result is typed: `sent` has `sent.chat.id` and `sent.message_id`.

Until it is sent, a request is an ordinary value: it can be assembled in one function
and executed in another. `request_timeout(duration)` sets a timeout for one request.

The whole program without a dispatcher looks like this:

```rust
{{#include ../../../../../examples/14_client_only.rs:19:28}}
```

To build the client alone, turn off the facade features you do not need:

```toml
[dependencies]
paperplane-tg = { version = "1.1", default-features = false, features = ["reqwest", "utils"] }
```

## Bot settings in Telegram

Version 1.1 adds [`setMySettings`](https://core.telegram.org/bots/api#setmysettings).
Calling
`bot.set_my_settings().supports_inline_queries(true).await?` enables inline mode.
Telegram changes only the settings you supply. Passing `inline_query_placeholder("")`
restores the default placeholder.

With `callback_query_mode(CallbackQueryMode::Inline)`, the callback carries
`inline_message_id` in place of the message. Use `callback.edit_text(...)` to edit
the original message without accessing `callback.message`. The request returned
by `callback.answer_ephemeral("done")?` targets the person who clicked the button
using the callback query ID. Remember to call `callback.answer().await?` as well.

Command filters match both the primary username and the other names in
`active_usernames`.

Use `InputRichBlockExpandableBlockQuotation::from_blocks(blocks)` for a quotation
containing several blocks. With the `utils` feature, pass a nested `RichMessage`
to `expandable_quote(body)` or include a credit with `expandable_quote_by(body, credit)`.
The existing `new(text)` constructor sends a single
paragraph. Incoming `RichBlock::ExpandableBlockQuotationWithBlocks` carries
`blocks`, and `RichBlock::ExpandableBlockQuotation` retains its original `text` field.

## Defaults and retries

The builder sets the behaviour of every request this bot makes:

```rust
{{#include ../../../../../examples/06_settings.rs:56:61}}
```

- `Defaults` fills in values for parameters a request leaves unset: `parse_mode`,
  `link_preview`, `protect_content`, `disable_notification`, `allow_paid_broadcast`.
  A parameter set explicitly on the request always wins.
- `Retry` controls retries. By default: three attempts with a growing pause from
  500 ms to 30 seconds plus jitter. A `429` response is retried after `retry_after`;
  timeouts and transport failures are retried only for the idempotent `get*` methods.
  `Retry::disabled()` turns retries off.
- `timeout(duration)` is the overall request timeout, 30 seconds by default.
- `throttle(...)` with the `throttle` feature keeps the bot within Telegram's limits —
  see [Performance](../performance.md).

## Text with markup

The `text` parameter accepts a string or formatted text. The `text!` macro assembles
it from parts, and the markup reaches Telegram as entities:

```rust
{{#include ../../../../../examples/05_formatting.rs:25:42}}
```

No `parse_mode` is needed here, and no escaping either: `order.details` may contain
any characters. The available helpers include `bold`, `code`, `link`, `mention` and
`expandable_quote`. Long text is split by `split_text`:

```rust
{{#include ../../../../../examples/05_formatting.rs:44:50}}
```

`MESSAGE_TEXT_LIMIT` is 4096 UTF-16 units, Telegram's limit on message text; captions
have `CAPTION_LIMIT`.

## Files

An outgoing file is described by `InputFile`: `InputFile::path(...)` for a file on
disk, `InputFile::url(...)` for a link Telegram will download,
`InputFile::file_id(...)` for a file already uploaded, and `InputFile::bytes(...)` and
`InputFile::reader(...)` for data in memory and in a stream. Files from disk and from
a stream are sent without reading them into memory in full.

```rust
{{#include ../../../../../examples/07_albums.rs:7:28}}
```

Downloading works the other way around: `get_file` returns the file description and
`download_to_path` writes it to disk, replacing the destination file only after a
successful download:

```rust
{{#include ../../../../../examples/25_local_api.rs:14:25}}
```

## Your own Bot API server

`api_url` points requests at a local Bot API server:

```rust
{{#include ../../../../../examples/25_local_api.rs:27:49}}
```

Before moving to its own server a bot must leave the cloud API with the `log_out`
method — in the example that is what `leave_cloud` does.

## Request errors

Every request returns `Result<T, paperplane::Error>`. A Telegram refusal is the
`Error::Api` variant with an `ApiError` inside; `ApiError::kind()` classifies the
known causes: `BotBlocked`, `ChatNotFound`, `MessageNotModified` and others. See
[Errors](errors.md) for the details.
