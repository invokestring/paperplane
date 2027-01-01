<p align="center">
  <a href="README.md">English</a> &nbsp;·&nbsp; <strong>Русский</strong>
</p>

<h1 align="center"><img src="docs/screenshots/paperplane-banner.png" width="100%" alt="paperplane — Telegram-боты на Rust"></h1>

<p align="center">
  <strong>paperplane — фреймворк для разработки и тестирования Telegram-ботов на Rust.</strong><br>
  Одни и те же обработчики работают в локальном тесте, в long polling и за вебхуком.
</p>

<p align="center">
  <a href="#демо">Демо</a> &nbsp;·&nbsp;
  <a href="#быстрый-старт">Быстрый старт</a> &nbsp;·&nbsp;
  <a href="#разбор-checkin">Код</a> &nbsp;·&nbsp;
  <a href="#testbot">TestBot</a> &nbsp;·&nbsp;
  <a href="#результаты">Результаты</a> &nbsp;·&nbsp;
  <a href="#ограничения">Ограничения</a>
</p>

---

## Демо

[Бот регистрации на рейс](examples/26_check_in.rs) предлагает два места. Алекс выбирает **12A** у окна. В Telegram должен исчезнуть индикатор загрузки, а сообщение с кнопками должно превратиться в посадочный талон.

Как проверить это без токена? Отправим `/checkin` настоящему роутеру через `TestBot`, нажмём кнопку и посмотрим, какие запросы сделал бот.

<a href="docs/media/paperplane-check-in.mp4">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/screenshots/check-in-demo.png">
    <img src="docs/screenshots/check-in-demo.gif" width="100%" alt="Четыре шага от /checkin до посадочного талона. Открыть ролик с озвучкой.">
  </picture>
</a>

<p align="center">
  <strong><a href="docs/media/paperplane-check-in.mp4">Смотреть с русской озвучкой и субтитрами · 0:36</a></strong><br>
  <a href="docs/screenshots/check-in-demo.gif">Превью без звука</a> &nbsp;·&nbsp; <a href="examples/26_check_in.rs">Код и тест</a>
</p>

<br>

### Почему три запроса, если сообщение одно?

`sendMessage` создаёт сообщение с кнопками. `answerCallbackQuery` подтверждает нажатие, а `editMessageText` меняет сообщение **№ 2** на месте. Если бы бот отправил ещё одно сообщение, старая клавиатура осталась бы в чате.

![Три запроса к Bot API в журнале регистрации](docs/screenshots/request-log.png)

Запустите пример на Rust 1.94 или новее. Токен Telegram не нужен.

```sh
git clone --depth 1 https://github.com/invokestring/paperplane.git
cd paperplane
cargo run -q -p paperplane-tg --example check_in -- 12A
```

```text
→ Alex: /checkin
← sendMessage: Window or aisle?
  [12A] [12C]
→ Alex: [click] 12A
← answerCallbackQuery: Seat selected
← editMessageText #2: Boarding pass: 12A
```

Замените `12A` на `12C`. В последней строке изменится место, но номер сообщения останется прежним: бот **редактирует** сообщение с кнопками, а не отправляет следующее. `TestBot` запускает настоящие фильтры и обработчики, а `FakeTelegram` принимает запросы локально.

---

## Быстрый старт

### 1. Создайте проект

Понадобится Rust 1.94 или новее. Создайте проект:

```sh
cargo new flight-bot
cd flight-bot
```

В `Cargo.toml` заполните существующий раздел `[dependencies]`. В Cargo пакет называется `paperplane-tg`, в коде — `paperplane`.

```toml
[dependencies]
paperplane-tg = "1.1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

Замените `src/main.rs`:

```rust
use paperplane::prelude::*;

fn router() -> Router {
    Router::new().message(command("start"), welcome)
}

async fn welcome(msg: Ctx<Message>) -> HandlerResult {
    msg.answer("На связи! Куда летим?").await?;
    Ok(())
}

