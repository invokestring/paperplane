# From aiogram

paperplane deliberately mirrors the design of aiogram 3: routers, filters, FSM,
middleware and object shortcuts are named and behave the same way, and in both
frameworks Bot API method and field names match the Telegram documentation. So
the move is mostly a translation of familiar code rather than learning a new
model.

What really changes:

- **Registration instead of decorators.** A handler is added by calling
  `router.message(filter, handler)`, not by a decorator.
- **Dependencies by type, not by name.** Instead of `data["db"]` and an argument
  called `db`, the handler declares `Data<Database>`.
- **Errors instead of exceptions.** A request returns a `Result`, a handler
  returns `HandlerResult`, and `?` sends the error to the `.error(...)` observers.
- **Markup without escaping.** `text![bold(name)]` builds entities, so
  `html.escape` and broken MarkdownV2 disappear as a class of problems.
- **Compile-time checks.** A non-existent field, a wrong argument type in a
  command or a localization key without a translation is a build error, not a
  runtime surprise.

## Concept mapping

| aiogram 3 | paperplane |
| --- | --- |
| `Bot(token)` | `Bot::new(token)`, `Bot::from_env()` |
| `DefaultBotProperties(...)` | `Defaults` in `Bot::builder(token).defaults(...)` |
| custom session, custom API server, test environment | custom `Transport`, `api_url(...)`, `environment(Environment::Test)` |
| `bot.session.close()` | not needed: the transport is closed with the bot |
| `FSInputFile`, `BufferedInputFile`, `URLInputFile` | `InputFile::path`, `bytes`, `reader`, `url` |
| `bot.download`, `bot.download_file` | `download`, `download_to_path`, `download_by_id` |
| `message.answer`, `callback.answer`, `message.copy_to` | `Ctx<E>` shortcuts: `answer`, `reply`, `copy_to`, `edit_text`, ... |
| `Dispatcher()`, `dp.include_router(r)` | `Dispatcher::new(router)`, `Router::include(child)` |
| `@dp.message()`, `@dp.callback_query()` and the other observers | `Router::message(...)`, `Router::callback_query(...)` — one method per update kind |
| `router.message.filter(...)` | `Router::filter(...)` for the whole router |
| magic filters `F`, built-in filters | composable filters with `&`, `\|`, `!`, closures, `filter_fn` |
| `Command("mute")`, `CommandObject` | `command("mute")`, `commands::<Command>()`, `CommandMatch` |
| `CommandStart(deep_link=True)`, `aiogram.utils.deep_linking` | `deep_link()`, the `DeepLink` extractor, the `deep_link` module |
| calling `bot.set_my_commands` by hand | `Dispatcher::publish_commands::<C>()`, `publish_command_sets(...)` |
| `ChatMemberUpdatedFilter(member_status_changed=JOIN_TRANSITION)` | `chat_member_transition(ChatMemberTransitions::JOIN)` with the `JOIN`, `LEAVE`, `PROMOTED` constants of `ChatMemberTransitions` |
| `ExceptionTypeFilter`, `@dp.errors()`, `ErrorEvent` | `Router::error(filter, handler)`, `ErrorEvent`, `api_error(ApiErrorKind::...)` |
| `TelegramForbiddenError`, `TelegramRetryAfter` and friends | `Error::Api` with `ApiErrorKind::BotBlocked`, `FloodWait` and the rest |
| dependency injection by argument name, `dp["db"] = db` | `Dispatcher::data(value)` and the `Data<T>` extractor |
| `dp.update.outer_middleware()` | `Router::layer(...)` |
| `dp.update.middleware()` | `Router::inner_layer(...)` |
| `router.message.outer_middleware()` | `Router::event_layer(...)` |
| `router.message.middleware()` | `Router::inner_event_layer(...)` |
| `BaseMiddleware`, a middleware function | the `Middleware` trait, `from_fn(...)`, `Context` and `Next` |
| handler flags `@flags.<name>` and `get_flag` | no equivalent for arbitrary flags; there is `handler.with(ChatAction::Typing)` |
| `CallbackAnswerMiddleware` | `CallbackAnswerMiddleware` |
| `ChatActionSender`, `ChatActionMiddleware` | `ChatActionSender`, `ChatActionMiddleware`, `handler.with(...)` |
| `CallbackData` factory, `MyData.filter()` | `#[derive(CallbackData)]`, `callback::<MyData>()`, `Button::callback` |
| `State`, `StatesGroup` | `#[derive(States)]` on a fieldless enum |
| `FSMContext` (`set_state`, `update_data`, `get_data`, `clear`) | `Fsm<S, D>` (`set`, `update`, `data`, `state`, `clear`, `key`) |
| `StateFilter(Form.name)`, `StateFilter(None)` | `state(Form::Name)`, `state_in::<Form>()`, `no_state()` |
| `FSMStrategy`, `StorageKey`, `KeyBuilder` | `Strategy` (`UserInChat`, `Chat`, `GlobalUser`, `UserInTopic`, `ChatTopic`), `StorageKey` |
| `MemoryStorage`, `RedisStorage`, `MongoStorage` | `MemoryStorage`, `RedisStorage`, `PostgresStorage`, `SqliteStorage`. No MongoDB backend |
| `Dispatcher(storage=...)` | `Dispatcher::new(router).extension(FsmExtension::new(storage))` |
| Scenes, `SceneRegistry`, `SceneWizard` | the `Scene` trait, `SceneRegistry`, the `Scenes` extractor, `Wizard` and `WizardSteps` |
| `aiogram.utils.formatting`, `markdown`, `text_decorations` | the `text!` macro, helpers `bold`, `italic`, `link`, ..., `StyledText` |
| `message.html_text`, `message.md_text` | `html_text()`, `markdown_text()`, the `html` and `markdown` modules |
| `InlineKeyboardBuilder`, `ReplyKeyboardBuilder`, `adjust`, `as_markup` | `InlineKeyboard`, `ReplyKeyboard`, `adjust`, `build` |
| `MediaGroupBuilder` | `MediaGroupBuilder` |
| collecting incoming albums with custom middleware | the `Router::media_group(...)` observer and `Ctx<MediaGroup>` |
| `aiogram.utils.web_app.safe_parse_webapp_init_data` | `web_app::validate`, `web_app::validate_signature`, `login_widget::validate` |
| i18n on gettext (`I18n`, `SimpleI18nMiddleware`, `gettext`) | `paperplane-i18n` on Fluent: `I18n` and the `t!` macro |
| `dp.start_polling(bot)`, `skip_updates` | `Dispatcher::run_polling(bots)`, `drop_pending_updates(true)` |
| several bots under polling | an array of bots in `run_polling`, `bot_data`, the `Bots` extractor |
| `SimpleRequestHandler`, `setup_application` | `dispatcher.webhook(bot, url)`, `run_webhook`, `into_router()` |
| `TokenBasedRequestHandler` | `dispatcher.webhooks(bots, url)` — the path carries the bot id, not the token |
| `IPFilter`, `ip_filter_middleware` | `Webhook::telegram_ips_only(true)` |
| answering with a method in the webhook response | the `WebhookReply` extractor |
| `dp.startup()`, `dp.shutdown()` | `Router::on_startup(...)`, `Router::on_shutdown(...)` |
| `dp.feed_update(bot, update)` | `Dispatcher::feed(bot, update)` → `RouteOutcome` |
| tests with a mocked bot from third-party packages | the `paperplane-test` crate: `TestBot`, conversations, `MockTransport` |
| `allowed_updates` by hand | collected from the router automatically, extended by `Router::allow_updates` |
| `aiogram.utils.backoff` for polling failures | built-in backoff with jitter that honours `retry_after` |

