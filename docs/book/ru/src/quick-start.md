# Быстрый старт

В этой главе — путь от пустого каталога до бота, который отвечает на команды.

## Что понадобится

- Rust 1.94 или новее.
- Токен бота от [@BotFather](https://t.me/BotFather).

## Проект

```sh
cargo new echo-bot
cd echo-bot
```

добавьте зависимости из crates.io в `Cargo.toml`.

```toml
[dependencies]
paperplane-tg = "1.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

пакет называется `paperplane-tg`, а в коде импортируется как `paperplane`.

## Эхо-бот

Замените содержимое `src/main.rs`:

```rust
{{#include ../../../../examples/01_echo.rs:1:17}}
```

Что здесь происходит:

- `paperplane::prelude::*` приносит всё нужное: `Bot`, `Router`, `Dispatcher`, типы
  Bot API, фильтры и экстракторы.
- `Bot::from_env()` читает токен из переменной окружения `BOT_TOKEN`.
- `Router::new().message(any(), echo)` регистрирует хендлер `echo` для апдейтов вида
  `message`. Фильтр `any()` пропускает любое сообщение.
- `echo` получает `Ctx<Message>` — сообщение вместе с ботом. `Ctx` разыменовывается в
  событие, поэтому `msg.chat.id` — обычное поле `Message`. Шорткат `copy_to`
  вызывает метод `copyMessage` и сам подставляет исходный чат и id сообщения.
- `Dispatcher::new(router()).run_polling(bot)` запускает long polling и работает до
  сигнала остановки.

## Запуск

Linux и macOS:

```sh
BOT_TOKEN=123456:ваш-токен cargo run
```

PowerShell:

```powershell
$env:BOT_TOKEN = "123456:ваш-токен"
cargo run
```

Напишите боту любое сообщение — он пришлёт копию. `Ctrl+C` останавливает бота
аккуратно: диспетчер перестаёт читать апдейты и дожидается работающих хендлеров.

Тот же пример есть в репозитории:

```sh
cargo run -p paperplane-tg --example echo
```

## Команды

Команды описываются enum-ом с derive-макросом `BotCommands`:

```rust
{{#include ../../../../examples/02_commands.rs:3:12}}
```

- `rename_all = "lowercase"` превращает `Start` в `/start`.
- `description` попадает в меню команд и в текст справки.
- Поля варианта — аргументы команды. `/mute spammer 15` разбирается в
  `Command::Mute { username: "spammer".into(), minutes: 15 }`.

Фильтр `commands::<Command>()` пропускает сообщения с известной командой, а сама
команда приходит в хендлер аргументом:

```rust
{{#include ../../../../examples/02_commands.rs:14:34}}
```

- `msg.answer(...)` отправляет сообщение в тот же чат, `msg.reply(...)` — ответом на
  исходное сообщение.
- `Command::help_text()` собирает справку из описаний.
- `text![...]` склеивает текст с разметкой. `bold(username)` задаёт жирный шрифт через
  entities, поэтому имя с символами `<`, `>` и `&` экранировать не нужно.
- Неизвестная команда и обычный текст остаются необработанными. Команда с
  неправильными аргументами (`/mute спамер скоро`) даёт ошибку, а не молчание —
  как обрабатывать ошибки, описано в главе [Ошибки](concepts/errors.md).

Точка входа публикует меню команд при запуске:

```rust
{{#include ../../../../examples/02_commands.rs:36:43}}
```

`publish_commands::<Command>()` вызывает `setMyCommands` до начала polling, и
команды появляются в меню клиента Telegram.

## Проверка без Telegram

Роутер можно проверить без токена и сети. Добавьте тестовый набор в
dev-зависимости:

```toml
[dev-dependencies]
paperplane-test = "1.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Тест ведёт диалог с ботом и проверяет его ответы:

```rust
{{#include ../../../../examples/02_commands.rs:145:167}}
```

Подробности — в главе [Тестирование](testing.md).

## Что дальше

- [Bot и запросы](concepts/bot-and-requests.md) — как устроен клиент и вызовы
  методов.
- [Router и хендлеры](concepts/router-and-handlers.md) — маршрутизация апдейтов.
- [Состояния](concepts/state.md) — диалоги из нескольких шагов.
- [Long polling](deploy/polling.md) и [вебхук](deploy/webhook.md) — запуск в
  эксплуатации.
- [Рецепты](recipes/README.md) — готовые решения частых задач.
