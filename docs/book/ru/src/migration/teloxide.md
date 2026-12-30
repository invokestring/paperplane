# С teloxide

teloxide и paperplane решают одну задачу и похожи там, где это диктует Rust:
хендлер — `async fn`, запросы типизированы, ошибки возвращаются, а не
выбрасываются. Отличается способ описать маршрутизацию и получить зависимости.

Главное, что придётся переделать:

- **Дерево `dptree` → роутер с наблюдателями.** Вместо
  `Update::filter_message().endpoint(..)` — `Router::message(filter, handler)`.
  Порядок маршрутов — порядок их регистрации, вложенность — `Router::include`.
- **`deps![]` → экстракторы.** Зависимости регистрируются в диспетчере и
  извлекаются как `Data<T>`; событие приходит как `Ctx<Message>` с шорткатами
  `answer`, `reply`, `edit_text`.
- **Адаптеры → настройки билдера.** Нет обёрток `Throttle<CacheMe<Bot>>`: тип
  `Bot` один, а троттлинг, повторы, значения по умолчанию и таймаут задаются при
  сборке.
- **Один набор состояний → состояние плюс данные.** `Fsm<S, D>` хранит вариант
  состояния и вашу структуру данных отдельно, поэтому варианты не превращаются в
  «состояние с полями».

## Соответствие понятий

| teloxide | paperplane |
| --- | --- |
| `Bot::from_env()` | `Bot::from_env()` — тоже `BOT_TOKEN`, но возвращает `Result` |
| `Bot::new(token)` | `Bot::new(token)`, где `Token` получается из строки через `parse()` |
| трейт `Requester`, `bot.send_message(..)` | сгенерированные методы `Bot` для всех 194 методов Bot API |
| payload-структуры и сеттеры | `Request<M>` с теми же сеттерами, `.await` прямо на запросе |
| `RequestError`, `ApiError` | `paperplane::Error`, `ApiError`, классификация `ApiErrorKind` |
| `.throttle(Limits::default())` | feature `throttle`, `Bot::builder(token).throttle(Throttle::new())` |
| `.cache_me()` | диспетчер вызывает `getMe` при запуске, результат доступен как `Data<BotUser>` |
| `.parse_mode(ParseMode::Html)` | `defaults(Defaults::new().parse_mode(..))`; с `text!` разметка не нужна |
| обёртки-адаптеры в типе бота | тип `Bot` один, настройки — в `Bot::builder` |
| `teloxide::repl(bot, handler)` | `Dispatcher::new(Router::new().message(any(), handler)).run_polling(bot)` |
| `Dispatcher::builder(bot, handler).build().dispatch()` | `Dispatcher::new(router).run_polling(bot)` |
| `dptree::entry().branch(...)` | `Router` с наблюдателем на каждый вид апдейта |
| `Update::filter_message()`, `Update::filter_callback_query()` | `Router::message(...)`, `Router::callback_query(...)` |
| `.endpoint(handler)` | второй аргумент наблюдателя |
| `dptree::filter(...)` | фильтр-замыкание `Fn(&E) -> bool` или готовый фильтр |
| `dptree::filter_async(...)` | свой тип с трейтом `Filter` (метод `check` асинхронный) |
| `dptree::filter_map(...)` | `Filter`, который возвращает `FilterOutcome::Matched(extensions)` со значением для хендлера |
| `dptree::case![State::Receive]` | `state(State::Receive)`, `state_in::<State>()`, `no_state()` |
| `dptree::deps![database, config]` | `Dispatcher::data(database)` и экстрактор `Data<Database>` |
| инъекция аргументов по типу | трейт `FromContext`: `Ctx<Message>`, `Bot`, `Data<T>`, `Text`, `User`, `Chat`, `Fsm<S, D>` |
| `#[derive(BotCommands)]`, `filter_command::<Command>()` | `#[derive(BotCommands)]`, фильтр `commands::<Command>()` |
| `Command::descriptions()` | `Command::help_text()`, `Command::commands()` |
| `bot.set_my_commands(...)` вручную | `Dispatcher::publish_commands::<Command>()` |
| `Dialogue<State, S>`, `.enter_dialogue::<...>()` | `Fsm<S, D>` и `FsmExtension::new(storage)` |
| `InMemStorage`, `RedisStorage`, `SqliteStorage` | `MemoryStorage`, `RedisStorage`, `SqliteStorage`. также доступен `PostgresStorage` |
| сериализаторы `Json`, `Bincode`, `Cbor` | только JSON |
| `type HandlerResult = Result<(), Box<dyn Error + Send + Sync>>` в своём коде | `HandlerResult` уже есть в prelude, тот же тип ошибки |
| `.default_handler(...)` | прямого аналога нет: `Dispatcher::feed` возвращает `RouteOutcome::Unhandled`, а «ловит всё» последний маршрут с `any()` |
| `.error_handler(LoggingErrorHandler::with_custom_text(...))` | наблюдатели `Router::error(filter, handler)` с `ErrorEvent` |
| `.enable_ctrlc_handler()` | включено всегда: `run_polling` слушает `SIGINT` и `SIGTERM` |
| `shutdown_token()` | `Dispatcher::shutdown()`, `shutdown_requested()`, `shutdown_on_signal()`, `run_polling_until(bots, future)` |
| `InlineKeyboardMarkup::new(vec![vec![...]])` | `InlineKeyboard` с `button`, `buttons`, `row`, `adjust` и `build()?` |
| `InlineKeyboardButton::callback(text, data)` | `Button::callback(text, data)` с типизированными данными |
| callback data строкой и ручной разбор | `#[derive(CallbackData)]` и фильтр `callback::<T>()` |
| `KeyboardMarkup`, `KeyboardButton` | `ReplyKeyboard`, `ReplyButton` |
| `teloxide::utils::markdown::escape` | не нужно с `text![...]`; при необходимости есть `markdown::escape` и `html::escape` |
| `msg.text()` | поле `msg.text` типа `Option<String>` и экстрактор `Text` |
| `bot.send_message(msg.chat.id, ...)` | шорткаты `msg.answer(...)`, `msg.reply(...)`, `msg.copy_to(...)` |
| `update_listeners::webhooks::axum` | `dispatcher.webhook(bot, url)` и `run_webhook`, feature `webhook` |
| `update_listeners::polling_default` | `run_polling`; для своего цикла — `Polling::new(bot, &router)` |
| несколько ботов — несколько диспетчеров | один диспетчер, массив ботов, `bot_data`, экстрактор `Bots` |
| `log` и `pretty_env_logger` в примерах | `tracing`, `TracingMiddleware`, feature `metrics` |
| тесты сторонним крейтом | `paperplane-test` в составе: `TestBot`, диалоги, `MockTransport` |