## Entry point

```python
import asyncio
import os

from aiogram import Bot, Dispatcher, F
from aiogram.types import Message

dp = Dispatcher()


@dp.message(F.text)
async def echo(message: Message) -> None:
    await message.copy_to(message.chat.id)


async def main() -> None:
    bot = Bot(token=os.environ["BOT_TOKEN"])
    await dp.start_polling(bot)


asyncio.run(main())
```

```rust
{{#include ../../../../../examples/01_echo.rs:1:17}}
```

- The router is built by a separate function and passed to `Dispatcher::new`.
  Nested routers are attached with `Router::include`, like `include_router`.
- `Bot::from_env()` reads `BOT_TOKEN` itself and returns an error whose text never
  contains the token.
- `run_polling` installs the `SIGINT`/`SIGTERM` handler, like `handle_signals=True`:
  on a signal the dispatcher waits for handlers and confirms the offset. Details
  are in the [Long polling](../deploy/polling.md) chapter.

## Commands

```python
from aiogram.filters import Command, CommandObject, CommandStart


@router.message(CommandStart())
async def start(message: Message) -> None:
    await message.answer("Hello! I am an aiogram bot.")


@router.message(Command("mute"))
async def mute(message: Message, command: CommandObject) -> None:
    username, minutes = command.args.split(maxsplit=1)
    await message.reply(f"Muted {html.bold(username)} for {int(minutes)} min.")
```

