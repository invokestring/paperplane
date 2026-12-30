# Reactions, polls, inline

Four recipes about ways of talking that are not ordinary messages: reactions and
their counters, polls, inline mode and dice.

## Reactions and the popularity of a post

A reaction is the cheapest way to confirm that a message was received: no new
message, no notification. `set_message_reaction` sets one, and the
`message_reaction_count` observer delivers aggregated reaction counters — the
signal that a post took off.

```rust
{{#include ../../../../../examples/recipes/reactions.rs}}
```

`is_big(true)` plays a full-screen animation. The counter arrives with the full
list of reactions, so the threshold is computed over the sum rather than a single
emoji.

Pitfalls: `message_reaction_count` only arrives for chats where the bot is an
administrator, and Telegram aggregates it with a delay; for anonymous chats the
per-user `message_reaction` never arrives at all. An empty list in
`set_message_reaction` removes the reactions. Paid reactions are not available to
bots.

See also: [Router and handlers](../concepts/router-and-handlers.md).

## A poll and a vote confirmation

A poll is its own kind of message, and the votes arrive at the `poll_answer`
observer. In a non-anonymous poll the `PollAnswer` carries the user, so the bot
can write to them in private and confirm the vote.

```rust
{{#include ../../../../../examples/recipes/poll_vote.rs}}
```

An empty `option_ids` means a retracted vote — a legitimate update, not an error.
Options are matched by index, so the list of options is the single source of
truth and lives in a constant.

Pitfalls: an anonymous poll has no `user`, so there is nobody to write to. To
write in private the user must have started a conversation with the bot earlier,
otherwise `Forbidden` arrives — an error worth handling, as in the
[blocked user recipe](infrastructure.md#a-user-blocked-the-bot). For a quiz
(`kind("quiz")`) the correct answer is set when the poll is sent and
`poll_answer` does not carry it — keep the mapping yourself.

See also: [Errors](../concepts/errors.md).

## Inline mode

In inline mode the bot answers a query typed in any chat: `@bot text`. The
handler receives a `Ctx<InlineQuery>` and returns a list of results; the user
sends the chosen result themselves, under their own name.

```rust
{{#include ../../../../../examples/recipes/inline_query.rs}}
```

`cache_time` lets the client avoid asking for the same answer twice. The result
text is built with `text!`, which means entities and no escaping.

Pitfalls: inline mode has to be enabled in `@BotFather` or the updates never
arrive. A query has to be answered within 10 seconds and with at most 50 results;
a result `id` is unique within an answer and no longer than 64 bytes — the
recipe uses the snippet title for it. An empty query arrives as well, and it
deserves a meaningful answer.

See also: [Bot and requests](../concepts/bot-and-requests.md).

## Dice

`send_dice` sends an animated emoji with a random value: a die, darts,
basketball, football, bowling or a slot machine. Telegram picks the value and
delivers it in the `dice` field of the sent message.

```rust
{{#include ../../../../../examples/recipes/dice.rs}}
```

The second route shows the other direction: a die thrown by the user arrives as
an ordinary message and the `Dice` extractor unpacks it.

Pitfalls: the range of values depends on the emoji — 1–6 for 🎲, 🎯 and 🎳, 1–5
for 🏀 and ⚽, 1–64 for 🎰. A die in a private chat can only be deleted a day
after it was sent. The result can neither be chosen nor predicted: it is a random
number generator on Telegram's side.

See also: [Extractors and data](../concepts/extractors.md).