## Точка запуска

```rust,ignore
use teloxide::prelude::*;

#[tokio::main]
async fn main() {
    let bot = Bot::from_env();

    teloxide::repl(bot, |bot: Bot, msg: Message| async move {
        bot.send_message(msg.chat.id, "привет").await?;
        Ok(())
    })
    .await;
}
```

```rust
{{#include ../../../../../examples/01_echo.rs:1:17}}
```

- Аналога `repl` нет: роутер с одним маршрутом и `run_polling` занимают столько
  же строк, зато дальше бот растёт без переписывания точки входа.
- `main` возвращает `paperplane::Result<()>`, и ошибка запуска или остановки не
  теряется.
- Обработчик `Ctrl+C` включать не нужно, он всегда на месте.

## Дерево dptree → роутер

```rust,ignore
let handler = dptree::entry()
    .branch(
        Update::filter_message()
            .filter_command::<Command>()
            .endpoint(answer),
    )
    .branch(Update::filter_callback_query().endpoint(on_click));

Dispatcher::builder(bot, handler)
    .dependencies(dptree::deps![shop])
    .enable_ctrlc_handler()
    .build()
    .dispatch()
    .await;
```

```rust
{{#include ../../../../../examples/03_keyboards.rs:72:76}}
```

```rust
{{#include ../../../../../examples/03_keyboards.rs:106:115}}
```

- Вид апдейта выбирается методом роутера, а не фильтром:
  `Router::message`, `Router::callback_query`, `Router::inline_query` и так далее
  для каждого вида — они генерируются из спецификации, поэтому новый вид апдейта
  появляется вместе с обновлением Bot API.
- Фильтры складываются операторами: `command("ban") & is_reply()`,
  `!forwarded()`, `text() | content(ContentType::Photo)`.
