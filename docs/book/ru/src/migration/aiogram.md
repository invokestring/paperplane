# С aiogram

paperplane намеренно повторяет устройство aiogram 3: роутеры, фильтры, FSM,
middleware и шорткаты объектов называются и работают так же, а имена методов и
полей Bot API совпадают с документацией Telegram в обоих фреймворках. Поэтому
переезд — это в основном перевод знакомого кода, а не изучение новой модели.

Что меняется по существу:

- **Регистрация вместо декораторов.** Хендлер добавляется вызовом
  `router.message(filter, handler)`, а не декоратором.
- **Зависимости по типу, а не по имени.** Вместо `data["db"]` и аргумента `db`
  хендлер объявляет `Data<Database>`.
- **Ошибки вместо исключений.** Запрос возвращает `Result`, хендлер —
  `HandlerResult`, а `?` отдаёт ошибку в наблюдателей `.error(...)`.
- **Разметка без экранирования.** `text![bold(name)]` собирает entities, поэтому
  `html.escape` и «сломанный MarkdownV2» исчезают как класс проблем.
- **Проверки при компиляции.** Несуществующее поле, не тот тип аргумента команды
  или ключ локализации без перевода — ошибка сборки, а не ошибка в рантайме.

## Соответствие понятий

| aiogram 3 | paperplane |
| --- | --- |
| `Bot(token)` | `Bot::new(token)`, `Bot::from_env()` |
| `DefaultBotProperties(...)` | `Defaults` в `Bot::builder(token).defaults(...)` |
| своя сессия, `api=TelegramAPIServer...`, тестовое окружение | свой `Transport`, `api_url(...)`, `environment(Environment::Test)` |
| `bot.session.close()` | не нужен: транспорт закрывается вместе с ботом |
| `FSInputFile`, `BufferedInputFile`, `URLInputFile` | `InputFile::path`, `bytes`, `reader`, `url` |
| `bot.download`, `bot.download_file` | `download`, `download_to_path`, `download_by_id` |
| `message.answer`, `callback.answer`, `message.copy_to` | шорткаты `Ctx<E>`: `answer`, `reply`, `copy_to`, `edit_text`, ... |
| `Dispatcher()`, `dp.include_router(r)` | `Dispatcher::new(router)`, `Router::include(child)` |
| `@dp.message()`, `@dp.callback_query()` и прочие наблюдатели | `Router::message(...)`, `Router::callback_query(...)` — по методу на каждый вид апдейта |
| `router.message.filter(...)` | `Router::filter(...)` на весь роутер |
| магические фильтры `F`, встроенные фильтры | комбинируемые фильтры `&`, `\|`, `!`, замыкания, `filter_fn` |
| `Command("mute")`, `CommandObject` | `command("mute")`, `commands::<Command>()`, `CommandMatch` |
| `CommandStart(deep_link=True)`, `aiogram.utils.deep_linking` | `deep_link()`, экстрактор `DeepLink`, модуль `deep_link` |
| `bot.set_my_commands` вручную | `Dispatcher::publish_commands::<C>()`, `publish_command_sets(...)` |
| `ChatMemberUpdatedFilter(member_status_changed=JOIN_TRANSITION)` | `chat_member_transition(ChatMemberTransitions::JOIN)`, константы `JOIN`, `LEAVE`, `PROMOTED` у `ChatMemberTransitions` |
| `ExceptionTypeFilter`, `@dp.errors()`, `ErrorEvent` | `Router::error(filter, handler)`, `ErrorEvent`, `api_error(ApiErrorKind::...)` |
| `TelegramForbiddenError`, `TelegramRetryAfter` и прочие | `Error::Api` с `ApiErrorKind::BotBlocked`, `FloodWait` и остальными |
| внедрение зависимостей по имени, `dp["db"] = db` | `Dispatcher::data(value)` и экстрактор `Data<T>` |
| `dp.update.outer_middleware()` | `Router::layer(...)` |
| `dp.update.middleware()` | `Router::inner_layer(...)` |
| `router.message.outer_middleware()` | `Router::event_layer(...)` |
| `router.message.middleware()` | `Router::inner_event_layer(...)` |
| `BaseMiddleware`, функция-middleware | трейт `Middleware`, `from_fn(...)`, `Context` и `Next` |
| флаги хендлера `@flags.<name>` и `get_flag` | аналога для произвольных флагов нет; есть `handler.with(ChatAction::Typing)` |
| `CallbackAnswerMiddleware` | `CallbackAnswerMiddleware` |
| `ChatActionSender`, `ChatActionMiddleware` | `ChatActionSender`, `ChatActionMiddleware`, `handler.with(...)` |
| `CallbackData` factory, `MyData.filter()` | `#[derive(CallbackData)]`, `callback::<MyData>()`, `Button::callback` |
| `State`, `StatesGroup` | `#[derive(States)]` на enum без полей |
| `FSMContext` (`set_state`, `update_data`, `get_data`, `clear`) | `Fsm<S, D>` (`set`, `update`, `data`, `state`, `clear`, `key`) |
| `StateFilter(Form.name)`, `StateFilter(None)` | `state(Form::Name)`, `state_in::<Form>()`, `no_state()` |
| `FSMStrategy`, `StorageKey`, `KeyBuilder` | `Strategy` (`UserInChat`, `Chat`, `GlobalUser`, `UserInTopic`, `ChatTopic`), `StorageKey` |
| `MemoryStorage`, `RedisStorage`, `MongoStorage` | `MemoryStorage`, `RedisStorage`, `PostgresStorage`, `SqliteStorage`. аналога MongoDB нет |
| `Dispatcher(storage=...)` | `Dispatcher::new(router).extension(FsmExtension::new(storage))` |
| Scenes, `SceneRegistry`, `SceneWizard` | трейт `Scene`, `SceneRegistry`, экстрактор `Scenes`, `Wizard` и `WizardSteps` |
| `aiogram.utils.formatting`, `markdown`, `text_decorations` | макрос `text!`, хелперы `bold`, `italic`, `link`, ..., `StyledText` |
| `message.html_text`, `message.md_text` | `html_text()`, `markdown_text()`, модули `html` и `markdown` |
| `InlineKeyboardBuilder`, `ReplyKeyboardBuilder`, `adjust`, `as_markup` | `InlineKeyboard`, `ReplyKeyboard`, `adjust`, `build` |
| `MediaGroupBuilder` | `MediaGroupBuilder` |
| сборка входящих альбомов (своим middleware) | наблюдатель `Router::media_group(...)` и `Ctx<MediaGroup>` |
| `aiogram.utils.web_app.safe_parse_webapp_init_data` | `web_app::validate`, `web_app::validate_signature`, `login_widget::validate` |
| i18n на gettext (`I18n`, `SimpleI18nMiddleware`, `gettext`) | `paperplane-i18n` на Fluent: `I18n`, макрос `t!` |
| `dp.start_polling(bot)`, `skip_updates` | `Dispatcher::run_polling(bots)`, `drop_pending_updates(true)` |
| несколько ботов в polling | массив ботов в `run_polling`, `bot_data`, экстрактор `Bots` |
| `SimpleRequestHandler`, `setup_application` | `dispatcher.webhook(bot, url)`, `run_webhook`, `into_router()` |
| `TokenBasedRequestHandler` | `dispatcher.webhooks(bots, url)` — в пути id бота, а не токен |
| `IPFilter`, `ip_filter_middleware` | `Webhook::telegram_ips_only(true)` |
| ответ методом в вебхук | экстрактор `WebhookReply` |
| `dp.startup()`, `dp.shutdown()` | `Router::on_startup(...)`, `Router::on_shutdown(...)` |
| `dp.feed_update(bot, update)` | `Dispatcher::feed(bot, update)` → `RouteOutcome` |
| тесты на `MockedBot` из сторонних пакетов | крейт `paperplane-test`: `TestBot`, диалоги, `MockTransport` |
| `allowed_updates` вручную | собирается из роутера автоматически, дополняется `Router::allow_updates` |
| `aiogram.utils.backoff` при ошибках опроса | встроенный backoff с jitter и соблюдением `retry_after` |