```rust
{{#include ../../../../../examples/02_commands.rs:3:12}}
```

```rust
{{#include ../../../../../examples/02_commands.rs:14:34}}
```

- Arguments are parsed by the field types of the variant through `FromStr`, so
  `command.args.split()` and a manual `int(...)` are gone. Wrong arguments produce
  a `CommandParseError` that names the field, instead of silence or a `ValueError`.
- `Command::help_text()` builds the help from the descriptions, and
  `commands::<Command>()` only matches known commands.
- `publish_commands::<Command>()` calls `setMyCommands` on start-up, so there is
  no separate `on_startup` call to write. Descriptions per language and scope come
  from the `description_for` attribute.
- The user name goes into `bold(...)`: entities are counted in UTF-16 and `<`,
  `>`, `&` need no escaping.

## Filters instead of magic F

| aiogram | paperplane |
| --- | --- |
| `F.text` | `text()` |
| `F.text == "yes"` | `text_eq("yes")` |
| `F.text.startswith("/go")` | `starts_with("/go")` |
| `F.text.contains("spam")` | `contains("spam")` |
| `F.text.regexp(r"^\d+$")` | `regex(r"^\d+$")` and the `Captures` extractor |
| `F.photo`, `F.content_type == ContentType.PHOTO` | `content(ContentType::Photo)` |
| `F.entities` with a type | `has_entity(MessageEntityType::Url)` |
| `F.chat.type == "private"` | `chat_type(ChatType::Private)` |
| `F.from_user.id.in_({1, 2})` | `from_users([UserId(1), UserId(2)])` |
| `F.chat.id.in_({...})` | `in_chats([...])` |
| `F.reply_to_message` | `is_reply()` |
| `F.forward_origin` | `forwarded()` |
| `F.successful_payment` | `successful_payment()` |
| `F.data == "stop"` | `callback_data_eq("stop")` |
| `F.data.startswith("buy:")` | `callback_prefix("buy")` |
| `MyCallback.filter()` | `callback::<MyCallback>()` |
| `~F.text` | `!text()` |
| `F.text & F.reply_to_message` | `text() & is_reply()` |
| `F.photo \| F.video` | `content(ContentType::Photo) \| content(ContentType::Video)` |
| a filter function of your own | a closure `\|msg: &Message\| msg.text.is_some()` or a custom `Filter` |
| `MagicData(...)` over context data | no equivalent: write a `Filter` that reads `Context` |

State filters are ordinary filters and combine with the rest:

```python
@router.message(Form.name, F.text)
async def save_name(message: Message, state: FSMContext) -> None:
    ...
```

```rust
{{#include ../../../../../examples/04_fsm.rs:15:21}}
```

A filter that parsed something passes the result to the handler as an argument —
that is how `commands::<Command>()`, `callback::<Buy>()`, `regex(...)` and
`deep_link()` work. It replaces `CommandObject` and manual parsing in the handler
body.

## Dependencies

```python
dp = Dispatcher()
dp["database"] = database


@router.message(CommandStart())
async def start(message: Message, database: Database) -> None:
    await database.touch(message.from_user.id)
```

```rust
{{#include ../../../../../examples/06_settings.rs:63:73}}
```

```rust
{{#include ../../../../../examples/18_multibot.rs:11:15}}
```

- Dependencies are looked up by type, not by argument name:
  `Dispatcher::data(value)` registers one, `Data<T>` extracts it (it holds an
  `Arc<T>`, so cloning is cheap).
- An unregistered dependency produces the runtime error
  `Rejection::MissingData` naming the type; it reaches the error observers like
  any other error.
- `bot_data(bot_id, value)` is a dependency for one bot only, and it overrides a
  shared value of the same type.
- The other extractors replace the familiar entries of `data`: `Ctx<Message>`,
  `User`, `Chat`, `Text`, `Fsm<S, D>`, `Scenes`, `I18n`, `Bot`, `Context`,
  `Update`. Any of them inside `Option<...>` means "if present". The argument
  order is arbitrary.