- Вместо вложенных `branch` — `Router::include(child)`, а общий фильтр на всю
  ветку — `child.filter(from_users(ADMINS))`.
- `allowed_updates` paperplane считает по роутеру сам: Telegram присылает только
  те виды, для которых есть маршрут.

## Команды

```rust,ignore
#[derive(BotCommands, Clone)]
#[command(description = "Доступные команды:")]
enum Command {
    #[command(description = "запустить бота")]
    Start,
    #[command(description = "замьютить пользователя", parse_with = "split")]
    Mute { username: String, minutes: u32 },
}
```

```rust
{{#include ../../../../../examples/02_commands.rs:3:12}}
```

```rust
{{#include ../../../../../examples/02_commands.rs:36:43}}
```

- Derive и фильтр по смыслу те же, отличаются атрибуты: настройки группы — в
  `#[commands(...)]`, настройки варианта — в `#[command(...)]`.
- Разбор аргументов встроенный и не требует выбирать стратегию: слова делятся по
  пробелам, кавычки позволяют пробел внутри слова, `#[command(rest)]` забирает
  остаток. Ошибка разбора — типизированный `CommandParseError`, а не строка.
- Меню команд публикует диспетчер при запуске, вместе с локализованными
  описаниями через `description_for`.

## Диалоги

```rust,ignore
type MyDialogue = Dialogue<State, InMemStorage<State>>;

#[derive(Clone, Default)]
enum State {
    #[default]
    Start,
    ReceiveAge { name: String },
}

async fn receive_name(bot: Bot, dialogue: MyDialogue, msg: Message) -> HandlerResult {
    let name = msg.text().unwrap().to_owned();
    dialogue.update(State::ReceiveAge { name }).await?;
    bot.send_message(msg.chat.id, "Сколько тебе лет?").await?;
    Ok(())
}
```

```rust
{{#include ../../../../../examples/04_fsm.rs:3:13}}
```

```rust
{{#include ../../../../../examples/04_fsm.rs:23:38}}
```

```rust
{{#include ../../../../../examples/04_fsm.rs:65:67}}
```

- Состояние — enum без полей, собранные ответы — отдельная структура с
  `Serialize`/`Deserialize`. Не нужно носить `name` в варианте состояния и
  переписывать вариант при добавлении поля.
- `state(Signup::Name)` — обычный фильтр, его можно складывать с `text()` и
  любыми другими, как `case!` в дереве.
- Ключ хранилища настраивается стратегией: `UserInChat` по умолчанию, а также
  `Chat`, `GlobalUser`, `UserInTopic`, `ChatTopic`.
- `MemoryStorage` соответствует `InMemStorage`, `RedisStorage` — redis-бэкенду,
  `SqliteStorage` — файловому SQLite с feature `sqlite`. подключение выполняется
  через `SqliteStorage::connect(path).await`.

## Зависимости и ошибки

```rust,ignore
Dispatcher::builder(bot, handler)
    .dependencies(dptree::deps![database])
    .error_handler(LoggingErrorHandler::with_custom_text("handler failed"))
    .build()
    .dispatch()
    .await;
```

```rust
{{#include ../../../../../examples/06_settings.rs:63:73}}
```

```rust
{{#include ../../../../../examples/06_settings.rs:82:92}}
```

- Обработчик ошибок не один на диспетчер: наблюдатели регистрируются как
  маршруты, с фильтрами. `api_error(ApiErrorKind::BotBlocked)` отбирает «бота
  заблокировали», `any()` принимает остальное.
- `ErrorEvent` даёт исходную ошибку, апдейт, его `update_id` и пользователя,
  поэтому в обработчике можно и записать в базу, и отправить сообщение.
- `HandlerError` — тот же `Box<dyn Error + Send + Sync>`, поэтому `?` работает с
  любыми вашими ошибками.
- Ошибка, которую не принял ни один наблюдатель, останавливает опрос и
  возвращается из `run_polling`. Если бот должен жить дальше, завершающий
  `.error(any(), ...)` обязателен — см. [Ошибки](../concepts/errors.md).

## Клавиатуры

```rust,ignore
let keyboard = InlineKeyboardMarkup::new(vec![vec![
    InlineKeyboardButton::callback("Кофе", "buy:1:1"),
    InlineKeyboardButton::callback("Чай", "buy:2:1"),
]]);
bot.send_message(msg.chat.id, "Каталог:")
    .reply_markup(keyboard)
    .await?;
```