#[tokio::main]
async fn main() -> paperplane::Result<()> {
    Dispatcher::new(router()).run_polling(Bot::from_env()?).await?;
    Ok(())
}
```

### 2. Проверьте ответ без Telegram

Подключите [paperplane-test](https://crates.io/crates/paperplane-test) только для тестов:

```sh
cargo add --dev paperplane-test@1.1
```

Добавьте в конец `src/main.rs` и выполните `cargo test`:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use paperplane_test::prelude::*;

    #[tokio::test]
    async fn start_sends_one_greeting() {
        let bot = TestBot::new(router());
        let mut chat = bot.private_chat(fake::user());

        chat.send("/start").await;
        chat.expect_message().text("На связи! Куда летим?");
        chat.expect_no_more_requests();
    }
}
```

`TestBot` пропускает команду через настоящий диспетчер. Тест заметит и неверный текст, и повторную отправку.

В [примере магазина](examples/11_testing.rs) тест отправляет команду, нажимает кнопку с товаром и проверяет обновлённую корзину. Запустите из корня репозитория: `cargo test -p paperplane-tg --example testing`.

### 3. Запустите бота

Получите токен у [@BotFather](https://t.me/BotFather). Бот читает его из `BOT_TOKEN`. В Bash введите токен в скрытом приглашении, чтобы он не попал в историю команд:

```bash
read -rs -p 'BOT_TOKEN: ' BOT_TOKEN && BOT_TOKEN="$BOT_TOKEN" cargo run
```

<details>
<summary>PowerShell 7</summary>

```powershell
$env:BOT_TOKEN = Read-Host -MaskInput 'BOT_TOKEN'
cargo run
```

</details>

Отправьте боту `/start` в личном чате. Для следующей команды добавьте ещё один вызов `.message(...)` в `router()`.

> [!TIP]
> Чтобы запустить пример регистрации в Telegram, задайте `BOT_TOKEN` и выполните `cargo run -p paperplane-tg --example check_in -- --live` из корня репозитория. Отправьте боту `/checkin`.

---

## Разбор `/checkin`

### От нажатия кнопки до значения Rust

У бота регистрации два маршрута. `/checkin` показывает клавиатуру. После нажатия кнопки обработчик получает `CallbackQuery` и выбранное место `Seat`. Формат `callback_data` вручную разбирать не придётся.

![12A соответствует Seat::Window, 12C — Seat::Aisle. Обе кнопки используют select_seat.](docs/screenshots/seat-branch.png)

```rust
#[derive(Clone, Copy, CallbackData)]
#[callback(prefix = "seat")]
enum Seat {
    Window,
    Aisle,
}

fn check_in_router() -> Router {
    Router::new()
        .message(command("checkin"), offer_seats)
        .callback_query(callback::<Seat>(), select_seat)
}

async fn offer_seats(msg: Ctx<Message>) -> HandlerResult {
    let keyboard = InlineKeyboard::new().row([
        Button::callback("12A", Seat::Window),
        Button::callback("12C", Seat::Aisle),
    ]);
    msg.answer("У окна или у прохода?").reply_markup(keyboard.build()?).await?;
    Ok(())
}

async fn select_seat(query: Ctx<CallbackQuery>, seat: Seat) -> HandlerResult {
    let number = match seat {
        Seat::Window => "12A",
        Seat::Aisle => "12C",
    };
    query.answer().text("Место выбрано").await?;
    query.edit_text(format!("Посадочный талон: {number}")).await?;
    Ok(())
}
```

`answer()` останавливает индикатор загрузки в Telegram. `edit_text()` заменяет клавиатуру результатом. Чтобы проверить это в своём боте, добавьте `.include(check_in_router())` к роутеру из быстрого старта.

[Готовый пример](examples/26_check_in.rs) · [Пагинация](examples/recipes/inline_pagination.rs) · [Рецепты с кнопками](docs/book/ru/src/recipes/keyboards.md)

<a href="docs/screenshots/check-in-code.gif">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="docs/screenshots/check-in-code.png">
    <img src="docs/screenshots/check-in-code.gif" width="100%" alt="Маршрут, кнопка и обработчик рядом с запросами TestBot.">
  </picture>
</a>

### Добавьте ещё два маршрута

Кнопке достаточно данных из callback. Для подсчёта веса багажа понадобятся числа из команды, а для выбора города — память о предыдущем вопросе. Каждый маршрут можно подключить отдельно.

<details>
<summary><b>Аргументы команды · /bags 2 18 → Итого: 36 кг</b></summary>

Команда `/bags 2 18` передаёт два числа. `BotCommands` разбирает их до вызова обработчика. Из описаний команд строятся и ответ на `/help`, и меню в Telegram.

```rust
#[derive(Clone, BotCommands)]
enum Trip {
    #[command(description = "Список команд")]
    Help,
    #[command(description = "Общий вес багажа: /bags <количество> <кг>")]
    Bags { count: u16, kg: u16 },
}

fn trip_router() -> Router {
    Router::new().message(commands::<Trip>(), trip)
}

async fn trip(msg: Ctx<Message>, cmd: Trip) -> HandlerResult {
    let answer = match cmd {
        Trip::Help => Trip::help_text(),
        Trip::Bags { count, kg } => format!("Итого: {} кг", u32::from(count) * u32::from(kg)),
    };
    msg.answer(answer).await?;
    Ok(())
}
```

Подключите `trip_router()` и вызовите `.publish_commands::<Trip>()` у диспетчера до `.run_polling(...)`. Ставьте маршруты команд перед общим `text()`: срабатывает первый подходящий фильтр.

[Команды с аргументами](examples/02_commands.rs) · [Фильтры](docs/book/ru/src/concepts/filters.md) · [Локализация меню](examples/12_localization.rs)

</details>

<details>
<summary><b>Состояние диалога · /where → город назначения</b></summary>

Боту нужно принять название города только **после** команды `/where`. Фильтр состояния отличит ответ на вопрос от обычного сообщения.

```rust
#[derive(States, Clone, Copy, PartialEq, Eq)]
enum Search {
    Destination,
}

fn search_router() -> Router {
    Router::new()
        .message(command("where"), ask_destination)
        .message(state(Search::Destination) & text(), show_destination)
}

async fn ask_destination(msg: Ctx<Message>, fsm: Fsm<Search>) -> HandlerResult {
    fsm.set(Search::Destination).await?;
    msg.answer("Куда летим?").await?;
    Ok(())
}

async fn show_destination(msg: Ctx<Message>, Text(city): Text, fsm: Fsm<Search>) -> HandlerResult {
    fsm.clear().await?;
    msg.answer(text!["Направление: ", bold(city)]).await?;
    Ok(())
}
```

Подключите `search_router()` и добавьте `.extension(FsmExtension::new(MemoryStorage::new()))` к диспетчеру. Макрос `text!` задаёт разметку через entities Telegram. Название вроде `A&B` отобразится без искажений.

[Анкета](examples/04_fsm.rs) · [Сцены](examples/17_scenes.rs) · [Выбор хранилища](docs/book/ru/src/concepts/state.md)

</details>

<details>
<summary><b>Собрать три маршрута в одном приложении</b></summary>

Оставьте `use paperplane::prelude::*;` и обработчики из быстрого старта. Добавьте три фрагмента выше, затем замените только `main`:

```rust
#[tokio::main]
async fn main() -> paperplane::Result<()> {
    let routes = router()
        .include(check_in_router())
        .include(trip_router())
        .include(search_router());

    Dispatcher::new(routes)
        .extension(FsmExtension::new(MemoryStorage::new()))
        .publish_commands::<Trip>()
        .run_polling(Bot::from_env()?)
        .await?;
    Ok(())
}
```

Попробуйте `/checkin`, `/bags 2 18` и `/where`. В меню Telegram попадут только команды из `Trip`.

</details>

---

## TestBot

### До нажатия

На входе — сообщение `/checkin`. Роутер выбирает `offer_seats`, обработчик отправляет две кнопки. На иллюстрациях показан тестовый сценарий, а не переписка реального пользователя.

<p align="center">
  <a href="docs/screenshots/check-in-start.png"><img src="docs/screenshots/check-in-start.png" width="24%" alt="Запуск без токена"></a>
  <a href="docs/screenshots/check-in-route.png"><img src="docs/screenshots/check-in-route.png" width="24%" alt="Выбор маршрута"></a>
  <a href="docs/screenshots/check-in-seat.png"><img src="docs/screenshots/check-in-seat.png" width="24%" alt="Кнопки выбора места"></a>
  <a href="docs/screenshots/check-in-click.png"><img src="docs/screenshots/check-in-click.png" width="24%" alt="Разбор нажатия"></a>
</p>

### После нажатия

В журнале отдельно видны ответ на нажатие и правка сообщения. `chat.expect_no_more_requests()` обнаружит лишнюю отправку. На последней карточке — отдельный замер разбора JSON, а не время ответа бота.

<p align="center">
  <a href="docs/screenshots/check-in-ack.png"><img src="docs/screenshots/check-in-ack.png" width="24%" alt="Подтверждение нажатия"></a>
  <a href="docs/screenshots/check-in-change.png"><img src="docs/screenshots/check-in-change.png" width="24%" alt="Изменение сообщения"></a>
  <a href="docs/screenshots/check-in-test.png"><img src="docs/screenshots/check-in-test.png" width="24%" alt="Проверка трёх запросов"></a>
  <a href="docs/screenshots/check-in-stats.png"><img src="docs/screenshots/check-in-stats.png" width="24%" alt="Сравнение времени разбора"></a>
</p>

[Проверить анкету](examples/11_testing.rs) · [Проверить запросы бота](docs/book/ru/src/testing.md) · [Запустить 39 рецептов](docs/book/ru/src/recipes/README.md)

---

## Как это работает

![Обновление проходит через фильтры и экстракторы, обработчик отправляет типизированный запрос](docs/screenshots/how-it-works.png)

`Dispatcher` принимает `Update` из long polling, вебхука или теста. Маршруты проверяются в порядке регистрации. Обработчик получает `User`, `Text` или `Data<T>` через аргументы функции, без ручного разбора JSON.

`Ctx<Message>` подставляет чат и тему. На `.await` запрос уходит через выбранный транспорт. В тесте тот же запрос записывает `FakeTelegram` без обращения к сети.

### Что происходит с каждым событием

| Событие | Маршрут | Результат |
| --- | --- | --- |
| `/checkin` | `command("checkin")` | `offer_seats` создаёт клавиатуру. |
| **12A** или **12C** | `callback::<Seat>()` | `select_seat` подтверждает нажатие и редактирует сообщение. |
| `/bags 2 18` | `commands::<Trip>()` | Обработчик получает два целых числа и отвечает общим весом багажа. |
| `/where`, затем `Париж` | `state(Search::Destination) & text()` | Обработчик сбрасывает состояние и форматирует название города через entities. |

> [!NOTE]
> **Срабатывает первый подходящий маршрут.** Команды и фильтры состояний размещайте выше общего обработчика `text()`. По умолчанию диспетчер обрабатывает сообщения одного чата по порядку, а разные чаты — параллельно.

---

## Результаты

### Бенчмарки

#### Обработка обновлений · 1.1.1 и 1.2.0

Со 100 маршрутами `text_eq` обработка 100 000 сообщений заняла **390 мс вместо 1 354 мс**. Верхний график учитывает разбор JSON, выбор маршрута и вызов обработчика. Нижний показывает, как быстро диспетчер разбирает очередь уже прочитанных событий с сохранением порядка внутри чата.

![Время на партию: ускорение в 2,60 раза с одним маршрутом и в 3,47 раза со 100 маршрутами. Обработка очереди из 4 000 событий ускорилась в 29,48 раза для одного чата, в 32,66 раза для четырёх и в 1,32 раза для 256 чатов.](benches/dispatch/dispatch.ru.png)

Медианы пяти прогонов каждой версии без сети. У графиков разные шкалы. Время ответа Telegram в замеры не входит. [Стенд и исходные данные](benches/dispatch) · [Повторить измерения](benches/README.md#dispatch-120)

#### Разбор JSON · сравнение библиотек

**JSON → `Update`**. Время на разбор одного обновления и освобождение объекта в микросекундах. Меньше — лучше. Шкала у всех графиков одинаковая.

![Текст: paperplane 1,997 мкс, teloxide-core 2,288 мкс, aiogram 11,595 мкс](benches/compare/text.ru.svg)

![Фото: paperplane 2,404 мкс, teloxide-core 2,767 мкс, aiogram 13,952 мкс](benches/compare/photo.ru.svg)

![Callback: paperplane 0,696 мкс, teloxide-core 0,624 мкс, aiogram 7,161 мкс](benches/compare/callback_query.ru.svg)

На этих входных данных paperplane быстрее разбирает текст и фото, а teloxide-core — callback. Сеть, обработчики и базы данных в замер не входят.

<details>
<summary>Условия измерения</summary>

`paperplane-types 1.1.0` и `teloxide-core 0.13.0` используют `serde_json::from_slice`, `aiogram 3.34.0` — `Update.model_validate_json`. Все три получают одни и те же [байты JSON](fixtures/updates/generated).

Один логический CPU Ryzen 7 5700X, Linux x86-64, Rust 1.101.0 в `release`, CPython 3.14.10. После прогрева — 15 серий по 1 000 разборов с чередованием библиотек. Показана медиана длительности серии, делённая на число разборов.

</details>

[Повторить измерение](benches/README.md#сравнение-с-teloxide-и-aiogram) · [Исходные замеры](benches/compare/results.json) · [Код стенда](benches/compare)

### Покрытие Bot API

`cargo xtask spec coverage` сверяет сгенерированный код Rust со [снимком Bot API 10.5](spec/bot-api.json). В нём [194 метода](https://docs.rs/paperplane-client/1.1.0/paperplane_client/struct.Bot.html) и [426 типов](https://docs.rs/paperplane-types/1.1.0/paperplane_types/).

| Проверка | Покрыто | Что сравниваем |
| --- | ---: | --- |
| Типы | **426 / 426** | Структуры и объединения в спецификации |
| Поля | **1 992 / 1 992** | Имена полей и типы Rust |
| Методы | **194 / 194** | Структуры запросов и методы клиента |
| Параметры | **997 / 997** | Обязательные и необязательные аргументы методов |

[Проверки CI](https://github.com/invokestring/paperplane/actions/workflows/ci.yml) · [Bot API watch](https://github.com/invokestring/paperplane/actions/workflows/bot-api-watch.yml) · [Фикстуры](fixtures/README.md)

---

## Ограничения

**Локальный тест проверяет запросы бота.** Он не докажет, что у бота есть права писать в конкретный чат или что Telegram примет платёж. Для живых проверок используйте отдельного бота.

**Локальный бенчмарк не измеряет время диалога.** В приложении добавляются время ответа базы, задержка сети и лимиты Telegram.

**Снимок Bot API привязан к версии.** Неизвестные обновления сохраняют исходный JSON. Чтобы вызывать новый метод с типизированными аргументами, понадобится выпуск библиотеки с его поддержкой.

### FAQ

<details>
<summary><b>Почему Cargo устанавливает paperplane-tg, а в коде написано paperplane?</b></summary>

`paperplane-tg` — имя пакета на crates.io, `paperplane` — имя библиотеки в Rust. Импортируйте `use paperplane::prelude::*;`. Переименовывать зависимость не нужно.

</details>

<details>
<summary><b>Тест прошёл, но бот не отвечает на /start. Что проверить?</b></summary>

`cargo test` не подключается к Telegram. Запустите `cargo run` с `BOT_TOKEN`. Проверьте, что тот же бот не запущен вторым процессом и что для polling не оставлен активный вебхук. [Подробнее о доставке обновлений](docs/book/ru/src/deploy/polling.md).

</details>

<details>
<summary><b>Нужно ли поднимать Redis или PostgreSQL?</b></summary>

Нет. Для запуска достаточно `MemoryStorage`. Чтобы диалоги пережили перезапуск без отдельного сервера, используйте SQLite. Для Redis и PostgreSQL тоже есть [готовые хранилища](docs/book/ru/src/concepts/state.md).

Если выбираете отдельную базу для состояний, рекомендуем [Tarantool](https://www.tarantool.io/) и [tarant](https://github.com/voilecx/tarant) — асинхронный клиент для Rust на Tokio. Готового адаптера Tarantool в paperplane нет: реализуйте [Storage](https://docs.rs/paperplane-fsm/1.1.0/paperplane_fsm/trait.Storage.html) и передайте его в `FsmExtension::new`.

</details>

<details>
<summary><b>Что произойдёт, когда Telegram добавит новый вид обновлений?</b></summary>

Неизвестный вид попадёт в `UpdateKind::Unknown` с исходным JSON. [Bot API watch](https://github.com/invokestring/paperplane/actions/workflows/bot-api-watch.yml) отслеживает версии спецификации. Для использования опубликованного крейта запускать генератор не нужно.

</details>

---

## Репозиторий

[Клиент](crates/paperplane-client) · [Роутер](crates/paperplane-dispatch) · [Состояния](crates/paperplane-fsm) · [Тесты ботов](crates/paperplane-test) · [Примеры](examples) · [Шаблон](templates/bot) · [Изменения](CHANGELOG.md)

В основе проекта — [Tokio](https://tokio.rs/), [Serde](https://serde.rs/), [reqwest](https://docs.rs/reqwest/) и [axum](https://docs.rs/axum/). Установите [paperplane-tg из crates.io](https://crates.io/crates/paperplane-tg) или откройте [справочник API](https://docs.rs/paperplane-tg/latest/paperplane/).

### Примеры

| Сценарий | Пример | Что в нём посмотреть |
| --- | --- | --- |
| Магазин | [Каталог и кнопки](examples/03_keyboards.rs) · [Telegram Stars](examples/09_payments.rs) | Типизированные callback data, изменение карточки, оплата |
| Анкета | [FSM](examples/04_fsm.rs) · [Сцены](examples/17_scenes.rs) | Ввод по шагам, отмена и возврат назад |
| Помощник | [Команды](examples/02_commands.rs) · [Стриминг](examples/13_streaming.rs) | Разбор аргументов и потоковый ответ с кнопкой остановки |
| Редакция | [Форматирование](examples/05_formatting.rs) · [Альбомы](examples/07_albums.rs) | Разметка через entities без экранирования, медиагруппы |
| Сервис | [Вебхук на axum](examples/10_webhook.rs) · [Несколько ботов](examples/18_multibot.rs) | Свой HTTP-сервер, общие маршруты и разные зависимости |
| Набор тестов | [Диалоги](examples/11_testing.rs) | Нажатия, переходы между состояниями и снимки переписки |

[Все примеры](examples/README.md) · [39 рецептов](docs/book/ru/src/recipes/README.md) · [Шаблон бота с Docker и CI](templates/bot)

<details>
<summary><b>Фичи и сборка только с клиентом</b></summary>

По умолчанию включены `reqwest`, `dispatch`, `macros`, `fsm` и `utils`. Добавьте нужные возможности в ту же строку зависимости:

```toml
paperplane-tg = { version = "1.1", features = ["webhook", "redis", "i18n"] }
```

| Фичи | Возможности |
| --- | --- |
| `webhook` | Вебхуки на axum вместо long polling |
| `redis`, `postgres`, `sqlite` | Хранение состояния диалогов между перезапусками |
| `i18n` | Локализация на Fluent |
| `throttle`, `metrics` | Ограничение частоты запросов и метрики |
| `chrono`, `time` | Преобразования времени |

Если нужно только [вызывать методы Telegram](examples/14_client_only.rs), оставьте HTTP-клиент без диспетчера и FSM:

```toml
paperplane-tg = { version = "1.1", default-features = false, features = ["reqwest"] }
```

</details>

<details>
<summary><b>Переход с aiogram или teloxide</b></summary>

| Знакомый API | Что использовать в paperplane |
| --- | --- |
| `@router.message(Command("start"))` в aiogram | `.message(command("start"), welcome)` |
| `FSMContext` в aiogram | `Fsm<State, Data>` с типизированным состоянием и данными |
| `Update::filter_message().endpoint(...)` в teloxide | Маршрут для сообщений с фильтром и асинхронным обработчиком |
| `dptree::deps!` в teloxide | Передайте зависимость через `.data(value)` и получите `Data<T>` в обработчике |

[Переход с aiogram 3](docs/book/ru/src/migration/aiogram.md) · [Переход с teloxide](docs/book/ru/src/migration/teloxide.md)

</details>

<details>
<summary><b>Структура проекта</b></summary>

```text
crates/
├── paperplane-tg         фасад и prelude
├── paperplane-types      типы Telegram Bot API
├── paperplane-client     Bot, запросы и транспорт
├── paperplane-dispatch   маршруты, фильтры и middleware
├── paperplane-fsm        состояния и хранилища
├── paperplane-macros     derive для команд, кнопок и состояний
├── paperplane-utils      текст, клавиатуры и Mini Apps
├── paperplane-i18n       локализация на Fluent
└── paperplane-test       TestBot и FakeTelegram
examples/                 работающие боты и рецепты
spec/                     снимок спецификации Telegram
xtask/                    парсер, генератор и проверки проекта
benches/                  сравнения и методика измерений
```

</details>

### Документация

- **Разработка:** [книга на русском](docs/book/ru/src/introduction.md) · [English book](docs/book/en/src/introduction.md) · [справочник](docs/guide.md) · [docs.rs](https://docs.rs/paperplane-tg/latest/paperplane/).
- **Миграция:** [с aiogram](docs/book/ru/src/migration/aiogram.md) · [с teloxide](docs/book/ru/src/migration/teloxide.md).
- **Развёртывание:** [polling](docs/book/ru/src/deploy/polling.md) · [вебхук](docs/book/ru/src/deploy/webhook.md) · [Docker](docs/book/ru/src/deploy/docker.md) · [systemd](docs/book/ru/src/deploy/systemd.md).
- **Под капотом:** [архитектура](docs/architecture.md) · [генерация из Bot API](codegen/README.md) · [производительность](docs/book/ru/src/performance.md).

### Участие в разработке

Предложить правку может каждый. Для первого PR можно написать тест, который воспроизводит проблемный диалог без токена бота.

1. [Создайте форк](https://github.com/invokestring/paperplane/fork) и ответвитесь от `main`.
2. Запустите тесты для своей правки. Например, для бота регистрации: `cargo test -p paperplane-tg --example check_in`.
3. [Откройте pull request](https://github.com/invokestring/paperplane/compare). Опишите ожидаемое поведение и приложите команду для проверки.

[Сообщить об ошибке или предложить функцию](https://github.com/invokestring/paperplane/issues/new/choose) · [Правила участия](CONTRIBUTING.md) · [Приватный отчёт о безопасности](SECURITY.md)

### Лицензия

[MIT](LICENSE-MIT) или [Apache-2.0](LICENSE-APACHE) — на ваш выбор.