## Middleware

```python
@router.message.outer_middleware()
async def measure(handler, event, data):
    started = time.monotonic()
    try:
        return await handler(event, data)
    finally:
        logging.info("update handled in %.3fs", time.monotonic() - started)
```

```rust
{{#include ../../../../../examples/06_settings.rs:75:80}}
```

- Four attachment points instead of aiogram's two levels:
  `layer` wraps the whole router before its filters (like
  `dp.update.outer_middleware`),
  `inner_layer` runs after the router filters,
  `event_layer` wraps a route together with its filter (like
  `router.message.outer_middleware`),
  `inner_event_layer` wraps the handler only (like `router.message.middleware`).
- The `data` dictionary becomes `Context`:
  `context.extensions_mut().insert(value)` adds a value that is later extracted as
  `Data<T>`.
- Ready-made middleware: `CallbackAnswerMiddleware` (automatic callback answer),
  `ChatActionMiddleware` and `handler.with(ChatAction::Typing)`,
  `TracingMiddleware`.
- There are no arbitrary handler flags such as `@flags.rate_limit(...)` and
  `get_flag`. Whatever a flag solved is solved by a middleware on the right router
  or by a value in `Data<T>`.

## FSM

```python
class Form(StatesGroup):
    name = State()
    age = State()


@router.message(Command("signup"))
async def ask_name(message: Message, state: FSMContext) -> None:
    await state.set_state(Form.name)
    await message.answer("What is your name?")


@router.message(Form.name, F.text)
async def save_name(message: Message, state: FSMContext) -> None:
    await state.update_data(name=message.text)
    await state.set_state(Form.age)
    await message.answer("How old are you?")
```

```rust
{{#include ../../../../../examples/04_fsm.rs:3:13}}
```

```rust
{{#include ../../../../../examples/04_fsm.rs:23:38}}
```

The storage is attached as an extension:

```rust
{{#include ../../../../../examples/04_fsm.rs:65:67}}
```

- The form data is your own type with `Serialize`/`Deserialize`, not a dictionary:
  `fsm.update(|profile| profile.name = name)` instead of `update_data(name=...)`,
  and `fsm.data()` returns a ready structure. A typo in a field name becomes a
  compile error.
- `Fsm<Signup, Profile>` is `FSMContext` bound to a group of states: a foreign
  state in the storage gives an `FsmError` instead of matching silently.
- The strategies match in meaning and in name:
  `FsmExtension::new(storage).strategy(Strategy::GlobalUser)`.
