# Архитектура paperplane

Здесь описаны границы крейтов, путь обновления от Telegram до обработчика
и принципы совместимости. Изменения архитектуры фиксируются в журнале решений.

## 1. Принципы

1. **Спецификация — источник истины.** Всё, что можно вывести из документации
   Bot API, генерируется. Руками пишется только то, чего в спецификации нет:
   транспорт, диспетчер, FSM, утилиты, эргономичные надстройки.
2. **Прямая совместимость.** Бот, собранный на старой версии paperplane,
   продолжает работать, когда Telegram выпускает новую версию API.
3. **Простые вещи — просто, сложные — возможно.** Эхо-бот укладывается в
   10 строк, но за ним нет потолка: свой транспорт, свои хранилища, свои
   экстракторы и middleware.
4. **Корректность по умолчанию.** Порядок апдейтов внутри чата, ответы в топики
   и бизнес-чаты, ответ на callback, ретраи после flood wait — всё правильно без
   настроек.
5. **Понятные ошибки компиляции.** Хендлеры — обычные `async fn`, ошибки
   типов объясняются через `#[diagnostic::on_unimplemented]`.

## 2. Крейты и зависимости

```
paperplane-tg (фасад, в коде — paperplane)
├── paperplane-dispatch ──┐
│   ├── paperplane-client │
│   │   └── paperplane-types
├── paperplane-fsm ───────┤ (зависит от dispatch, подключается как расширение)
├── paperplane-i18n ──────┤ (зависит от dispatch, подключается как расширение)
├── paperplane-utils ─────┘ (зависит от types и client)
└── paperplane-macros       (proc-macro, генерирует пути через ::paperplane)
paperplane-test             (dev-зависимость пользователя: mock-транспорт, фабрики)
xtask                       (не публикуется)
```

- Фасад публикуется как пакет `paperplane-tg` (имя `paperplane` на crates.io
  занято) с `[lib] name = "paperplane"`: пользователь пишет
  `paperplane-tg = "..."` в `Cargo.toml` и `use paperplane::...` в коде.
- `paperplane-types` — чистые данные, без HTTP. Им могут пользоваться бэкенды
  Mini Apps и сервисы, которым нужен только парсинг `Update`.
- `paperplane-client` — методы, `Request`, `Bot`, транспорт. Методы живут здесь,
  а не в `types`, потому что их сеттеры генерируются и на `Request<M>`, а
  inherent-impl допустим только в крейте, где объявлен тип.
- `paperplane-dispatch` не знает про FSM и i18n. Они подключаются через трейт
  расширения `Extension`, который регистрирует middleware и данные. Так ядро
  остаётся маленьким, а сторонние расширения — равноправными.
- Proc-макросы ссылаются на `::paperplane::...`; путь переопределяется
  атрибутом `#[paperplane(crate = "...")]` для тех, кто использует подкрейты
  напрямую.

Feature-флаги фасада: `default = ["reqwest", "dispatch", "macros", "fsm", "utils"]`;
дополнительные — `webhook` (axum), `redis`, `postgres`, `sqlite`, `i18n`,
`throttle`, `metrics`, `chrono`, `time`.

## 3. Кодогенерация

### Конвейер

```
core.telegram.org/bots/api
        │  cargo xtask spec fetch
        ▼
spec/bot-api.html ──► парсер ──► spec/bot-api.json (IR, коммитится)
                                     │
               codegen/overrides.toml ─► нормализация и аннотации
                                     │
                                     ▼
                         рендер (quote + prettyplease)
                                     │
        ┌────────────────────────────┼────────────────────────────┐
        ▼                            ▼                            ▼
types/src/generated/     client/src/generated/        dispatch/src/generated/
типы, union-ы,           payload-ы методов, Method,   UpdateKind-наблюдатели,
строковые enum-ы,        сеттеры Request<M>,          allowed_updates,
content()-представления  шорткаты Bot, шорткаты Ctx   экстракторы событий
```

