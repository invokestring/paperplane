# State: FSM and scenes

A multi-step dialog needs memory: the bot has to remember which question it asked and
what the user has already answered. paperplane offers two tools for that:

- **FSM** — the state and the data of a dialog, with routes selected by the
  `state(...)` filter;
- **scenes** — a set of handlers per step, with actions on entering and leaving.

Both live in the `fsm` feature, which is enabled by default.

## FSM

States are described by an enum with the `States` derive, and the dialog data by any
struct with `Serialize`, `Deserialize` and `Default`:

```rust
{{#include ../../../../../examples/04_fsm.rs:3:13}}
```

`Serialize` and `Deserialize` come from the `prelude`, but the application's
`Cargo.toml` still needs a `serde` dependency with the `derive` feature: the code the
derive expands to refers to the `serde` crate itself.

Routes are selected by the current state:

```rust
{{#include ../../../../../examples/04_fsm.rs:15:21}}
```

The commands stand above them, so `/cancel` works in any state.

Handlers receive the `Fsm<Signup, Profile>` extractor — the state and the data of the
current dialog:

```rust
{{#include ../../../../../examples/04_fsm.rs:23:55}}
```

| `Fsm` method | What it does |
| --- | --- |
| `state()` | The current state, `None` if there is none |
| `set(state)` | Moves the dialog into a state |
| `data()` | The dialog data; `Default` if there is none yet |
| `update(\|data\| ...)` | Changes the data |
| `clear()` | Removes the state and the data |
| `key()` | The storage key of the current dialog |

All of these talk to the storage, so they return a `Result` and need `.await`.

Leaving the dialog is `clear()`:

```rust
{{#include ../../../../../examples/04_fsm.rs:57:63}}
```

The FSM is attached by the `FsmExtension` extension with the storage of your choice:

```rust
{{#include ../../../../../examples/04_fsm.rs:65:67}}
```

### State filters

- `state(Signup::Name)` — the dialog is in that state;
- `state_in::<Signup>()` — the dialog is in any state of the `Signup` group;
- `no_state()` — there is no state.

They combine with the other filters through `&`, `|` and `!`.

### Whose dialog is it

By default every user has their own dialog in every chat. The strategy is changed by
`FsmExtension::new(storage).strategy(...)`:

| `Strategy` | A separate dialog per |
| --- | --- |
| `UserInChat` (default) | User in a chat |
| `Chat` | Whole chat |
| `GlobalUser` | User across all chats |
| `UserInTopic` | User in a topic |
| `ChatTopic` | Topic |

### Storages

| Storage | Feature | When it fits |
| --- | --- | --- |
| `MemoryStorage` | `fsm` | Development and tests; the data is gone on restart |
| `RedisStorage` | `redis` | Production; `state_ttl` and `data_ttl` set the record lifetime |
| `PostgresStorage` | `postgres` | Production; the table is created by a built-in migration |
| `SqliteStorage` | `sqlite` | A local file with a built-in schema migration |

`SqliteStorage::connect("fsm.sqlite").await?` opens or creates a database file.
enable the `sqlite` feature and pass the storage to `FsmExtension::new(storage)`.
rusqlite executes SQL through `spawn_blocking`. Transactions serialize changes,
and the `update_data` callback runs once and accepts `FnOnce`.
`":memory:"` creates a separate in-memory database. `close().await` closes the
connection shared by clones. File-backed data is preserved.
Connections to the same file within one process queue writes and migrations
together. Reads and other databases do not use that queue. SQLite itself
coordinates writers in separate processes.

```rust
{{#include ../../../../../crates/paperplane-fsm/tests/sqlite.rs:156:174}}
```

Your own storage implements the `Storage` trait.

By default the updates of one chat are handled one after another, so two messages in
a row cannot mix up the steps of a dialog. See [Performance](../performance.md) for
the details.

## Scenes

A scene is a dialog step as a separate unit: its own router, an action on entering
(`on_enter`) and one on leaving (`on_exit`). A scene is described by a type
implementing the `Scene` trait:

```rust
{{#include ../../../../../examples/17_scenes.rs:8:29}}
```

Transitions are driven by the `Scenes` extractor:

```rust
{{#include ../../../../../examples/17_scenes.rs:31:70}}
```

| `Scenes` method | What it does |
| --- | --- |
| `goto::<S>()` | Runs `on_exit` of the current scene, remembers it and enters `S` |
| `back()` | Returns to the previous scene |
| `leave()` | Leaves the scenes, clearing the history and the data |
| `data::<D>()`, `update::<D>(...)` | The data of the current scene |
| `data_of::<D>(name)` | The data of another scene by its name |
| `current()` | The name of the current scene |

Scenes are registered by `SceneRegistry`; they need the same storage as the FSM:

```rust
{{#include ../../../../../examples/17_scenes.rs:72:76}}
```

While the user is inside a scene, its router sees the update first. Whatever the scene
did not handle goes to the main router — which is why shared commands such as
`/cancel` work from inside any scene. Scene data lives until `leave()` is called.

### The wizard

A linear question-and-answer survey is shorter to write with `Wizard`:
`Wizard::new().step(ask, save).step(...).into_handlers()` assembles a scene out of
steps. The answer handler receives the `WizardSteps` extractor: `next()` shows the
next question and leaves the scene after the last step, `back()` returns to the
previous step, `repeat()` asks the question again, and `step()` returns the current
step number.

## FSM or scenes

- Two or three steps and a shared set of commands — FSM: everything is visible in one
  router.
- Many steps, going back, actions on entering — scenes: every step is described
  separately.

The test kit helps to check a whole dialog — see [Testing](../testing.md).
