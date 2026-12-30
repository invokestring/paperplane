# примеры

Примеры зарегистрированы как targets `paperplane-tg` и используют общий фасад.

## Первый запуск без токена

```sh
cargo run -q -p paperplane-tg --example check_in -- 12A
```

[check_in](26_check_in.rs) отправляет `/checkin` через `TestBot`, нажимает кнопку
и печатает журнал запросов. Замените `12A` на `12C`, чтобы выбрать место у прохода.
Для настоящего бота задайте `BOT_TOKEN` и передайте `--live` вместо номера места.

## Остальные примеры

- `cargo run -p paperplane-tg --example echo` — копирует сообщение в исходный чат.
- `cargo run -p paperplane-tg --example commands` — derive `BotCommands`, разбор
  аргументов, публикация меню и ответ с разметкой через `text!`.
- `cargo run -p paperplane-tg --example keyboards` — каталог с `InlineKeyboard`,
  типизированные callback data и редактирование сообщения после нажатия.
- `cargo run -p paperplane-tg --example fsm` — анкета из двух шагов на `Fsm` с
  `MemoryStorage` и отменой.
- `cargo run -p paperplane-tg --example formatting` — карточка заказа через `text!`,
  длинный отчёт частями через `split_text`, входящее сообщение в HTML и MarkdownV2.
- `cargo run -p paperplane-tg --example settings` — defaults, retry, middleware,
  зависимости, фильтр администратора и обработчики ошибок.
- `cargo run -p paperplane-tg --example albums` — приём альбома одним событием и
  ответ новым альбомом.
- `cargo run -p paperplane-tg --example inline` — поиск по JSON-каталогу.
- `cargo run -p paperplane-tg --example payments` — инвойс в Telegram Stars,
  подтверждение pre-checkout и благодарность за оплату.
- `cargo run -p paperplane-tg --features webhook --example webhook` — вебхук внутри
  своего axum-приложения: `/health` рядом с маршрутом Telegram, секретный токен.
- `cargo run -p paperplane-tg --example testing` — бот с анкетой и магазином, рядом
  с которым лежат его тесты на `paperplane-test`: диалог, нажатие кнопки, транскрипт.
- `cargo run -p paperplane-tg --features i18n --example localization` — приветствие и
  число непрочитанных на языке пользователя через `t!`, локализованное меню команд.
- `cargo run -p paperplane-tg --example streaming` — ответ «нейросети» по словам через
  `answer_streaming` с кнопкой остановки.
- `cargo run -p paperplane-tg --example client_only` — только клиент без диспетчера:
  `get_me`, сообщение с разметкой, реакция и `get_updates`.
- `cargo run -p paperplane-tg --example business` — автоответ клиентам бизнес-аккаунта,
  пока владелец занят: сообщение отмечается прочитанным, владельца бот не трогает.
- `cargo run -p paperplane-tg --example guest` — гостевой бот считает слова и символы
  в сообщении, на котором его позвали.
- `cargo run -p paperplane-tg --example scenes` — опрос из двух сцен с переходами
  `goto`, `back` и `leave`.
- `cargo run -p paperplane-tg --example multibot` — один диспетчер для двух ботов со
  своими данными у каждого; токены в `SHOP_BOT_TOKEN` и `SUPPORT_BOT_TOKEN`.
- `cargo run -p paperplane-tg --features throttle --example broadcast` — рассылка
  сообщения подписчикам с отчётом: доставлено, заблокировали, ошибки.
- `cargo run -p paperplane-tg --example mini_app` — бэкенд Mini App на axum: проверка
  `initData` и подтверждение заказа в чате.
- `cargo run -p paperplane-tg --example moderation` — бан автора сообщения по ответу
  администратора и разбор заявок на вступление.
- `cargo run -p paperplane-tg --example reactions` — бот ставит реакцию на сообщения и
  благодарит за лайк.
- `cargo run -p paperplane-tg --example polls` — обычный опрос и викторина с проверкой
  ответа.
- `cargo run -p paperplane-tg --example rich_messages` — отчёт одним rich-сообщением:
  заголовок, таблица, список, цитата, кнопка.
- `cargo run -p paperplane-tg --example local_api` — работа с локальным Bot API
  сервером: свой `api_url`, выход из облака, файлы без скачивания по сети.
- `cargo run -p paperplane-tg --example recipes` — 39 рецептов из книги одним ботом:
  каждый рецепт — отдельный модуль в `examples/recipes/` со своим роутером и тестом.

`grafana/paperplane.json` — дашборд Grafana для метрик feature `metrics`: апдейты,
длительность хендлеров, запросы и ошибки Bot API, flood wait. тест фасада
`grafana_dashboard` проверяет, что дашборд строится ровно по тем метрикам, которые
выпускает paperplane.

Для запуска с Telegram нужен `BOT_TOKEN`. Пример settings выводит tracing в консоль;
замените список `ADMINS` своими ID перед запуском. `/start` приветствует пользователя,
`/stats` показывает администратору число пользователей с последней наблюдаемой
блокировкой бота. ошибка BotBlocked сохраняет ID, успешный ответ снимает признак.
состояние хранится в памяти процесса и не переживает перезапуск.