## Точка входа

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

- Роутер собирается отдельной функцией и передаётся в `Dispatcher::new`. Вложенные
  роутеры подключаются `Router::include`, как `include_router`.
- `Bot::from_env()` читает `BOT_TOKEN` сам и возвращает ошибку, в тексте которой
  токена нет.
- `run_polling` ставит обработчик `SIGINT`/`SIGTERM`, как `handle_signals=True`:
  по сигналу диспетчер дожидается хендлеров и подтверждает offset. Подробности —
  в главе [Long polling](../deploy/polling.md).

## Команды

```python
from aiogram.filters import Command, CommandObject, CommandStart


@router.message(CommandStart())
async def start(message: Message) -> None:
    await message.answer("Привет! Я aiogram-бот.")


@router.message(Command("mute"))
async def mute(message: Message, command: CommandObject) -> None:
    username, minutes = command.args.split(maxsplit=1)
    await message.reply(f"Мьют {html.bold(username)} на {int(minutes)} мин.")
```

```rust
{{#include ../../../../../examples/02_commands.rs:3:12}}
```

```rust
{{#include ../../../../../examples/02_commands.rs:14:34}}
```

- Аргументы разбираются по типам полей варианта через `FromStr`, поэтому
  `command.args.split()` и ручной `int(...)` не нужны. Неправильные аргументы
  дают `CommandParseError` с указанием поля, а не молчание и не `ValueError`.