- IR (`spec/bot-api.json`) коммитится. Diff IR между версиями превращается в
  раздел CHANGELOG автоматически (`cargo xtask spec diff`).
- Сгенерированный код коммитится: crates.io и docs.rs собирают его без
  генератора, а ревью видит реальный diff.
- `cargo xtask codegen --check` в CI падает, если сгенерированный код
  расходится с генератором.
- `cargo xtask spec coverage` проверяет, что каждый тип, поле, метод и параметр
  из IR присутствует в коде с ожидаемым Rust-типом.
- Описания типов, полей и методов из спецификации выводятся как rustdoc со
  ссылкой на соответствующий раздел core.telegram.org. Это единственное место,
  где в коде есть документация; `check-comments` пропускает в `generated/`
  только её, обычные комментарии запрещены и там.
- Файлы раскладываются по разделам спецификации (`available_types.rs`,
  `stickers.rs`, `inline_mode.rs`, `payments.rs`, `passport.rs`, `games.rs`,
  `rich_messages.rs`, ...), чтобы diff новой версии был локальным.

### Отображение типов

| Спецификация | Rust |
| --- | --- |
| `Integer` | `i64` |
| `Integer` для id пользователя и чата | `UserId`, `ChatId` (по overrides) |
| `Integer` с Unix-временем (`date`, `*_date`, `until_date`) | `UnixTime` |
| `Float` | `f64` |
| `Boolean` | `bool` |
| `True` (флаг во входящих типах) | `bool` с `#[serde(default)]` |
| `String` с перечислением значений в описании | генерируемый enum с `Unknown(String)` |
| `String` | `String` |
| `Array of X` во входящих типах | `Vec<X>` с `#[serde(default)]`, без `Option` |
| `Array of X` в параметрах методов | `Option<Vec<X>>` (пустой список и отсутствие различаются) |
| `Integer or String` (`chat_id`) | `Recipient` |
| `InputFile or String` | `InputFile` |
| `X or Y` в поле | генерируемый enum |
| Абстрактный тип с подтипами | enum с дискриминатором и `Unknown(serde_json::Value)` |
| Необязательное поле | `Option<T>` + `skip_serializing_if` |
| Рекурсивное поле | `Box<T>` (цикл определяется по графу типов) |

### Прямая совместимость

- Никакого `deny_unknown_fields`.
- Каждый union-enum имеет вариант `Unknown(serde_json::Value)`; десериализация
  читает дискриминатор и падает в `Unknown` при незнакомом значении.
- Каждый строковый enum имеет `Unknown(String)`.
- `Update` — структура `{ update_id, kind: UpdateKind }`; незнакомый вид апдейта
  становится `UpdateKind::Unknown(serde_json::Value)`, и диспетчер отдаёт его в
  наблюдатель `.unknown()`.
- Фикстуры содержат искусственные «будущие» поля и варианты; тесты требуют, чтобы
  они парсились.
- Все сгенерированные структуры и enum-ы помечены `#[non_exhaustive]`: новое
  поле или вариант от Telegram — минорный релиз, а не ломающее изменение.
  Создаются они через конструкторы, билдеры и фабрики `paperplane-test`, а не
  литералами.

### Методы

- Один payload-тип на метод: `SendMessage`, `GetUpdates`, ...
- Обязательные параметры — аргументы конструктора в порядке спецификации,
  необязательные — сеттеры, принимающие `impl Into<T>`.
- Тройки `text`/`parse_mode`/`entities`, `caption`/`parse_mode`/`caption_entities`,
  `question`/`question_parse_mode`/`question_entities` генерируются как один
  аргумент `impl Into<FormattedText>`: строка без разметки, `FormattedText` из
  утилит с entities, или `Html(...)`/`MarkdownV2(...)` с `parse_mode`.
