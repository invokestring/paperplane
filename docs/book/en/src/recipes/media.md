# Files and albums

Four recipes: three file sources, sending an album, receiving an album as a
single event and downloading a document.

## A file by URL, by file_id and from bytes

There are three ways to send a file, and the choice has a noticeable effect on
speed. `InputFile::url` asks Telegram to fetch the file itself,
`InputFile::file_id` reuses a file already stored on Telegram's servers, and
`InputFile::bytes` (along with `InputFile::path` and `InputFile::reader`) uploads
the content as multipart.

```rust
{{#include ../../../../../examples/recipes/send_files.rs}}
```

`file_id` is the cheapest path: nothing travels over the network twice. It is
worth storing after the first upload and using from then on.

Pitfalls: a `file_id` is only valid for the bot that received it and is tied to
the file type — a photo cannot be sent by the `file_id` of a document. Telegram's
URL limits are 5 MB for photos and 20 MB for everything else, and download
failures come back to you as `Bad Request`. Uploading from disk is capped at
50 MB, and only a local Bot API server lifts that cap.

See also: [Bot and requests](../concepts/bot-and-requests.md).

## Sending an album

An album is several files in one message. `MediaGroupBuilder` assembles it piece
by piece and puts the caption where the Bot API wants it: on the first item.

```rust
{{#include ../../../../../examples/recipes/media_group.rs}}
```

Photos and videos can be mixed in one album, while documents and audio can only
be grouped with files of the same type. The caption goes through `text!`, so its
markup is built from entities too.

Pitfalls: an album holds between 2 and 10 items. An album cannot be edited as one
message, only part by part, and `copy_message` does not copy an album (there is
`copy_messages` for that).

See also: [Receiving an album](#receiving-an-album-as-a-single-event).

## Receiving an album as a single event

Telegram delivers an album as several independent updates that share a
`media_group_id`. Handle them as ordinary messages and the bot answers three
times. The `media_group` observer collects the parts during a short pause and
calls the handler once with the assembled group.

```rust
{{#include ../../../../../examples/recipes/receive_album.rs}}
```

`group.messages` is sorted by `message_id`, `group.origin()` is the first part,
and `group.reply` replies to exactly that one. A single photo is not an album and
never reaches this route.

Pitfalls: the handler runs after the collection pause, so album tests are written
on a paused clock: `#[tokio::test(start_paused = true)]`. If the bot restarts
between parts, the group arrives incomplete — that is a property of the Bot API,
not of the framework.

See also: [Router and handlers](../concepts/router-and-handlers.md),
[Testing](../testing.md).

## Downloading a user's file

Downloading takes two steps: `get_file` exchanges a `file_id` for a path, and
`download` fetches the content. The destination is any `AsyncWrite` — a file, a
socket or, as here, a `Vec<u8>` when the file is small and needed in memory.

```rust
{{#include ../../../../../examples/recipes/download_document.rs}}
```

When the file belongs on disk, `download_to_path` is shorter (or `download_by_id`,
which does the `get_file` for you).

Pitfalls: the path from `get_file` lives for about an hour and contains the bot
token — do not log it. The Bot API only lets you download files up to 20 MB. The
file name comes from the user: never put `file_name` into a path, use
`file_unique_id` instead.

See also: [Bot and requests](../concepts/bot-and-requests.md),
[Errors](../concepts/errors.md).