- `Command::help_text()` собирает справку из описаний, `commands::<Command>()`
  пропускает только известные команды.
- `publish_commands::<Command>()` вызывает `setMyCommands` при запуске — отдельный
  вызов в `on_startup` писать не нужно. Описания для языков и scope задаются
  атрибутом `description_for`.
- Имя пользователя попадает в `bold(...)`: entities считаются по UTF-16, и
  экранировать `<`, `>`, `&` не требуется.

## Фильтры вместо магии F

| aiogram | paperplane |
| --- | --- |
| `F.text` | `text()` |
| `F.text == "да"` | `text_eq("да")` |
| `F.text.startswith("/go")` | `starts_with("/go")` |
| `F.text.contains("спам")` | `contains("спам")` |
| `F.text.regexp(r"^\d+$")` | `regex(r"^\d+$")` и экстрактор `Captures` |
| `F.photo`, `F.content_type == ContentType.PHOTO` | `content(ContentType::Photo)` |
| `F.entities` с типом | `has_entity(MessageEntityType::Url)` |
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
| своя функция-фильтр | замыкание `\|msg: &Message\| msg.text.is_some()` или свой `Filter` |
| `MagicData(...)` по данным контекста | аналога нет: пишется свой `Filter`, который читает `Context` |

Фильтры состояния — такие же обычные фильтры, их можно складывать с остальными:

```python
@router.message(Form.name, F.text)
async def save_name(message: Message, state: FSMContext) -> None:
    ...
```

```rust
{{#include ../../../../../examples/04_fsm.rs:15:21}}
```

Фильтр, который что-то разобрал, передаёт результат хендлеру аргументом — так
работают `commands::<Command>()`, `callback::<Buy>()`, `regex(...)` и
`deep_link()`. Это замена `CommandObject` и ручного парсинга в теле хендлера.

## Зависимости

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

- Зависимости ищутся по типу, а не по имени аргумента: `Dispatcher::data(value)`
  регистрирует, `Data<T>` извлекает (внутри `Arc<T>`, поэтому клонирование
  дешёвое).
- Незарегистрированная зависимость даёт ошибку выполнения `Rejection::MissingData`
  с именем типа — она приходит в наблюдателей ошибок, как и любая другая.
- `bot_data(bot_id, value)` — зависимость только для одного бота; общее значение
  того же типа при этом перекрывается.
- Остальные экстракторы заменяют привычные элементы `data`: `Ctx<Message>`,
  `User`, `Chat`, `Text`, `Fsm<S, D>`, `Scenes`, `I18n`, `Bot`, `Context`,
  `Update`. Любой из них в `Option<...>` означает «если есть». Порядок аргументов
  произвольный.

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