- Тип результата выводится из описания («Returns the sent Message», «On success,
  True is returned»); нестандартные случаи («Message or True») задаются в
  overrides и становятся enum-ами вроде `MessageOrTrue`.
- Методы с файлами генерируют обход полей `InputFile` (включая вложенные
  `InputMedia*`) для multipart: `attach://<name>` в JSON и части формы для
  загрузок.

## 4. Клиент

- `Bot` — дешёвый `Clone` (`Arc` внутри): токен, базовый URL, окружение
  (production/test), транспорт, значения по умолчанию, политика ретраев.
- `Transport` — трейт с одним методом `send`; по умолчанию `ReqwestTransport`.
  Тестовый набор подменяет транспорт целиком.
- `Request<M>` реализует `IntoFuture`: `bot.send_message(chat, "hi").await?`.
  Перед отправкой применяются значения по умолчанию (`parse_mode`,
  `link_preview_options`, `protect_content`, `allow_paid_broadcast`) — только
  если поле не задано явно.
- Ретраи: `429` всегда ожидает `retry_after` и повторяет запрос (Telegram его не
  выполнил). Сетевые ошибки повторяются только для идемпотентных методов
  (`get*`, `answer*` не повторяются). Политика настраивается.
- Троттлинг (feature `throttle`): глобальный лимит, лимит на чат и на группу по
  лимитам Telegram; очередь с приоритетом ответов на callback и inline.
- Таймаут запроса автоматически больше `timeout` у `getUpdates`.
- Ошибки: `Error::Api` содержит `ApiError` с кодом, описанием, параметрами и
  классифицированным `ApiErrorKind` (`BotBlocked`, `ChatNotFound`,
  `MessageNotModified`, `MessageToEditNotFound`, `RetryAfter`, `MigrateToChat`, ...);
  таблица соответствий строк Telegram пополняется по мере встречи.

## 5. Диспетчер

### Поток апдейта

```
источник (polling | webhook | feed)
  └─► Dispatcher::feed(bot, update)
        └─► outer middleware (уровень апдейта)
              └─► дерево Router-ов, наблюдатель по UpdateKind
                    └─► для каждого маршрута по порядку:
                          outer middleware события
                          фильтры (первый совпавший маршрут побеждает)
                          inner middleware
                          хендлер
              └─► error-наблюдатели, если хендлер вернул ошибку
```

- Наблюдатели роутера (`.message()`, `.callback_query()`, `.business_message()`,
  ...) генерируются из `UpdateKind`, поэтому новые виды апдейтов появляются в
  роутере вместе с типами.
- `allowed_updates` вычисляется из зарегистрированных наблюдателей. Пользователь
  не обязан помнить, что `chat_member` и `message_reaction` нужно запрашивать
  явно.
- Маршрут = фильтр + хендлер. Фильтры комбинируются операторами `&`, `|`, `!`;
  любое замыкание `Fn(&E) -> bool` — тоже фильтр. Фильтр может положить данные в
  контекст (аргументы команды, группы regex), хендлер их извлекает.
- Хендлер — `async fn` с аргументами, реализующими `FromContext` (как экстракторы
  axum). При регистрации хендлер стирается в `Arc<dyn ErasedHandler>`, поэтому
  сложные дженерики не размножаются и ошибки компиляции короткие.
- `Ctx<E>` — событие + бот + сведения о месте (топик, бизнес-соединение,
  ephemeral-получатель). Его шорткаты `answer`, `reply`, `edit_text`, `react`,
  `delete`, ... заполняют `chat_id`, `message_thread_id`,
  `business_connection_id` и `direct_messages_topic_id` автоматически.
- Хендлер возвращает `HandlerResult = Result<(), HandlerError>`; `HandlerError`
  принимает любую ошибку через `?`. Специальное значение `Skip` передаёт апдейт
  следующему маршруту.

### Конкурентность

