# Bot и запросы

`Bot` — клиент Bot API. Он хранит токен, транспорт и настройки и умеет вызывать
любой из 194 методов. Диспетчер не обязателен: клиентом можно пользоваться отдельно.

## Создание бота

Три способа, от простого к настраиваемому:

- `Bot::from_env()` читает токен из переменной окружения `BOT_TOKEN`;
- `Bot::new(token)` принимает готовый `Token`;
- `Bot::builder(token)` открывает билдер с настройками и завершается вызовом
  `build()`.

`Token` получается разбором строки: `"123:abc".parse()`. Он проверяет формат и не
показывает своё значение в `Debug`, журналах и текстах ошибок.

`Bot` дёшево клонируется: клоны разделяют транспорт и настройки. Передавайте его по
значению.

## Запрос — это значение

Каждый метод Bot API — метод `Bot` с тем же именем в snake_case. Обязательные
параметры — аргументы, необязательные — сеттеры с именами из документации Telegram.
Запрос уходит в сеть в момент `.await`:

```rust
{{#include ../../../../../examples/14_client_only.rs:3:17}}
```

- `bot.get_me()` без параметров возвращает `User`.
- `bot.get_me_full()` вызывает тот же `getMe` и возвращает `BotFullInfo`.
  в нём есть все активные имена бота и настройки, включая `has_topic_sidebar`.
- `bot.send_message(chat, text)` строит `Request<SendMessage>`; сеттер
  `disable_notification(true)` задаёт необязательный параметр; `.await` отправляет
  запрос и возвращает `Message`.
- Результат типизирован: у `sent` есть `sent.chat.id` и `sent.message_id`.

Пока запрос не отправлен, это обычное значение: его можно собрать в одной функции и
выполнить в другой. `request_timeout(duration)` задаёт таймаут одному запросу.

Целиком программа без диспетчера выглядит так:

```rust
{{#include ../../../../../examples/14_client_only.rs:19:28}}
```

Чтобы собрать только клиент, отключите лишние features фасада:

```toml
[dependencies]
paperplane-tg = { version = "1.1", default-features = false, features = ["reqwest", "utils"] }
```

## настройки бота в Telegram

с версии 1.1 доступен метод
[`setMySettings`](https://core.telegram.org/bots/api#setmysettings).
вызов `bot.set_my_settings().supports_inline_queries(true).await?` включает
инлайн-режим. Telegram меняет только переданные настройки. пустая строка
в `inline_query_placeholder("")` возвращает стандартную подсказку.

при `callback_query_mode(CallbackQueryMode::Inline)` вместо сообщения приходит
`inline_message_id`. используйте `callback.edit_text(...)` для редактирования
без обращения к `callback.message`. вызов `callback.answer_ephemeral("готово")?`
создаёт запрос на личный ответ по идентификатору нажатия. после отправки
по-прежнему нужно вызвать `callback.answer().await?`.

фильтры команд распознают и основное имя, и дополнительные имена
из `active_usernames`.

для раскрываемой цитаты из нескольких блоков используйте
`InputRichBlockExpandableBlockQuotation::from_blocks(blocks)`.
с feature `utils` можно передать вложенный `RichMessage` в
`expandable_quote(body)` или добавить подпись через `expandable_quote_by(body, credit)`.
прежний конструктор `new(text)` помещает текст в один абзац.
при чтении `RichBlock::ExpandableBlockQuotationWithBlocks` содержит `blocks`,
а `RichBlock::ExpandableBlockQuotation` сохраняет старое поле `text`.

## Настройки по умолчанию и повторы

Билдер задаёт поведение всех запросов бота:

```rust
{{#include ../../../../../examples/06_settings.rs:56:61}}
```

- `Defaults` подставляет значения в запросы, где параметр не задан явно:
  `parse_mode`, `link_preview`, `protect_content`, `disable_notification`,
  `allow_paid_broadcast`. Явно заданный параметр запроса всегда сильнее.
- `Retry` управляет повторами. По умолчанию — три попытки с растущей паузой от
  500 мс до 30 секунд и случайным разбросом. Ответ `429` повторяется после
  `retry_after`, таймауты и сетевые ошибки — только у идемпотентных `get*`-методов.
  `Retry::disabled()` отключает повторы.
- `timeout(duration)` — общий таймаут запроса, по умолчанию 30 секунд.
- `throttle(...)` с feature `throttle` удерживает бота в лимитах Telegram — см.
  [Производительность](../performance.md).

## Текст с разметкой

Параметр `text` принимает строку или форматированный текст. Макрос `text!` собирает
его из частей, а разметка уходит в Telegram в виде entities:

```rust
{{#include ../../../../../examples/05_formatting.rs:25:42}}
```

`parse_mode` здесь не нужен, экранирование тоже: содержимое `order.details` может
включать любые символы. Доступные помощники — `bold`, `code`, `link`, `mention`,
`expandable_quote` и другие. Длинный текст делит на части `split_text`:

```rust
{{#include ../../../../../examples/05_formatting.rs:44:50}}
```

`MESSAGE_TEXT_LIMIT` — 4096 единиц UTF-16, предел Telegram на текст сообщения; для
подписи есть `CAPTION_LIMIT`.

## Файлы

Файл для отправки описывает `InputFile`: `InputFile::path(...)` — файл с диска,
`InputFile::url(...)` — ссылка, которую скачает Telegram, `InputFile::file_id(...)` —
уже загруженный файл, `InputFile::bytes(...)` и `InputFile::reader(...)` — данные из
памяти и из потока. Файлы с диска и из потока передаются без чтения целиком в память.

```rust
{{#include ../../../../../examples/07_albums.rs:7:28}}
```

Скачивание — в обратную сторону: `get_file` возвращает описание файла, а
`download_to_path` записывает его на диск и заменяет файл назначения только после
успешной загрузки:

```rust
{{#include ../../../../../examples/25_local_api.rs:14:25}}
```

## Свой сервер Bot API

`api_url` направляет запросы на локальный сервер Bot API:

```rust
{{#include ../../../../../examples/25_local_api.rs:27:49}}
```

Перед переездом на свой сервер бот обязан выйти из облачного API методом `log_out` —
в примере это делает функция `leave_cloud`.

## Ошибки запроса

Каждый запрос возвращает `Result<T, paperplane::Error>`. Отказ Telegram — вариант
`Error::Api` с `ApiError` внутри; `ApiError::kind()` классифицирует известные
причины: `BotBlocked`, `ChatNotFound`, `MessageNotModified` и другие. Подробности — в
главе [Ошибки](errors.md).