- Четыре точки подключения вместо двух уровней aiogram:
  `layer` — вокруг всего роутера до его фильтров (как `dp.update.outer_middleware`),
  `inner_layer` — после фильтров роутера,
  `event_layer` — вокруг маршрута вместе с его фильтром (как
  `router.message.outer_middleware`),
  `inner_event_layer` — только вокруг хендлера (как `router.message.middleware`).
- Словарь `data` заменяет `Context`: `context.extensions_mut().insert(value)`
  добавляет значение, которое дальше извлекается как `Data<T>`.
- Готовые middleware: `CallbackAnswerMiddleware` (автоответ на callback),
  `ChatActionMiddleware` и `handler.with(ChatAction::Typing)`,
  `TracingMiddleware`.
- Произвольных флагов хендлера, как `@flags.rate_limit(...)` и `get_flag`, нет.
  То, что решалось флагом, решается отдельным middleware на нужном роутере или
  значением в `Data<T>`.

## FSM

```python
class Form(StatesGroup):
    name = State()
    age = State()


@router.message(Command("signup"))
async def ask_name(message: Message, state: FSMContext) -> None:
    await state.set_state(Form.name)
    await message.answer("Как тебя зовут?")


@router.message(Form.name, F.text)
async def save_name(message: Message, state: FSMContext) -> None:
    await state.update_data(name=message.text)
    await state.set_state(Form.age)
    await message.answer("Сколько тебе лет?")
```

```rust
{{#include ../../../../../examples/04_fsm.rs:3:13}}
```

```rust
{{#include ../../../../../examples/04_fsm.rs:23:38}}
```

Хранилище подключается расширением:

```rust
{{#include ../../../../../examples/04_fsm.rs:65:67}}
```

- Данные анкеты — ваш тип с `Serialize`/`Deserialize`, а не словарь:
  `fsm.update(|profile| profile.name = name)` вместо `update_data(name=...)`,
  `fsm.data()` возвращает готовую структуру. Опечатка в имени поля становится
  ошибкой компиляции.
- `Fsm<Signup, Profile>` — то же, что `FSMContext`, но с привязкой к группе
  состояний: чужое состояние в хранилище даст `FsmError`, а не тихо совпадёт.
- Стратегии совпадают по смыслу и по именам:
  `FsmExtension::new(storage).strategy(Strategy::GlobalUser)`.