- По умолчанию `Concurrency::PerChat`: апдейты одного чата (или пользователя для
  inline-запросов) обрабатываются строго по порядку, разные чаты — параллельно с
  общим лимитом. Это делает FSM корректной без блокировок.
- Альтернативы: `Unordered { limit }` и `Sequential`.
- Каждый апдейт обрабатывается в отдельной задаче tokio: паника хендлера
  изолирована и превращается в error-событие.
- Graceful shutdown: перестать получать апдейты, дождаться активных хендлеров с
  таймаутом, подтвердить последний offset, закрыть хранилища.

### Источники апдейтов

- Long polling: экспоненциальный backoff с jitter, `drop_pending_updates`,
  удаление вебхука при старте.
- Webhook (feature `webhook`): `axum::Router`, проверка
  `X-Telegram-Bot-Api-Secret-Token` за константное время, опциональный фильтр IP
  сетей Telegram, `setWebhook` при старте, мульти-бот по id бота в пути (не по
  токену), ответ методом прямо в HTTP-ответе вебхука.
- `Dispatcher::feed` — ручная подача апдейтов (тесты, очереди, свои источники).

## 6. FSM

- `#[derive(States)]` на enum; состояние хранится строкой `Тип:Вариант`.
- `Fsm<S, D = ()>` — экстрактор: `state()`, `set(state)`, `data()`,
  `update(|d| ...)`, `clear()`. Данные сериализуются в JSON.
- Ключ хранилища: бот, чат, пользователь, топик, бизнес-соединение и `destiny`.
  Стратегии: `UserInChat` (по умолчанию), `Chat`, `GlobalUser`, `UserInTopic`,
  `ChatTopic`.
- Хранилища: память (по умолчанию), Redis, Postgres, SQLite (через features).
- Postgres использует компоненты SQLx core/postgres, SQLite — rusqlite с bundled SQLite. синхронные
  операции SQLite выполняются в blocking-задачах Tokio.
- Сцены (M8): `on_enter`/`on_exit`, хендлеры внутри сцены, переходы, история
  «назад».

## 7. Безопасность и наблюдаемость

- Токен — отдельный тип с редактирующим `Debug`; URL с токеном не логируется.
- Секрет вебхука, хэши WebApp и Login Widget сравниваются за константное время.
- Тексты сообщений пользователей не логируются на уровнях выше `trace`.
- `tracing`: span `update{update_id, kind, chat_id, user_id}` и span
  `request{method}`; feature `metrics` — счётчики апдейтов, длительность
  хендлеров, запросы и ошибки API, flood wait.

## 8. Журнал решений

| Дата | Решение |
| --- | --- |
| 2026-11-09 | Кодогенерация из HTML-спецификации, IR и сгенерированный код коммитятся |
| 2026-11-09 | Методы и `Request<M>` живут в `paperplane-client` |
| 2026-11-09 | Хендлеры — `async fn` с экстракторами, стирание типов при регистрации |
| 2026-11-09 | `Concurrency::PerChat` по умолчанию |
| 2026-11-09 | FSM и i18n — расширения диспетчера, а не часть ядра |
| 2026-11-09 | Edition 2024, MSRV 1.88 |
| 2026-11-09 | Сгенерированные структуры и enum-ы — `#[non_exhaustive]` |
| 2026-11-09 | Фасад публикуется как `paperplane-tg`, имя библиотеки в коде — `paperplane` |
| 2026-11-09 | Документация разрешена только в `generated/` и выводится генератором из спецификации; ручной код документируется в книге `docs/book` |
| 2026-11-09 | Лицензия `MIT OR Apache-2.0`, правообладатель — paperplane contributors |
| 2026-11-09 | Поле `type` называется `kind` (`#[serde(rename = "type")]`), прочие ключевые слова Rust — `r#имя` |
| 2026-11-12 | по решению владельца MSRV повышен до 1.94 в рамках окна шести стабильных Rust; SQLite использует rusqlite 0.42 с исправленной bundled SQLite |