```rust
{{#include ../../../../../examples/03_keyboards.rs:6:11}}
```

```rust
{{#include ../../../../../examples/03_keyboards.rs:78:95}}
```

```rust
{{#include ../../../../../examples/03_keyboards.rs:97:104}}
```

- Разметка строк — дело построителя: `buttons(...)` добавляет по кнопке в строку,
  `adjust([2])` перекладывает их по две, `row(...)` добавляет готовую строку.
- `build()` возвращает `Result`: данные длиннее 64 байт или с разделителем внутри
  поля дают ошибку с текстом кнопки, а не обрезанный callback.
- Строку `"buy:1:1"` разбирать руками не нужно: `callback::<Buy>()` отдаёт
  готовый `Buy` аргументом хендлера.
- `callback.answer()` можно не вызывать вовсе, если подключить
  `CallbackAnswerMiddleware`.

## Настройки клиента вместо адаптеров

```rust,ignore
let bot = Bot::from_env()
    .throttle(Limits::default())
    .cache_me()
    .parse_mode(ParseMode::Html);
```

```rust
{{#include ../../../../../examples/06_settings.rs:56:61}}
```

- Тип бота не меняется от настроек, поэтому `Bot` спокойно лежит в структурах,
  передаётся в функции и клонируется.
- `throttle(Throttle::new())` под feature `throttle` держит лимиты Telegram сам;
  `retry(...)` управляет повторами после `429` и сетевых ошибок;
  `timeout(...)` — предел на один HTTP-запрос; `api_url(...)` — локальный Bot API
  сервер.
- `cache_me` не нужен: `getMe` вызывается один раз при запуске, и результат
  доступен хендлерам как `Data<BotUser>`.
- `parse_mode` остаётся в `Defaults`, но с `text![bold(name)]` разметка собирается
  entities, и экранировать текст не нужно.

## Вебхук

```rust,ignore
let listener = webhooks::axum(bot.clone(), webhooks::Options::new(addr, url)).await?;

Dispatcher::builder(bot, handler)
    .build()
    .dispatch_with_listener(listener, LoggingErrorHandler::new())
    .await;
```

```rust
{{#include ../../../../../examples/10_webhook.rs:30:41}}
```

- Приём апдейтов по HTTP включает feature `webhook`.
  `dispatcher.webhook(bot, url).secret_token(..).register()` регистрирует адрес и
  возвращает обработчик, `into_router()` встраивает его в своё приложение axum.
- Без своего приложения достаточно
  `dispatcher.run_webhook(bot, Webhook::new(url).listen("0.0.0.0:8080"))`.
- Первый ответ можно отдать прямо в HTTP-ответе через экстрактор `WebhookReply`,
  не делая отдельный запрос к Telegram.
- Подробности, статусы ответов и фильтр сетей Telegram — в главе
  [Вебхук](../deploy/webhook.md).

## Тесты

Своего тестового набора у teloxide нет, боты обычно проверяются вручную или
сторонним крейтом. В paperplane тест ведёт диалог с ботом, а фейковый Telegram
отвечает на запросы:

```rust
{{#include ../../../../../examples/11_testing.rs:166:175}}
```

`chat.click("Кофе")` ищет кнопку по тексту в последней клавиатуре, `expect_edit`
проверяет правку сообщения, `bot.transcript()` даёт расшифровку диалога для
snapshot-теста. Подробности — в главе [Тестирование](../testing.md).

## Что ещё заметно по-другому

- Неизвестные поля и варианты enum-ов не ломают разбор: новый вид апдейта
  приходит как `UpdateKind::Unknown`, неизвестный вариант — как `Unknown`, и бот
  продолжает работать до обновления зависимости.
- Апдейты одного чата по умолчанию обрабатываются по порядку
  (`Concurrency::per_chat`), а не как получится.
- Входящие альбомы собираются в одно событие `Ctx<MediaGroup>`.
- В составе есть рассылки с отчётом (`Broadcast`), стриминг ответов нейросети
  (`answer_streaming`), локализация на Fluent с проверкой ключей при компиляции и
  сцены с мастером.
- Публичные enum-ы и ошибки помечены `#[non_exhaustive]`, поэтому `match` по ним
  требует ветки `_` — зато новые варианты не ломают сборку.
