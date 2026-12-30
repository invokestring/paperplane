# State and forms

Two recipes about conversations with a memory: validating a form step and
cancelling from any state. The mechanics are described in the
[State: FSM and scenes](../concepts/state.md) chapter.

## A form step with validation

The main question of any form step is what to do when the answer does not fit.
The right answer is to stay on the same step and explain what is wrong. So the
handler validates the value before storing it and returns without touching the
state: the user's next answer lands in the same route.

```rust
{{#include ../../../../../examples/recipes/form_validation.rs}}
```

The `state(Subscribe::Email) & text()` filter matches only in this state and only
for text, so a photo or a sticker never reaches the handler. The data goes in
through `Fsm::update`, comes back through `Fsm::data` and is wiped by
`Fsm::clear` — state and data live together and are erased in one call.

Pitfalls: the check lives in a pure function, which makes it testable on its own
and replaceable with real validation without touching the handler.
`MemoryStorage` does not survive a restart: for a real bot take `RedisStorage`,
`PostgresStorage` or file-backed `SqliteStorage`. By default state is keyed by the
chat and the user together,
so forms in a group do not get mixed up.

See also: [State: FSM and scenes](../concepts/state.md),
[Asking the user for data](sharing.md).

## Cancelling from any state

`/cancel` has to work on every step, and it must not fire when there is no
conversation at all. `state_in::<Order>()` matches any state of its own group and
does not match when there is no state — one line instead of a check in every
handler.

```rust
{{#include ../../../../../examples/recipes/cancel_in_any_state.rs}}
```

The `/cancel` route is declared before the steps, so the command is intercepted
before the text reaches a step handler. `ReplyKeyboardRemove` takes the keyboard
away in case the steps had shown one.

Pitfalls: without the state filter `/cancel` would answer "cancelled" out of
nowhere — hence `state_in`. With several state groups the filter is needed for
each one: `state_in::<Order>() | state_in::<Signup>()`. For multi-step
conversations with a "back" step look at scenes and `Wizard`, where cancelling is
built into `leave()`.

See also: [State: FSM and scenes](../concepts/state.md),
[Filters](../concepts/filters.md).