- `MemoryStorage` is for development, `RedisStorage`, `PostgresStorage` and
  file-backed `SqliteStorage` for production (see
  [Docker](../deploy/docker.md#fsm-storage-in-a-container)). There is no MongoDB
  backend.

## Scenes

```python
class Signup(Scene, state="signup"):
    @on.message.enter()
    async def greet(self, message: Message) -> None:
        await message.answer("What is your name?")
```

```rust
{{#include ../../../../../examples/17_scenes.rs:8:29}}
```

```rust
{{#include ../../../../../examples/17_scenes.rs:72:76}}
```

- A scene is a type with a `NAME` constant and a router of its own handlers;
  `on_enter` and `on_exit` are set on `SceneHandlers`.
- Transitions are done by the `Scenes` extractor: `goto::<S>()`, `back()`,
  `leave()`; scene data is `data::<D>()`, `update::<D>(...)`,
  `data_of::<D>(name)`.
- Question-and-answer steps are assembled by `Wizard` and driven by `WizardSteps`
  (`next`, `back`, `repeat`, `step`).
- Scenes live in the same storage as the FSM, so `SceneRegistry` is attached
  together with `FsmExtension`.

## Keyboards and callback data

```python
class Buy(CallbackData, prefix="buy"):
    item: int
    quantity: int


builder = InlineKeyboardBuilder()
for item in shop.items():
    builder.button(text=item.title, callback_data=Buy(item=item.id, quantity=1))
builder.adjust(2)
await message.answer("Catalog:", reply_markup=builder.as_markup())


@router.callback_query(Buy.filter())
async def buy(query: CallbackQuery, callback_data: Buy) -> None:
    ...
```

```rust
{{#include ../../../../../examples/03_keyboards.rs:6:11}}
```

```rust
{{#include ../../../../../examples/03_keyboards.rs:78:104}}
```

- `#[derive(CallbackData)]` is the same factory: `prefix`, `separator`, a `rename`
  for a variant. `pack()` checks the 64-byte limit and returns an error instead of
  truncating the data.
- `build()` on a keyboard returns a `Result`: the button whose data does not fit
  is named in the error.
- `callback::<Buy>()` hands the parsed `Buy` to the handler as an argument, like
  `callback_data: Buy`. Predicates are added with `.when(|data| ...)`.
- The callback answer can be omitted: `CallbackAnswerMiddleware` answers itself
  when the handler did not.

## Formatting

| aiogram | paperplane |
| --- | --- |
| `html.bold(x)`, `md.bold(x)` | `bold(x)` inside `text![...]` |
| `Text(Bold("a"), " b").as_kwargs()` | `text![bold("a"), " b"]` passed whole to `answer(...)` |
| `html.quote(x)` before interpolation | not needed: entities require no escaping |
| `message.html_text`, `message.md_text` | `msg.html_text()`, `msg.markdown_text()` |
| parsing HTML/MarkdownV2 by hand | `html::parse`, `markdown::parse`, `html::render`, `markdown::render` |
| splitting long text with your own code | `split_text(text, MESSAGE_TEXT_LIMIT)`, carrying entities over |

## Localization

```python
i18n = I18n(path="locales", default_locale="en", domain="messages")
dp.update.outer_middleware(SimpleI18nMiddleware(i18n))


@router.message(CommandStart())
async def start(message: Message) -> None:
    await message.answer(_("greeting").format(name=message.from_user.first_name))
```

```rust
{{#include ../../../../../examples/12_localization.rs:18:30}}
```

```rust
{{#include ../../../../../examples/12_localization.rs:32:37}}
```

- Instead of gettext there is [Fluent](https://projectfluent.org): `.ftl` files
  per locale with variables substituted by name.
- `t!(i18n, "greeting", name = user.first_name)` checks at compile time that the
  message exists in the default locale and that all of its variables are passed.
- The locale is selected automatically from the user's `language_code`;
  `locale_with` sets your own function, and `locale_storage` keeps the user's
  choice in the FSM storage.
- `i18n.command_sets::<Command>()` builds a localized command menu for
  `publish_command_sets`.

## Webhook

```python
app = web.Application()
SimpleRequestHandler(dispatcher=dp, bot=bot, secret_token=secret).register(app, path="/telegram")
setup_application(app, dp, bot=bot)
web.run_app(app, host="0.0.0.0", port=8080)
```

```rust
{{#include ../../../../../examples/10_webhook.rs:14:28}}
```

- `register()` calls `setWebhook` itself, with the address, the secret and the
  router's `allowed_updates`; `prepare()` builds the handler without talking to
  Telegram.
- `into_router()` is nested into your application, with any routes of your own
  next to it.
- `TokenBasedRequestHandler` becomes `dispatcher.webhooks(bots, url)`: the path
  carries the bot id, not the token, so the token never reaches the proxy logs.
- The aiogram IP filter is `Webhook::telegram_ips_only(true)`.
- Details and the status table are in the [Webhook](../deploy/webhook.md) chapter.

## Tests instead of feed_update

```python
update = Update(update_id=1, message=message)
await dp.feed_update(bot, update)
```

`Dispatcher::feed(bot, update)` does the same and additionally returns a
`RouteOutcome`: the update was handled or matched no route. But updates rarely
have to be written by hand — the `paperplane-test` crate holds a conversation:

```rust
{{#include ../../../../../examples/11_testing.rs:145:164}}
```

A fake Telegram answers the bot's requests, `chat.click("Кофе")` presses a button
by its text, and `bot.transcript()` produces a conversation transcript for a
snapshot test. Details are in the [Testing](../testing.md) chapter.

## What paperplane does not have

- Arbitrary handler flags and `get_flag`.
- An FSM storage on MongoDB.
- `MagicData` and magic expressions: a closure or a custom `Filter` instead.
- i18n on gettext: Fluent only.

## What aiogram does not have

- Collecting incoming albums out of the box (`Router::media_group`).
- Throttling against Telegram limits before a `429` arrives (the `throttle`
  feature).
- Broadcasts with a report and a checkpoint (`Broadcast`).
- Streaming an LLM answer through drafts (`answer_streaming`).
- A test kit with conversations, button clicks and transcripts.
- Compile-time checks for localization keys and command arguments.