commands отвечает на `/start`, `/help` и `/mute <username> <минуты>`; имя в ответе
выделено bold через entities, поэтому `<`, `>` и `&` в нём остаются текстом. ошибка
разбора аргументов возвращается из Dispatcher, а не превращается в молчание.

keyboards хранит каталог и остатки в памяти процесса. `/catalog` показывает товары
по два в строке и ссылку на сайт отдельной строкой. нажатие резервирует товар,
отвечает на callback и заменяет текст сообщения; если товара нет или он закончился,
хендлер завершается ошибкой до любых запросов, остаток не меняется. клавиатура
собирается вызовом `build()?`: callback data, которые не помещаются в 64 байта,
дают ошибку вместо обрезки.

fsm ведёт отдельную анкету для каждого чата: `/signup`, имя, возраст. нечисловой
возраст оставляет состояние и просит повторить, `/cancel` очищает состояние и
убирает reply-клавиатуру. данные хранятся в `MemoryStorage` и не переживают
перезапуск; для постоянного хранения замените его на `RedisStorage` или
`PostgresStorage`.

formatting отвечает на `/order` карточкой с жирным текстом, кодом, ссылкой,
упоминанием и раскрываемой цитатой — всё через entities, без экранирования и без
`parse_mode`. `/report` отправляет длинный текст частями не длиннее 4096 единиц
UTF-16, которые в сумме дают исходный текст. на любой другой текст бот отвечает его
разметкой в HTML и MarkdownV2.

payments отвечает на `/donate` инвойсом на 100 Stars, одобряет каждый pre-checkout
запрос и благодарит за полученный платёж с суммой. ошибка Telegram при одобрении
возвращается из Dispatcher. реальные платежи при проверках не выполняются.

albums считает файлы и фотографии во входящем альбоме и отвечает альбомом из двух
фотографий с общей подписью; файл `cat.jpg` должен лежать в рабочем каталоге.
одиночная фотография альбомом не считается.

inline дополнительно читает путь `CATALOG_PATH`. файл содержит JSON-массив объектов
с числовым `id` и строковыми `title` и `summary`. поиск по названию и описанию
не учитывает регистр, возвращает до 20 результатов. название выделяется bold через
entities с длиной в UTF-16; символы `<`, `>` и `&` сохраняются как обычный текст.
ошибки чтения и JSON не заменяются пустым каталогом.

webhook регистрирует адрес `https://bot.example.com/telegram` с секретом из
`WEBHOOK_SECRET` и слушает `0.0.0.0:8080`; запросы без верного секрета получают 401.

broadcast рассылает копию сообщения, на которое администратор ответил командой
`/broadcast`. клиент собран с `Throttle::default()`, поэтому лимиты Telegram
соблюдаются сами. список подписчиков и `ADMINS` заданы в коде примера.

mini_app принимает `POST /orders` с заголовком `Authorization: tma <initData>` и
названием товара в теле. подпись проверяется токеном бота, данные старше часа
отклоняются; подтверждение уходит пользователю из `initData`.

moderation: `/ban` в ответ на сообщение банит его автора и удаляет сообщение; команду
выполняют только `ADMINS`. заявку на вступление бот одобряет, если у пользователя есть
username, иначе отклоняет.

polls хранит правильные ответы викторин в памяти процесса по id опроса, поэтому
после перезапуска на старые викторины бот не отвечает.

local_api читает `BOT_API_URL` (адрес своего сервера) и `ARCHIVE_DIR`. с
`LEAVE_CLOUD_API` бот сначала вызывает `logOut` в облачном API — это обязательный шаг
переезда. локальный сервер отдаёт абсолютный путь к файлу, и `download_to_path`
копирует его с диска; в архиве файл называется по `file_unique_id`, имя от
пользователя в путь не попадает.

проверки не читают токен, не запускают polling и не обращаются к Telegram:

```sh
cargo test -p paperplane-tg --examples
cargo test --workspace --all-targets --all-features
```

тесты подают fake-апдейты настоящему Dispatcher и проверяют реальные запросы Bot
через MockTransport и типизированный Journal. в каждом примере есть ещё модуль
`dialogs` с теми же сценариями на `TestBot`: бот разговаривает с фейковым Telegram,
а тест пишет сообщения, нажимает кнопки и проверяет ответы.

testing показывает, как тестировать своего бота: `TestBot::new(router)`,
`bot.private_chat(fake::user())`, `chat.send`, `chat.click`, `chat.expect_message()`,
`chat.expect_callback_answer()`, `chat.expect_edit()`, `chat.expect_no_more_requests()`
и снимок транскрипта через `insta::assert_snapshot!(bot.transcript(), @"...")`. `main` компилируется отдельно через
`cargo check -p paperplane-tg --examples`. targets требуют features dispatch и
reqwest, а commands, keyboards и fsm — ещё macros, utils и fsm; все они включены
по умолчанию.

`cargo package` публикуемых библиотек исключает внешние targets из examples/ с
предупреждением; эти примеры запускаются из checkout и проверяются в workspace CI.