- `MemoryStorage` — для разработки, `RedisStorage`, `PostgresStorage` и файловый
  `SqliteStorage` — для эксплуатации
  (см. [Docker](../deploy/docker.md#хранилище-fsm-в-контейнере)).
  Аналога MongoDB нет.

## Сцены

```python
class Signup(Scene, state="signup"):
    @on.message.enter()
    async def greet(self, message: Message) -> None:
        await message.answer("Как тебя зовут?")
```

```rust
{{#include ../../../../../examples/17_scenes.rs:8:29}}
```

```rust
{{#include ../../../../../examples/17_scenes.rs:72:76}}
```

- Сцена — тип с константой `NAME` и роутером своих хендлеров, `on_enter` и
  `on_exit` задаются у `SceneHandlers`.
- Переходы делает экстрактор `Scenes`: `goto::<S>()`, `back()`, `leave()`, а
  данные сцены — `data::<D>()`, `update::<D>(...)`, `data_of::<D>(name)`.
- Шаги «вопрос → ответ» собирает `Wizard`, его шагами управляет `WizardSteps`
  (`next`, `back`, `repeat`, `step`).
- Сцены лежат в том же хранилище, что FSM, поэтому `SceneRegistry` подключается
  вместе с `FsmExtension`.

## Клавиатуры и callback data

```python
class Buy(CallbackData, prefix="buy"):
    item: int
    quantity: int


builder = InlineKeyboardBuilder()
for item in shop.items():
    builder.button(text=item.title, callback_data=Buy(item=item.id, quantity=1))
builder.adjust(2)
await message.answer("Каталог:", reply_markup=builder.as_markup())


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

- `#[derive(CallbackData)]` — тот же factory: `prefix`, `separator`, `rename`
  варианта. `pack()` проверяет лимит 64 байта и возвращает ошибку, а не обрезает
  данные.
- `build()` у клавиатуры возвращает `Result`: кнопка с непомещающимися данными
  названа в тексте ошибки.
- `callback::<Buy>()` отдаёт разобранный `Buy` аргументом хендлера — как
  `callback_data: Buy`. Предикаты добавляются через `.when(|data| ...)`.
- Ответ на callback можно не писать: `CallbackAnswerMiddleware` ответит сам, если
  хендлер этого не сделал.

## Форматирование

| aiogram | paperplane |
| --- | --- |
| `html.bold(x)`, `md.bold(x)` | `bold(x)` внутри `text![...]` |
| `Text(Bold("a"), " b").as_kwargs()` | `text![bold("a"), " b"]` целиком в `answer(...)` |
| `html.quote(x)` перед вставкой | не нужно: entities не требуют экранирования |
| `message.html_text`, `message.md_text` | `msg.html_text()`, `msg.markdown_text()` |
| разбор HTML/MarkdownV2 вручную | `html::parse`, `markdown::parse`, `html::render`, `markdown::render` |
| деление длинного текста своим кодом | `split_text(text, MESSAGE_TEXT_LIMIT)` с переносом entities |

## Локализация

```python
i18n = I18n(path="locales", default_locale="ru", domain="messages")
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

- Вместо gettext — [Fluent](https://projectfluent.org): файлы `.ftl` по локалям,
  переменные подставляются по имени.
- `t!(i18n, "greeting", name = user.first_name)` проверяет при компиляции, что
  сообщение есть в локали по умолчанию и что переданы все его переменные.
- Локаль выбирается автоматически по `language_code` пользователя; `locale_with`
  задаёт свою функцию, `locale_storage` сохраняет выбор пользователя в хранилище
  FSM.
- `i18n.command_sets::<Command>()` строит локализованное меню команд для
  `publish_command_sets`.

## Вебхук

```python
app = web.Application()
SimpleRequestHandler(dispatcher=dp, bot=bot, secret_token=secret).register(app, path="/telegram")
setup_application(app, dp, bot=bot)
web.run_app(app, host="0.0.0.0", port=8080)
```

```rust
{{#include ../../../../../examples/10_webhook.rs:14:28}}
```

- `register()` сам вызывает `setWebhook` с адресом, секретом и `allowed_updates`
  роутера; `prepare()` собирает обработчик без обращения к Telegram.
- `into_router()` монтируется в своё приложение через `nest`, рядом живут любые
  свои маршруты.
- `TokenBasedRequestHandler` заменяет `dispatcher.webhooks(bots, url)`: в пути
  стоит id бота, а не токен, поэтому токен не попадает в журналы прокси.
- IP-фильтр aiogram — это `Webhook::telegram_ips_only(true)`.
- Подробности и таблица статусов — в главе [Вебхук](../deploy/webhook.md).

## Тесты вместо feed_update

```python
update = Update(update_id=1, message=message)
await dp.feed_update(bot, update)
```

`Dispatcher::feed(bot, update)` делает то же и дополнительно возвращает
`RouteOutcome`: апдейт обработан или не подошёл ни одному маршруту. Но писать
апдейты руками обычно не нужно — крейт `paperplane-test` ведёт диалог:

```rust
{{#include ../../../../../examples/11_testing.rs:145:164}}
```

Фейковый Telegram отвечает на запросы бота, `chat.click("Кофе")` нажимает кнопку
по тексту, а `bot.transcript()` даёт расшифровку диалога для snapshot-теста.
Подробности — в главе [Тестирование](../testing.md).

## Чего в paperplane нет

- Произвольных флагов хендлеров и `get_flag`.
- Хранилища FSM на MongoDB.
- `MagicData` и магических выражений: вместо них замыкание или свой `Filter`.
- i18n на gettext: только Fluent.

## Чего нет в aiogram

- Сборки входящих альбомов из коробки (`Router::media_group`).
- Троттлинга по лимитам Telegram до получения `429` (feature `throttle`).
- Рассылок с отчётом и контрольной точкой (`Broadcast`).
- Стриминга ответов нейросети через черновики (`answer_streaming`).
- Тестового набора с диалогами, нажатием кнопок и транскриптом.
- Проверки ключей локализации и аргументов команд при компиляции.
