# справочник paperplane

[← к главной странице](../README.md)

подробные примеры API и описание поведения компонентов. быстрый старт —
в [README](../README.ru.md#быстрый-старт), последовательное обучение —
в [книге](book/ru/src/introduction.md).

## Только клиент

зависимости приложения:

```toml
[dependencies]
paperplane-tg = "1.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

для работы из локального checkout замените зависимость `paperplane-tg` на путь
к `crates/paperplane-tg`. задайте `BOT_TOKEN` и замените `ChatId(123)` своим чатом,
в котором бот может отправлять сообщения и реакции.

```rust
use paperplane::types::{ChatId, MessageEntity, ReactionTypeEmoji};
use paperplane::{Bot, FormattedText};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let bot = Bot::from_env()?;
    let me = bot.get_me().await?;
    let length = i64::try_from(me.first_name.encode_utf16().count())?;
    let text = FormattedText::with_entities(
        format!("Я {}", me.first_name),
        [MessageEntity::new("bold", 2, length)],
    );
    let sent = bot
        .send_message(ChatId(123), text)
        .disable_notification(true)
        .await?;
    bot.set_message_reaction(sent.chat.id, sent.message_id)
        .reaction([ReactionTypeEmoji::new("🔥")])
        .await?;
    let updates = bot.get_updates().timeout(30).await?;
    println!("получено обновлений: {}", updates.len());
    Ok(())
}
```

Полный пример клиента без диспетчера — [client_only](../examples/14_client_only.rs).
разметка имени задаётся entities с UTF-16 смещениями. код README проверяется
компиляцией в CI; этот gate не запускает приложение и не обращается к Telegram.

`FormattedText::try_concat` соединяет текст и переносит offsets правой части
в UTF-16, сохраняя поля entities. `validate_entities()` проверяет границы,
вложенность и пересечения. обе операции возвращают `FormattedTextError` при
невалидных диапазонах или разрыве суррогатной пары. `try_concat` также требует
явного разбора `Html`/`MarkdownV2` перед соединением с entities. исходные
конструкторы продолжают сохранять переданную строку и metadata без изменений.

## форматирование без экранирования

с feature `utils` (включена по умолчанию) prelude содержит макрос `text!` и
хелперы для каждого типа entity:

```rust
use paperplane::prelude::*;

fn card(order_id: u64, url: &str, support: UserId, details: &str) -> StyledText {
    text![
        bold("Заказ №"), bold(order_id.to_string()), "
",
        "Сумма: ", code("5 ⭐"), "
",
        link("Открыть заказ", url), " · ", mention("поддержка", support), "
",
        expandable_quote(details),
    ]
}
```

`text!` и хелперы не возвращают ошибок: результат `StyledText` всегда хранит
entities с корректными UTF-16 смещениями (эмодзи, ZWJ, суррогатные пары) и
правильной геометрической вложенностью. строки вставляются буквально, поэтому
`<`, `&` и `*` экранировать не нужно, а `parse_mode` из `Defaults` к такому тексту
не применяется. `StyledText` принимается везде, где ожидается `FormattedText`:
в `send_message`, `caption`, `InputTextMessageContent::new` и шорткатах `Ctx`.

| Хелпер | Entity |
| --- | --- |
| `bold`, `italic`, `underline`, `strikethrough`, `spoiler` | одноимённые стили |
| `code`, `pre`, `pre_with_language` | моноширинный текст; принимают только строку |
| `link`, `mention` | `text_link` (для `mention` — `tg://user?id=`) |
| `text_mention` | `text_mention` с `User` |
| `custom_emoji` | `custom_emoji` с идентификатором |
| `blockquote`/`quote`, `expandable_blockquote`/`expandable_quote` | цитаты |
| `date_time`, `date_time_with_format` | `date_time` |
| `username`, `hashtag`, `cashtag`, `bot_command`, `url`, `email`, `phone_number` | автоматически распознаваемые типы |
| `entity(text, kind)` | любой тип, включая будущие |

части собираются также через `collect()`, `extend` и `push`. пустой текст не
получает entity. ограничения Bot API на сочетания типов (стиль вокруг `code`,
ссылка внутри ссылки, цитата внутри цитаты) проверяет `StyledText::validate()`;
готовый `FormattedText` с entities превращается в часть через `StyledText::try_from`,
а `Html`/`MarkdownV2` отклоняются до их явного разбора.

## HTML: рендер и разбор

```rust
use paperplane::prelude::*;

fn round_trip(msg: &Message) -> Result<StyledText, html::HtmlError> {
    let as_html = msg.html_text();
    html::parse(&as_html)
}
```

`msg.html_text()` возвращает текст или подпись входящего сообщения в HTML-разметке
Bot API; метод доступен и у `Ctx<Message>`. он не паникует на любых entities:
пересекающиеся диапазоны закрываются и открываются заново, диапазоны вне текста и
внутри суррогатной пары пропускаются. `html::render(&styled)` делает то же для
`StyledText`, `html::escape` заменяет `&`, `<`, `>` и `"`.

`html::parse` разбирает разметку так же, как сервер Telegram: все теги и синонимы из
раздела Formatting options, `<pre><code class="language-..">`, атрибуты в двойных и
одинарных кавычках и без кавычек, числовые ссылки и `&lt; &gt; &amp; &quot;`;
неизвестная `&name;` остаётся текстом, пустой тег не создаёт entity, `</>` закрывает
текущий тег. ошибки `HtmlError` несут смещение в байтах. `tg://user?id=` остаётся
`text_link`, как в хелпере `mention`. для любого текста из `text!`
`html::parse(&html::render(&text))` возвращает исходный `StyledText`.

## MarkdownV2: рендер и разбор

`msg.markdown_text()`, `markdown::render(&styled)`, `markdown::parse` и
`markdown::escape` работают так же, как их HTML-аналоги, но для синтаксиса MarkdownV2:
`*жирный*`, `_курсив_`, `__подчёркнутый__`, `~зачёркнутый~`, `||спойлер||`, `` `код` ``,
блоки с языком, `[ссылка](url)`, `![эмодзи](tg://emoji?id=..)`,
`![время](tg://time?unix=..&format=..)`, цитаты `>` и раскрываемые цитаты с `||` в конце.

разбор повторяет серверный: экранирование `\` для символов с кодами 1–126, свои
правила внутри `code`/`pre` и в адресе ссылки, жадный `__`, цитата до первой строки
без `>`. ошибки `MarkdownError` называют зарезервированный символ или незакрытую
entity и смещение в байтах. цитата в результате разбора включает завершающий перевод
строки, как на сервере.

рендер всегда выдаёт разметку, которую разбор принимает, и сохраняет текст. там, где
MarkdownV2 неоднозначен, он вставляет пустую entity-разделитель: `_a_**_b_` для двух курсивов подряд и
`**` перед второй из двух соседних цитат. то, что синтаксис выразить не может, выводится без разметки: entity
внутри `code`/`pre`, цитата не с начала строки или не до конца строки, вложение
entity того же типа, язык блока с пробелом или обратной кавычкой.

## длинные сообщения

```rust
use paperplane::prelude::*;

async fn report(bot: &Bot, chat: ChatId, long_report: StyledText) -> paperplane::Result<()> {
    for part in split_text(long_report, MESSAGE_TEXT_LIMIT) {
        bot.send_message(chat, part).await?;
    }
    Ok(())
}
```

`split_text` делит строку или `StyledText` на части не длиннее лимита в единицах
UTF-16 (`MESSAGE_TEXT_LIMIT` — 4096, `CAPTION_LIMIT` — 1024). части в сумме дают
исходный текст без потерь, entities на стыке продолжаются в следующей части со
своими смещениями. разрез выбирается во второй половине окна по убыванию
предпочтения: конец абзаца, конец строки, конец предложения, пробел, граница символа.
ссылки, код, эмодзи и другие неделимые entities по возможности остаются целыми;
стили и цитаты делятся свободно. суррогатная пара не разрывается; длиннее лимита
часть бывает только тогда, когда в лимит не помещается один символ.

## расширения типов

с feature `utils` prelude добавляет методы к типам Bot API:

- `user.full_name()` — имя и фамилия одной строкой;
- `user.mention()` — `StyledText` с полным именем и ссылкой `tg://user?id=`, готовый
  для `text!`;
- `chat.title_or_name()` — название, иначе имя и фамилия, иначе `@username`, иначе
  идентификатор чата;
- `message.link()` — ссылка на сообщение супергруппы или канала:
  `https://t.me/<username>/<id>` для публичных и `https://t.me/c/<внутренний id>/<id>`
  для приватных, с идентификатором темы для сообщений в темах; для личных чатов и
  обычных групп — `None`.

## deep links

```rust
use paperplane::prelude::*;

fn invite(order: &str) -> Result<String, deep_link::DeepLinkError> {
    deep_link::start("paperplane_bot", deep_link::encode_payload(order))
}

async fn on_start(link: DeepLink) -> HandlerResult {
    let order = String::from_utf8(deep_link::decode_payload(&link.payload)?)?;
    tracing::info!(%order, "opened from a deep link");
    Ok(())
}
```

`deep_link::start`, `startgroup` и `startapp` строят ссылки `https://t.me/<бот>?...`.
payload проверяется по правилам Telegram: только `A-Z`, `a-z`, `0-9`, `_` и `-`, до
64 символов для `start` и `startgroup`, до 512 для `startapp`; имя бота принимается
с `@` или без. пустой payload даёт ссылку без значения параметра. `encode_payload`
кодирует произвольные байты в base64url без дополнения (48 байт занимают ровно 64
символа), `decode_payload` принимает оба вида записи. входящую ссылку принимает
фильтр `deep_link()` с экстрактором `DeepLink`.

## проверка данных WebApp и Login Widget

```rust
use std::time::Duration;

use paperplane::prelude::*;

fn web_app_user(init_data: &str, token: &Token, now: UnixTime) -> Option<UserId> {
    let data = web_app::validate(init_data, token).ok()?;
    if data.is_expired(now, Duration::from_secs(3600)) {
        return None;
    }
    Some(data.user?.id)
}
```

- `web_app::validate(init_data, &token)` проверяет `hash` по HMAC-SHA256 от токена
  бота и возвращает `WebAppInitData` с типизированными `user`, `receiver`, `chat`.
- `web_app::validate_signature(init_data, bot_id, Environment::Production)` проверяет
  подпись Ed25519 открытым ключом Telegram — для сторонних сервисов без токена;
  `validate_signature_with_key` принимает ключ явно.
- `login_widget::validate(fields, &token)` проверяет данные Login Widget и возвращает
  `LoginWidgetData`.

хэш и подпись сравниваются за константное время. разбор полей происходит только
после успешной проверки, ошибки `ValidationError` называют поле и не содержат ни
значений, ни токена. срок годности проверяется отдельно: `is_expired(now, max_age)`
с явными часами.

## вебхук

```rust
use paperplane::prelude::*;

async fn telegram_routes(dispatcher: &Dispatcher, bot: Bot, secret: String) -> paperplane::Result<axum::Router> {
    let webhook = dispatcher
        .webhook(bot, "https://bot.example.com/telegram")
        .secret_token(secret)
        .drop_pending_updates(true)
        .register()
        .await?;
    Ok(axum::Router::new().nest("/telegram", webhook.into_router()))
}
```

feature `webhook` добавляет приём апдейтов через axum. `register()` вызывает
`setWebhook` с адресом, секретом, списком `allowed_updates` роутера и
`drop_pending_updates`; `prepare()` строит обработчик без обращения к Telegram.
`into_router()` возвращает `axum::Router` с одним маршрутом `POST /`, который
встраивается в своё приложение через `nest`.

обработчик отвечает:

| Статус | Когда |
| --- | --- |
| 200 | апдейт обработан, не подошёл ни одному маршруту или ошибка принята наблюдателем `.error()` |
| 401 | заголовок `X-Telegram-Bot-Api-Secret-Token` отсутствует или не совпал (сравнение за константное время) |
| 400 | тело не является апдейтом |
| 413 | тело больше лимита (`body_limit`, по умолчанию 1 МиБ) |
| 500 | хендлер вернул ошибку, которую никто не обработал — Telegram повторит доставку |
| 503 | диспетчер останавливается |

секрет проверяется до чтения тела и не попадает в `Debug`.

без своего приложения достаточно одной строки:

```rust
use paperplane::prelude::*;

async fn serve(dispatcher: &Dispatcher, bot: Bot) -> paperplane::Result<()> {
    let webhook = paperplane::Webhook::new("https://bot.example.com/telegram").listen("0.0.0.0:8080");
    dispatcher.run_webhook(bot, webhook).await?;
    Ok(())
}
```

`run_webhook` делает то же, что `run_polling`, но с вебхуком: проверяет бота через
`getMe`, публикует команды, запускает startup-хендлеры, регистрирует вебхук, слушает
адрес из `listen` (по умолчанию `0.0.0.0:8443`) и обслуживает путь из URL вебхука.
по сигналу ОС или `dispatcher.shutdown()` сервер перестаёт принимать запросы,
активные хендлеры дорабатывают в пределах `shutdown_timeout`, затем выполняются
shutdown-хендлеры. `serve_webhook` принимает готовый `TcpListener` и свой сигнал
остановки.

первый ответ на апдейт можно отправить прямо в HTTP-ответе вебхука, без отдельного
запроса к Telegram:

```rust
use paperplane::prelude::*;

async fn ping(msg: Ctx<Message>, reply: WebhookReply) -> HandlerResult {
    reply.send(msg.answer("pong")).await?;
    Ok(())
}
```

`WebhookReply::send` кладёт запрос в ответ вебхука, если апдейт пришёл через вебхук,
ответ ещё свободен и запрос не содержит загружаемых файлов; иначе запрос
выполняется обычным образом. поэтому один и тот же хендлер работает под вебхуком,
polling и `feed`. результат метода Telegram в этом случае не возвращает, поэтому
`send` отдаёт `()`. если хендлер завершился ошибкой, ответ не отправляется.

дополнительные настройки:

- `telegram_ips_only(true)` принимает запросы только из сетей Telegram
  (`149.154.160.0/20` и `91.108.4.0/22`), остальным отвечает 403. адрес берётся из
  соединения: в своём приложении нужен
  `into_make_service_with_connect_info::<SocketAddr>()`, а за обратным прокси фильтр
  увидит адрес прокси — там фильтруйте на самом прокси.
- `background(true)` отвечает 200 сразу и обрабатывает апдейт в фоне; ошибки
  хендлеров тогда попадают только в журнал, Telegram доставку не повторяет.

## несколько ботов

один диспетчер обслуживает сколько угодно ботов. под polling достаточно передать
массив ботов, под вебхуком у каждого бота свой адрес: к пути из URL добавляется id
бота — id, а не токен, поэтому токен не попадает в журналы прокси:

```rust
use paperplane::prelude::*;

struct Shop(&'static str);

async fn greet(msg: Ctx<Message>, shop: Data<Shop>) -> HandlerResult {
    msg.answer(format!("добро пожаловать в {}", shop.0)).await?;
    Ok(())
}

async fn run(books: Bot, games: Bot) -> paperplane::Result<()> {
    let dispatcher = Dispatcher::new(Router::new().message(any(), greet))
        .bot_data(books.id(), Shop("книги"))
        .bot_data(games.id(), Shop("игры"));
    let webhook = Webhook::new("https://bot.example.com/telegram").secret_token("s3cret");
    dispatcher.run_webhook([books, games], webhook).await?;
    Ok(())
}
```

- `bot_data(bot_id, value)` кладёт значение в контекст только этого бота: его видят
  хендлеры апдейтов и lifecycle-хендлеры под polling, вебхуком и `feed`. значение
  того же типа из общего `data` для этого бота перекрывается.
- с несколькими ботами вебхуки регистрируются как
  `https://bot.example.com/telegram/<id бота>`; для одного бота тот же режим включает
  `Webhook::bot_id_in_path(true)`. запрос с неизвестным id получает 404 — после
  проверки секрета, так что без секрета список ботов не подобрать.
- `dispatcher.webhooks(bots, url)` даёт тот же обработчик для своего приложения axum,
  как `dispatcher.webhook(bot, url)` для одного бота.

### управляемые боты

бот-менеджер получает токен управляемого бота методом `getManagedBotToken`.
`Bot::managed_bot` делает из него готового `Bot` с тем же транспортом и настройками,
а экстрактор `Bots` подключает его к работающему диспетчеру:

```rust
use paperplane::prelude::*;

async fn adopt(event: Ctx<ManagedBotUpdated>, bot: Bot, bots: Bots) -> HandlerResult {
    let managed = bot.managed_bot(event.bot.id).await?;
    bots.remove(managed.id()).await?;
    bots.add(managed).await?;
    Ok(())
}

fn router() -> Router {
    Router::new().managed_bot(any(), adopt)
}
```

- `bots.add(bot)` проверяет бота через `getMe`, публикует команды, выполняет
  startup-хендлеры и после этого начинает опрос или регистрирует вебхук
  `<url>/<id бота>`. ошибка возвращается вызвавшему и диспетчер не останавливает.
  так же можно подключить ботов из своей базы в `on_startup`.
- `bots.remove(bot_id)` перестаёт принимать апдейты бота и сразу возвращает, был ли
  он подключён; уже взятые апдейты дорабатывают, затем выполняются shutdown-хендлеры
  этого бота. вебхук в Telegram при этом не удаляется — вызовите `delete_webhook`
  сами, если токен ещё действует.
- апдейт `managed_bot` приходит и при создании бота, и при смене токена, поэтому
  пример сначала убирает прежний экземпляр: `add` с тем же id дождётся его остановки.
- `Bot::with_token(token)` даёт бота с другим токеном и теми же настройками — для
  токена из `replace_managed_bot_token`.
- `Bots` доступен под `run_polling`, `run_webhook` и `serve_webhook`. вебхук без id
  бота в пути обслуживает одного бота и состав не меняет.

## троттлинг

feature `throttle` фасада заставляет бота самому держаться лимитов Telegram, не
дожидаясь ошибки 429:

```rust
use paperplane::prelude::*;
use paperplane::{Rate, Throttle};

fn bot(token: Token) -> paperplane::Result<Bot> {
    let throttle = Throttle::new().global(Rate::per_second(25)?);
    Ok(Bot::builder(token).throttle(throttle).build())
}
```

`Throttle::new()` — лимиты из документации Telegram:

| лимит | по умолчанию | настройка |
| --- | --- | --- |
| все сообщения бота | 30 в секунду | `global` |
| один чат | 1 в секунду | `chat` |
| группа, супергруппа, канал | ещё и 20 в минуту | `group` |
| платная рассылка (`allow_paid_broadcast`) | 1000 в секунду | `paid_broadcast` |

- под лимиты попадают методы, которые отправляют сообщения в чат: `send*`,
  `forwardMessage(s)`, `copyMessage(s)`. альбом и пакетная пересылка считаются по
  числу сообщений. `sendChatAction`, черновики, правки, удаления и чтение не
  задерживаются.
- запрос ждёт своей очереди внутри `.await`; сообщения одного чата уходят в порядке
  отправки, занятый чат не задерживает остальные.
- ответы на запросы (`answerCallbackQuery`, `answerInlineQuery` и другие `answer*`)
  учитываются в общем лимите, но проходят без очереди: рассылка не заставит
  пользователя ждать ответа на нажатие кнопки.
- сообщения с `allow_paid_broadcast` не учитываются в лимитах чата и общем лимите —
  у них свой.
- повтор после 429 проходит через троттлинг заново. `Bot::with_token` и
  `Bot::managed_bot` переносят настройку, но считают лимиты отдельно: у каждого
  бота в Telegram они свои.

## рассылки

`Broadcast` отправляет сообщение списку чатов и возвращает отчёт:

```rust
use std::sync::Arc;

use paperplane::prelude::*;

async fn announce(bot: Bot, storage: Arc<MemoryStorage>, chats: Vec<ChatId>) -> paperplane::Result<()> {
    let report = Broadcast::new(bot, chats)
        .checkpoint(storage, "spring-sale")
        .send(|bot, chat| bot.send_message(chat, "весенняя распродажа"))
        .await?;
    println!(
        "доставлено {}, заблокировали {}, ошибок {}",
        report.delivered,
        report.blocked.len(),
        report.failed.len()
    );
    Ok(())
}
```

- `send` принимает функцию, которая строит запрос для одного чата, — любой метод
  отправки. `copy(from_chat_id, message_id)` копирует одно сообщение всем.
- скорость задаёт троттлинг бота (feature `throttle`): рассылка держит до
  `concurrency` запросов одновременно (по умолчанию 30), а очередь троттлинга
  выпускает их в пределах лимитов Telegram. без троттлинга `429` обрабатывается
  обычными повторами клиента.
- `report.blocked` — чаты, где бота заблокировали, исключили или аккаунт удалён;
  их стоит убрать из списка. `report.failed` — остальные ошибки с текстом.
- `checkpoint(storage, id)` сохраняет прогресс в любое хранилище FSM после каждого
  ответа Telegram. если процесс упал или future рассылки сбросили, тот же вызов с тем
  же `id` и тем же списком продолжит с места остановки, а отчёт включит уже
  отправленное; повторно могут уйти только сообщения, ответ на которые не успели
  сохранить. законченная рассылка не отправляется второй раз — вызов вернёт её
  отчёт. другой список получателей для того же `id` — ошибка `RecipientsChanged`.

## наблюдаемость

**tracing.** каждый запрос к Bot API выполняется в span
`request{method, attempts, outcome, elapsed_ms}`; события повторов после `429` и
сетевых ошибок попадают внутрь него. `TracingMiddleware` открывает span
`update{update_id, kind, chat_id, user_id, outcome, elapsed_ms}`, и запросы
хендлера оказываются вложенными в апдейт:

```rust
use paperplane::prelude::*;

fn router() -> Router {
    Router::new().layer(TracingMiddleware)
}
```

токен, URL запроса и тексты сообщений в span-ы не попадают.

**метрики.** feature `metrics` фасада публикует метрики через крейт
[`metrics`](https://docs.rs/metrics); куда они уйдут, решает установленный в
приложении recorder (Prometheus, StatsD, OpenTelemetry):

| метрика | тип | метки |
| --- | --- | --- |
| `paperplane_updates_total` | counter | `kind`, `outcome` (`handled`, `unhandled`, `error`, `cancelled`) |
| `paperplane_update_duration_seconds` | histogram | `kind` |
| `paperplane_handler_duration_seconds` | histogram | `kind` |
| `paperplane_requests_total` | counter | `method`, `outcome` (`ok`, `api_error`, `timeout`, `transport_error`, ...) |
| `paperplane_request_duration_seconds` | histogram | `method` |
| `paperplane_api_errors_total` | counter | `method`, `code` |
| `paperplane_flood_wait_total` | counter | `method` |
| `paperplane_flood_wait_seconds` | histogram | `method` |

апдейты считаются в диспетчере (polling, вебхук, `feed`), запросы — после всех
повторов, flood wait — на каждый `429` с `retry_after`. id чатов и пользователей в
метки не входят, чтобы число рядов не росло вместе с аудиторией.

готовый дашборд Grafana — `examples/grafana/paperplane.json`: импортируйте его и
выберите источник Prometheus. перцентили строятся по `_bucket`, поэтому в
экспортёре задайте корзины для метрик `_seconds` (например,
`set_buckets` у `metrics-exporter-prometheus`).

## бизнес-аккаунты, гостевой режим, communities

**бизнес-аккаунты.** экстрактор `Business` даёт подключение бизнес-аккаунта, из
которого пришёл апдейт: владельца, права бота, а также `read` и `delete` с уже
подставленным `business_connection_id`. ответы через `msg.answer(...)` в бизнес-чате
подставляют подключение сами:

```rust
use paperplane::prelude::*;

async fn away(msg: Ctx<Message>, business: Business) -> HandlerResult {
    if business.is_owner(msg.from.as_ref()) || !business.can(|rights| rights.can_reply) {
        return Ok(());
    }
    business.read(&msg).await?;
    msg.answer("владелец скоро ответит").await?;
    Ok(())
}

fn dispatcher() -> Dispatcher {
    Dispatcher::new(Router::new().business_message(any(), away))
        .extension(BusinessConnections::new())
}
```

- `Business` есть в `business_message`, `edited_business_message`,
  `deleted_business_messages` и `business_connection`; в остальных апдейтах
  `Option<Business>` даёт `None`.
- без расширения `BusinessConnections` каждое извлечение спрашивает
  `getBusinessConnection`. расширение хранит подключения в памяти, обновляет их по
  апдейтам `business_connection` и добавляет этот вид в `allowed_updates`, не мешая
  собственным хендлерам `business_connection`.
- `is_owner` нужен, чтобы бот не отвечал на сообщения, которые владелец сам пишет
  клиентам: они тоже приходят как `business_message`.

**гостевой режим.** бота, которого позвали в чат, где его нет, Telegram присылает
апдейтом `guest_message`. ответ — один inline-результат через `answer_guest`;
`guest::text` собирает его из текста с разметкой:

```rust
use paperplane::prelude::*;

async fn reply(msg: Ctx<Message>) -> HandlerResult {
    msg.answer_guest(guest::text(text!["привет, ", bold("гость")]))?.await?;
    Ok(())
}
```

заголовок результата — первая непустая строка текста, обрезанная до 64 символов.

**communities.** методов для сообществ в Bot API нет: есть `ChatFullInfo.community` и
три сервисных сообщения. `msg.community_event()` сводит их в `CommunityEvent`:
`ChatAdded(&Community)`, `ChatJoined(&Community)` или `ChatRemoved`. фильтр
`content(ContentType::CommunityChatAdded)` и соседние варианты выбирают такие
сообщения в роутере.

## приём альбомов

```rust
use paperplane::prelude::*;

fn router() -> Router {
    Router::new().media_group(any(), album)
}

async fn album(group: Ctx<MediaGroup>) -> HandlerResult {
    group.answer(format!("Альбом из {} файлов", group.messages.len())).await?;
    Ok(())
}
```

Telegram присылает альбом отдельными сообщениями с общим `media_group_id`. если у
роутера есть наблюдатель `.media_group()`, диспетчер собирает такие сообщения по
боту, чату и `media_group_id` и вызывает хендлер один раз, когда новые части не
приходят 500 мс (или сразу, когда частей десять); время ожидания меняет
`Dispatcher::media_group_timeout`. в `group.messages` части упорядочены по
`message_id`, шорткаты `answer`, `reply` и `answer_media_group` отвечают в чат
альбома, остальное доступно через `group.origin()`.

части собранного альбома не попадают в `.message()`. если альбом не принял ни один
наблюдатель `.media_group()`, его части маршрутизируются как обычные сообщения.
без наблюдателя `.media_group()` ничего не собирается и не задерживается. при
корректной остановке собранные части обрабатываются сразу, не дожидаясь таймера.

## отправка альбомов

```rust
use paperplane::prelude::*;

async fn album(bot: &Bot, chat: ChatId) -> paperplane::Result<()> {
    bot.send_media_group(
        chat,
        MediaGroupBuilder::new()
            .photo(InputFile::path("cat.jpg"))
            .photo(InputFile::url("https://example.com/dog.jpg"))
            .caption(text![bold("Котики и собачки")]),
    )
    .await?;
    Ok(())
}
```

`MediaGroupBuilder` собирает элементы альбома в порядке добавления: `photo`, `video`,
`document`, `audio` и `media(..)` для заранее настроенного элемента. `caption`
задаёт подпись альбома — она ставится первому элементу при отправке, где бы в
цепочке ни была вызвана. построитель передаётся прямо в `send_media_group` и в
шорткат `answer_media_group`. ограничения Telegram на состав альбома (2–10
элементов, документы и аудио только с себе подобными) проверяет сервер.

## индикатор действия на время долгой работы

```rust
use paperplane::prelude::*;

async fn render(msg: Ctx<Message>) -> HandlerResult {
    let typing = msg.bot().send_chat_action(msg.chat.id, ChatAction::UploadPhoto);
    let picture = ChatActionSender::new(typing).run(draw_chart()).await?;
    msg.answer_photo(picture).await?;
    Ok(())
}

async fn draw_chart() -> InputFile {
    InputFile::path("chart.png")
}
```

`ChatActionSender::new(request).run(future)` отправляет действие и повторяет его
каждые 4,5 секунды, пока выполняется `future`, затем возвращает его результат.
работа, завершившаяся сразу, не вызывает ни одного запроса. если Telegram отклонил
действие, работа отменяется и возвращается `ChatActionError`. интервал меняется
через `interval(..)`. для целого хендлера то же делает флаг маршрута
`handler.with(ChatAction::Typing)`.

## платежи в Telegram Stars

```rust
use paperplane::prelude::*;

async fn invoice(msg: Ctx<Message>) -> HandlerResult {
    msg.answer_invoice("Поддержать проект", "Спасибо!", "donate:100", payments::STARS, payments::stars("Донат", 100))
        .await?;
    Ok(())
}

async fn refund(msg: Ctx<Message>, payment: SuccessfulPayment) -> HandlerResult {
    if let Some(user) = &msg.from {
        payment.refund(msg.bot(), user.id).await?;
    }
    Ok(())
}
```

- `payments::STARS` — код валюты Stars, `payments::stars(label, amount)` — список цен
  из одной позиции, как требует Telegram для Stars; `provider_token` не нужен.
- `payments::STAR_SUBSCRIPTION_PERIOD` — единственный допустимый период подписки
  (30 дней) для `create_invoice_link(..).subscription_period(..)`.
- у `SuccessfulPayment` появляются `is_stars()`, `is_subscription()`,
  `refund(bot, user)`, `cancel_subscription(bot, user)` и
  `restore_subscription(bot, user)` — они берут `telegram_payment_charge_id` из
  самого платежа.
- подтверждение оплаты — шорткаты `query.approve()` и `query.reject(..)`, входящий
  платёж — фильтр `successful_payment()` и экстрактор `SuccessfulPayment`.

## клавиатуры

```rust
use paperplane::prelude::*;

#[derive(CallbackData, Clone)]
#[callback(prefix = "buy")]
struct Buy {
    item: u32,
    quantity: u8,
}

fn catalog(titles: &[&str]) -> Result<InlineKeyboardMarkup, KeyboardError> {
    InlineKeyboard::new()
        .buttons(titles.iter().zip(1..).map(|(title, item)| {
            Button::callback(*title, Buy { item, quantity: 1 })
        }))
        .adjust([2])
        .row([Button::url("Сайт магазина", "https://example.com")])
        .build()
}
```

`row` добавляет строку целиком, `button` и `buttons` — по одной кнопке в строке,
`adjust([2, 1])` перераскладывает все уже добавленные кнопки по размерам строк,
повторяя последний размер. `Button` покрывает все действия inline-кнопки:
`callback` (типизированные данные), `callback_data` (строка), `url`, `web_app`,
`login_url`, `switch_inline_query`, `switch_inline_query_current_chat`,
`switch_inline_query_chosen_chat`, `copy_text`, `pay`, `callback_game`, `disabled`;
`style` и `icon_custom_emoji_id` оформляют любую кнопку.

callback data упаковываются в `build()`. данные длиннее 64 байт или с разделителем
внутри поля дают `KeyboardError::CallbackData` с текстом кнопки и исходным
`CallbackDataError` — ничего не обрезается и запрос не отправляется. результат
`build()?` передаётся в `.reply_markup(..)` отправки и редактирования сообщений.

```rust
use paperplane::prelude::*;

fn contacts() -> ReplyKeyboard {
    ReplyKeyboard::new()
        .row(["Да", "Нет"])
        .row([ReplyButton::request_contact("Отправить телефон")])
        .resize_keyboard(true)
        .one_time_keyboard(true)
}
```

постраничный список строится через `Pagination` и те же типизированные callback data:

```rust
use paperplane::prelude::*;

#[derive(CallbackData, Clone)]
#[callback(prefix = "page")]
struct Page {
    number: usize,
}

fn catalog(titles: &[String], page: usize) -> Result<InlineKeyboardMarkup, KeyboardError> {
    let pagination = Pagination::new(titles.len(), 10).page(page);
    InlineKeyboard::new()
        .buttons(titles[pagination.range()].iter().map(|title| Button::url(title, "https://example.com")))
        .pagination(pagination, |number| Page { number })
        .build()
}
```

страницы нумеруются с единицы; номер вне диапазона приводится к ближайшей существующей
странице, размер страницы 0 считается единицей. `range()` даёт индексы элементов
текущей страницы, `previous()` и `next()` — номера соседних страниц. `pagination(..)`
добавляет строку с кнопками `‹ N` и `N ›` только для существующих соседей; если
страница одна, строка не добавляется.

`ReplyKeyboard` безошибочен и передаётся в `.reply_markup(..)` напрямую, как и
`ReplyKeyboardRemove::new()` и `ForceReply::new()`. `ReplyButton` создаёт кнопки
`text`, `request_users`, `request_chat`, `request_managed_bot`, `request_contact`,
`request_location`, `request_poll` и `web_app`; строки становятся текстовыми кнопками.

## возможности 1.0

- все payload-ы, 982 параметра, `Request<M>` и шорткаты `Bot` генерируются
  из снимка спецификации; максимальные JSON проверяют полное покрытие.
- неизвестные поля и варианты enum-ов сохраняют совместимость с новыми ответами.
- `Defaults`, `FormattedText`, `Html` и `MarkdownV2` управляют исходящими значениями
  и разметкой, сохраняя явно заданные параметры.
- multipart поддерживает вложенные `InputFile`, `attach://`, байты, пути и
  одноразовые `AsyncRead`; чтение и передача потоковые.
- повторы 429 соблюдают `retry_after`; сетевые ошибки повторяются у get*-методов.
  настраиваются лимит, backoff, jitter, общий и отдельный request timeout.
- `download`, `download_to_path` и `download_file` поддерживают HTTP и локальный
  Bot API; запись в путь атомарно заменяет файл после успеха.
- `ApiErrorKind` классифицирует известные ошибки. `paperplane-test` предоставляет
  сценарный `MockTransport`, `journal.expect::<SendMessage>()` и `TestBot` с
  фейковым Telegram, который отвечает на send, edit, delete и callback-запросы;
  диалоги `bot.private_chat(user)` с `send`, `click` и `expect_message`, время на
  остановленных часах и транскрипт для snapshot-тестов; см. пример `testing`.

## диспетчер и примеры

- все виды апдейтов, экстракторы и Router observers генерируются из IR.
- фильтры и их комбинации, Data<T>, слои middleware и типизированные ошибки.
- обработка по порядку чата, общая конкурентность, отмена и timeout хендлера.
- несколько ботов, публикация команд, lifecycle и graceful shutdown с offset.
- fake-фабрики всех видов апдейтов и compile-fail проверки хендлеров.

[25 примеров](../examples/README.md) показывают echo, команды, клавиатуры с callback
data, FSM-анкету и сцены, форматирование, настройки с middleware, альбомы,
inline-каталог, платежи в Stars, вебхук в своём axum-приложении, тестирование бота,
локализацию, стриминг, только клиент, бизнес- и гостевой режим, несколько ботов,
рассылку, бэкенд Mini App, модерацию, реакции, опросы, rich-сообщения и локальный
Bot API сервер. они компилируются в CI и проверяются через настоящий Dispatcher с
MockTransport и `TestBot`, без сети. для проверки всех примеров:

```sh
cargo test -p paperplane-tg --examples
```

## типизированные команды

в рабочей версии `BotCommands` поддерживает enum с именованными и tuple-полями:

```rust
use paperplane::prelude::*;

#[derive(BotCommands, Clone)]
#[commands(rename_all = "lowercase")]
enum Command {
    #[command(description = "запустить бота", aliases("go", "begin"))]
    Start,
    #[command(description = "замьютить пользователя")]
    Mute { username: String, minutes: u32 },
    #[command(description = "сохранить текст", rename = "note")]
    SaveText(u64, #[command(rest)] String),
    #[command(hidden)]
    Internal,
}
```

зарегистрируйте `commands::<Command>()` в `Router::message` и принимайте
`Command` аргументом хендлера. `Command::commands()` и `Command::help_text()`
включают только видимые канонические имена; aliases и hidden продолжают
участвовать в разборе. `Dispatcher::publish_commands::<Command>()` публикует
список при запуске polling. по умолчанию имена имеют `snake_case`; также
доступны `rename_all = "lowercase"` и `rename` отдельного варианта.

каждое поле разбирается через `FromStr` один раз в фильтре. слова разделяются
Unicode-пробелами, одинарные и двойные кавычки позволяют передать пробелы внутри
слова. обратная косая черта экранирует следующий символ вне одинарных кавычек;
соседние фрагменты `pre" mid"post` составляют одно слово. `#[command(rest)]`
разрешён у последнего поля: начальные разделители пропускаются, оставшийся
текст сохраняется вместе с кавычками, обратными косыми чертами и конечными
пробелами. отсутствие обязательного хвоста — ошибка.

`CommandParseError` различает пропущенные и лишние аргументы, незакрытые кавычки,
оборванное экранирование и ошибки преобразования. смещения считаются в байтах
UTF-8 относительно `CommandMatch::args`; исходная ошибка `FromStr` доступна
через `source()`. тип её ошибки должен преобразовываться в `HandlerError`.
макрос реализует `FromContext`, извлекая клонированное значение из данных
фильтра. `#[paperplane(crate = "renamed")]` задаёт путь при переименовании
зависимости или прямом использовании `paperplane_dispatch`.

описания для языка и области задаются повторяемым `description_for`:

```rust
use paperplane::prelude::*;

#[derive(BotCommands, Clone)]
enum Menu {
    #[command(
        description = "begin",
        description_for(language_code = "ru", text = "начать"),
        description_for(scope = "all_private_chats", language_code = "ru", text = "личный запуск")
    )]
    Start,
    #[command(description_for(scope = "chat_member", chat_id = "-100", user_id = 42, text = "moderate"))]
    Moderate,
}
```

`Menu::command_sets()` возвращает `CommandSet` для каждой пары scope/language_code;
у каждого набора есть `commands`, `scope`, `language_code` и `help_text()`.
`description` задаёт описание в default scope без языка. все семь известных
scope поддерживаются: `default`, `all_private_chats`, `all_group_chats`,
`all_chat_administrators`, `chat`, `chat_administrators`, `chat_member`.
последние три требуют `chat_id` — строку с числовым ID или `@username`;
`chat_member` также требует положительный `user_id`. код языка — две строчные
ASCII-буквы. повторы описания одной команды для одной пары отклоняются макросом.

состав каждого набора задаётся явно: в него попадают команды с описанием для
этой пары, в порядке enum. добавьте `description_for` каждой нужной команде;
автоматического копирования команд между языками и scope нет. default-набор
возвращается всегда, даже пустой: публикация очищает его прежнее содержимое.
`hidden` исключает команду из всех наборов. scope управляет меню Telegram;
доступ к хендлеру задают фильтры роутера.

`publish_commands::<Menu>()` отправляет отдельный `setMyCommands` для каждого
набора до startup-хуков; ошибка или ответ `false` прекращает запуск. ручной
`BotCommands` сохраняет один default-набор, а `command_sets()` можно переопределить
и собрать через `CommandSet::new(...).scope(...).language_code(...)`.

## типизированные callback data

```rust
use paperplane::prelude::*;

#[derive(CallbackData, Clone)]
#[callback(prefix = "buy")]
struct Buy {
    item: u32,
    quantity: u8,
}

#[derive(CallbackData, Clone)]
#[callback(prefix = "shop", separator = "|")]
enum Shop {
    Reset,
    Select(u32),
    #[callback(rename = "edit")]
    Change { item: u32, quantity: u8 },
}
```

`Buy { item: 7, quantity: 2 }.pack()?` возвращает `buy:7:2`.
`Buy::unpack("buy:7:2")?` возвращает `Some(Buy { item: 7, quantity: 2 })`;
чужой prefix и неизвестный вариант enum дают `None`. варианты `Shop` используют
формат `shop|reset`, `shop|select|7` и `shop|edit|7|2`. имена вариантов по умолчанию
имеют snake_case, `rename` задаёт имя в протоколе явно.

поля упаковываются через `Display` и разбираются через `FromStr`. separator по
умолчанию `:`, может быть любой непустой строкой. совпадение разделителя с полем
или его наложение на границе — ошибка; экранирование не добавляется. `pack()`
проверяет лимит 64 байта UTF-8 и возвращает `CallbackDataError`, сохраняя строку
целиком при успехе. неверное число полей, ошибки `Display`/`FromStr` и слишком
длинные входящие данные своего prefix также возвращают типизированную ошибку.
исходная ошибка поля доступна через `source()`.

`Router::callback_query(callback::<Buy>().when(|data| data.quantity > 1), handler)`
передаёт готовый `Buy` аргументом хендлера. несколько `when` объединяются через AND.
разбор выполняется один раз до предикатов, экстрактор клонирует значение из
контекста; callback без data отклоняется. ошибка разбора своего prefix передаётся
в обычный error pipeline диспетчера. трейт и Reader/Writer доступны в
`paperplane-types` для ручной реализации, фильтр — в dispatch. crate path меняется
тем же `#[paperplane(crate = "...")]`, что и у `BotCommands`.

## хранилище FSM

в рабочем `paperplane-fsm` доступны `Storage`, `MemoryStorage`, `StorageKey` и
`Strategy`. ключ включает bot/chat/user, `message_thread_id`, business connection
и `destiny` (`default` по умолчанию). `Strategy::apply(key)` выбирает измерения:
`UserInChat` по умолчанию, `Chat`, `GlobalUser`, `UserInTopic`, `ChatTopic`.
нужные для стратегии chat/user обязательны; отсутствующий topic остаётся `None`.
business connection и destiny сохраняются у всех стратегий.

`get_state`/`set_state` и `get_data`/`set_data` независимы. данные — `Option<Value>`,
`None` удаляет соответствующую часть записи. `update_data` принимает `FnOnce`,
возвращает новые данные и в `MemoryStorage` выполняется атомарно под асинхронным
Mutex. ошибка callback сохраняет прежние данные и исходный `source`.
`clear` удаляет обе части, пустые записи освобождаются. клоны `MemoryStorage`
разделяют данные, новые экземпляры изолированы. `close` освобождает память и
закрывает все клоны; последующие операции возвращают `StorageError::Closed`.

`Fsm<S, D = ()>` — экстрактор с `state()`, `set(state)`, `data()`,
`update(|data| ...)`, `clear()` и `key()`. подключите
`Dispatcher::new(router).extension(FsmExtension::default())` для памяти или
`FsmExtension::new(storage).strategy(...).destiny(...)` для своего backend-а.
`Arc<S>` также реализует `Storage`, поэтому один backend можно разделить между
диспетчерами. его владелец вызывает `close()` после завершения работы;
Extension сохраняет общий storage при остановке отдельного Dispatcher.

`S: States` задаёт группу и преобразование строк `Тип:Вариант`. данные сериализуются в JSON;
`data()` использует `D::default()` только для отсутствующих данных. неверный JSON
и чужое состояние возвращают `FsmError`, исходные ошибки сохраняются. `update`
принимает `FnOnce(&mut D)`, позволяет перемещать `String` в профиль, возвращает
`Result<(), FsmError>` и не требует `Clone` у D. ошибка преобразования ничего не
записывает. незавершённая операция отменяется вместе с её backend future и callback.

с feature `fsm` prelude включает `Serialize`/`Deserialize`; приложению с профилями
нужна зависимость `serde` с feature `derive`. topic и business ID берутся из
исходного сообщения, у callback используется его отправитель. для inline-событий
без чата выбирайте `GlobalUser`, для событий без пользователя — `Chat`/`ChatTopic`.
для `GlobalUser` задайте `Concurrency::keyed(1000, |ctx| ctx.sender().map(|user| user.id.0))`,
чтобы апдейты одного пользователя из разных чатов обрабатывались последовательно.
неподключённая Extension или недостающая для стратегии идентичность дают `None`
у `Option<Fsm<...>>`; ошибки доступного хранилища сохраняются как ошибки.

группа состояний задаётся конкретным enum без полей:

```rust
use paperplane::prelude::*;

#[derive(States, Clone, Copy, PartialEq, Eq)]
enum Signup {
    Name,
    Age,
}
```

`state(Signup::Name)`, `state_in::<Signup>()` и `no_state()` — асинхронные фильтры,
которые читают тот же storage/key, что и `Fsm<Signup, Profile>`. их можно сочетать
с `text()`, командами, другими фильтрами и использовать в любом Router observer.
`state_in` принимает известные варианты выбранной группы; `no_state` соответствует
только отсутствующей строке состояния. чужая, неизвестная или пустая строка
сохраняется и не считается отсутствием. без нужной для стратегии идентичности
фильтр отклоняет событие; отсутствие Extension и ошибки backend-а идут в error pipeline.
сам enum описывает состояние, извлекается `Fsm<Signup, Profile>`. `Copy`/`Clone`
для `state(variant)` необязательны: фильтр владеет переданным вариантом.
derive доступен с features `macros` и `fsm`; crate path меняется обычным `paperplane` атрибутом.

с feature `redis` доступен `RedisStorage::connect(url, RedisStorageConfig::default())`.
конфигурация задаёт `prefix`, `pool_size` (1–1024, по умолчанию 4), `state_ttl`,
`data_ttl` и `timeout` соединения/ответа (по умолчанию 5 секунд). без TTL записи
сохраняются до удаления; положительные TTL округляются вверх до миллисекунд.
состояние и данные имеют отдельные ключи и сроки, запись обновляет только свой срок.
все измерения `StorageKey` входят в ключ. `close()` закрывает пул для всех клонов,
ожидает занятые соединения и освобождает их; владелец вызывает его после хендлеров.

пул использует отдельное соединение на операцию и на всю транзакцию `WATCH`/`EXEC`.
ошибка или отмена исключает соединение из повторного использования. следующий вызов
восстанавливает его; текущий сбой возвращается вызывающему коду. клоны одного
хранилища сериализуют обновления по ключу. конкурирующая запись из другого пула или
процесса возвращает `StorageError` с источником `RedisStorageError::Conflict`,
не повторяя `FnOnce`. при отмене уже отправленного `EXEC` результат записи может
остаться неизвестным. полной последовательностью шагов хендлера управляет Dispatcher.

Redis-тесты используют testcontainers и Docker CLI. они включают общий контракт
Storage и Dispatcher для 1000 апдейтов в 100 чатах, TTL, конфликты, повреждённый
JSON, переподключение, закрытие и отмену арендованного соединения:

```sh
cargo test -p paperplane-fsm --features redis --lib --test redis -- --include-ignored
```

без Docker эти тесты остаются `ignored` с причиной `requires docker`; отдельный
job `redis` в CI запускает их на Ubuntu.

feature `postgres` добавляет `PostgresStorage::connect(url)`. SQLx управляет пулом,
а встроенная миграция создаёт `paperplane_fsm.records` и историю миграций в этой
же схеме. роли нужны права создавать схему; таблица `_sqlx_migrations` приложения
в `public` сохраняется. повторное открытие проверяет checksum миграции и читает
сохранённые данные. `close()` освобождает общий для клонов пул, записи остаются.
мутации одного ключа сериализуются транзакционной advisory-блокировкой PostgreSQL,
включая разные пулы и процессы; `FnOnce` не повторяется. ошибка или отмена
откатывает транзакцию. отдельный job `postgres` выполняет Docker-проверки:

```sh
cargo test -p paperplane-fsm --features postgres --test postgres -- --include-ignored
```

feature `sqlite` добавляет `SqliteStorage::connect(path).await` на rusqlite 0.42.
файл создаётся при подключении, встроенная миграция готовит таблицы FSM.
`SqliteStorage::connect(":memory:").await` создаёт отдельную базу в памяти.
SQL выполняется через `spawn_blocking`, мутации сериализуются транзакциями,
`update_data` вызывает `FnOnce` ровно один раз. клоны разделяют соединение.
`close().await` закрывает его для всех клонов и сохраняет данные файловой базы.

## rich-сообщения

`RichMessage` собирает блоки rich-сообщения, не заставляя писать
`InputRichBlock*` вручную:

```rust
use paperplane::prelude::*;

async fn report(msg: Ctx<Message>) -> HandlerResult {
    let report = RichMessage::new()
        .heading("Заказ №42")
        .paragraph(text!["Статус: ", bold("оплачен")])
        .table(["Товар", "Цена"], [["Кофе", "200 ₽"], ["Чай", "150 ₽"]])
        .checklist([(true, "собран"), (false, "доставлен")])
        .quote_by("Спасибо за заказ!", italic("команда"))
        .formula("200 + 150 = 350")
        .buttons([rich::callback_button("Повторить", "repeat")]);
    msg.answer_rich_message(report).await?;
    Ok(())
}
```

- текст блоков — тот же `text![...]` и хелперы `bold`, `italic`, `link`, `code`,
  `spoiler`, `custom_emoji`, что и в обычных сообщениях: разметка превращается во
  вложенный `RichText`.
- блоки: `paragraph`, `heading` / `subheading` / `heading_sized`, `list`,
  `numbered_list`, `checklist`, `table` (заголовок можно оставить пустым), `quote` /
  `quote_by`, `formula`, `code` / `code_in`, `buttons`, `document`, `photo`,
  `details` (вложенный `RichMessage`), `divider`, `footer`.
- любой сгенерированный блок добавляется через `block(...)`, а `RichMessage`
  принимается везде, где нужен `InputRichMessage`: `send_rich_message`,
  `answer_rich_message`, `send_rich_message_draft`.

## стриминг ответов

```rust
use paperplane::prelude::*;

async fn ask(msg: Ctx<Message>, Text(question): Text, llm: Data<Llm>) -> HandlerResult {
    msg.answer_streaming(llm.stream(question)).can_stop(true).await?;
    Ok(())
}

fn router() -> Router {
    Router::new()
        .message(text(), ask)
        .stopped_message_generation(any(), |_stopped: Ctx<MessageGenerationStopped>| async {
            Ok(()) as HandlerResult
        })
}
```

`answer_streaming` принимает любой `Stream<Item = String>`:

- сразу показывает заглушку «Thinking…», затем обновляет черновик через
  `sendMessageDraft` не чаще раза в 500 мс (`interval`), а в конце отправляет
  итоговое сообщение обычным `sendMessage`;
- текст длиннее 4096 символов UTF-16 продолжается новым сообщением и новым
  черновиком;
- с `can_stop(true)` у пользователя есть кнопка остановки: поток отменяется, как
  только диспетчер получил апдейт `stopped_message_generation` (маршрут для него
  нужен, чтобы Telegram его присылал). с `keep_on_stop(true)` накопленный текст
  отправляется сообщением, без него черновик исчезает;
- текст считается обычным, даже если у бота задан `parse_mode` по умолчанию:
  незакрытая разметка посреди потока невалидна. `parse_mode(...)` включает разметку
  явно; `rich_markdown()` и `rich_html()` стримят rich-сообщение через
  `sendRichMessageDraft` и завершают `sendRichMessage` — так удобно показывать
  Markdown нейросети;
- результат — `StreamedAnswer` с полным текстом, отправленными сообщениями и
  признаком остановки.

## сцены

сцена — набор хендлеров, который действует, пока пользователь в ней, со своими
`on_enter` и `on_exit`:

```rust
use paperplane::prelude::*;

struct Name;

impl Scene for Name {
    const NAME: &'static str = "name";

    fn handlers() -> SceneHandlers {
        SceneHandlers::new(Router::new().message(text(), save_name))
            .on_enter(|msg: Ctx<Message>| async move {
                msg.answer("Как тебя зовут?").await?;
                Ok(()) as HandlerResult
            })
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Profile {
    name: String,
}

async fn save_name(Text(name): Text, scenes: Scenes) -> HandlerResult {
    scenes.update::<Profile>(|profile| profile.name = name).await?;
    scenes.leave().await?;
    Ok(())
}

fn dispatcher() -> Dispatcher {
    Dispatcher::new(Router::new().message(command("signup"), |scenes: Scenes| async move {
        scenes.goto::<Name>().await?;
        Ok(()) as HandlerResult
    }))
    .extension(FsmExtension::new(MemoryStorage::new()))
    .extension(SceneRegistry::new().scene::<Name>())
}
```

- пока пользователь в сцене, апдейт сначала получает её роутер; то, что сцена не
  обработала, идёт в общий роутер — так `/cancel` и другие общие команды работают
  везде.
- `goto::<S>()` выполняет `on_exit` текущей сцены, запоминает её в истории и выполняет
  `on_enter` новой; `back()` возвращает в предыдущую сцену, `leave()` выходит и
  очищает историю и данные сцен.
- `data::<D>()` и `update::<D>(...)` — данные текущей сцены, `data_of::<D>("name")` —
  данные другой; они переживают переходы до `leave()`.
- сцены хранятся в хранилище `FsmExtension` по тому же ключу, но в отдельной области,
  и не мешают `Fsm<S, D>`. виды апдейтов из роутеров сцен попадают в
  `allowed_updates`.

### мастер

`Wizard` собирает сцену из шагов «вопрос → ответ»:

```rust
use paperplane::prelude::*;

struct Signup;

impl Scene for Signup {
    const NAME: &'static str = "signup";

    fn handlers() -> SceneHandlers {
        Wizard::new()
            .step(ask_name, save_name)
            .step(ask_age, save_age)
            .into_handlers()
    }
}

async fn ask_name(msg: Ctx<Message>) -> HandlerResult {
    msg.answer("Как тебя зовут?").await?;
    Ok(())
}

async fn save_name(Text(name): Text, scenes: Scenes, steps: WizardSteps) -> HandlerResult {
    scenes.update::<Profile>(|profile| profile.name = name).await?;
    steps.next().await?;
    Ok(())
}
```

вход в сцену показывает вопрос первого шага, сообщение в сцене получает обработчик
ответа текущего шага. `WizardSteps::next()` показывает следующий вопрос, а после
последнего шага выходит из сцены; `back()` возвращает к предыдущему шагу (на первом —
к предыдущей сцене), `repeat()` задаёт вопрос заново, `step()` — номер шага.
`on_exit` добавляется к результату `into_handlers()`.

## локализация

feature `i18n` подключает `paperplane-i18n` на [Fluent](https://projectfluent.org):

```ftl
greeting = Привет, { $name }!
command-start = Начать заново
```

```rust
use paperplane::prelude::*;

async fn start(msg: Ctx<Message>, user: User, i18n: I18n) -> HandlerResult {
    msg.answer(t!(i18n, "greeting", name = user.first_name)).await?;
    Ok(())
}

fn dispatcher() -> paperplane::Result<Dispatcher> {
    let i18n = I18n::from_dir("locales")?.default_locale("ru");
    Ok(Dispatcher::new(Router::new().message(any(), start))
        .publish_command_sets(i18n.command_sets::<Menu>())
        .extension(i18n))
}
```

- `I18n::from_dir` читает по папке на локаль (`locales/ru/*.ftl`) или по файлу
  (`locales/en.ftl`); `I18n::from_sources([("ru", include_str!(...))])` встраивает
  переводы в бинарник.
- экстрактор `I18n` уже выбрал локаль апдейта: сначала функция из `locale_with`, затем
  `language_code` пользователя (`en-US` подходит к `en`), иначе локаль по умолчанию.
  `i18n.with_locale("en")` — перевод для конкретной локали.
- сообщения, которого нет в выбранной локали, берётся из локали по умолчанию, а если
  нет и там — возвращается ключ, и пишется предупреждение в `tracing`.
- `t!(i18n, "ключ", имя = значение)` проверяет ключ при компиляции: сообщение должно
  быть в локали по умолчанию, а все его `$переменные` (в том числе из вариантов
  `select` и упомянутых сообщений) — переданы. имя с дефисом пишется строкой:
  `"first-name" = name`. каталог для проверки — `locales/` рядом с `Cargo.toml`;
  другой путь и локаль по умолчанию задаёт `i18n.toml`:

  ```toml
  dir = "translations"
  default_locale = "ru"
  ```

  если локаль одна, `default_locale` можно не указывать. изменение `.ftl` пересобирает
  крейт; новый файл подхватывается при следующей пересборке.
- с feature `fsm` выбор пользователя можно хранить в любом хранилище FSM:
  `I18n::from_dir("locales")?.locale_storage(storage)`, затем в хендлере
  `i18n.set_locale("en").await?`. сохранённая локаль идёт после функции
  `locale_with`, но перед `language_code`; локаль, которой больше нет в каталоге,
  пропускается.
- `command_sets::<C>()` строит наборы для `setMyCommands`: описание команды `start`
  берётся из сообщения `command-start` каждой локали, без перевода остаётся описание
  из `BotCommands`. `Dispatcher::publish_command_sets` публикует их при запуске.

## нагрузочный тест вебхука

```sh
cargo xtask load
cargo xtask load --rate 20000 --seconds 60 --connections 128
```

`cargo xtask load` собирает `paperplane-load` в release, запускает сервер вебхука
отдельным процессом на `127.0.0.1` и шлёт ему апдейты по расписанию через
keep-alive соединения: по умолчанию 10 000 апдейтов в секунду 30 секунд после
3 секунд прогрева, 64 соединения. хендлер отвечает на каждое сообщение через
`WebhookReply`, то есть проверяются разбор апдейта, секрет, маршрутизация, хендлер и
сериализация ответа. в отчёте — пропускная способность, задержка от
запланированного момента отправки (так отставание генератора не прячет задержку),
время обслуживания от фактической отправки до ответа и резидентная память сервера
до нагрузки, на пике и в конце. отчёт JSON — `target/load/webhook.json`. запуск
считается успешным без ошибок и при не меньше 95% заданной скорости.

## Пакеты

| Пакет | Назначение |
| --- | --- |
| paperplane-tg | Фасад, имя в Rust — paperplane |
| paperplane-types | Типы Bot API и ядро данных |
| paperplane-client | Методы, Bot, транспорт и ошибки |
| paperplane-dispatch | Router, Dispatcher, фильтры, middleware и long polling |
| paperplane-test | TestBot с фейковым Telegram и диалогами, сценарии ответов и типизированный журнал |
| paperplane-macros | Derive и проверка атрибутов команд |
| paperplane-fsm | Storage, ключи/стратегии, MemoryStorage, RedisStorage, PostgresStorage, SqliteStorage и типизированный Fsm |
| paperplane-utils | StyledText, `text!`, хелперы entities, HTML и MarkdownV2, `split_text`, InlineKeyboard и ReplyKeyboard, deep links, проверка WebApp и Login Widget, MediaGroupBuilder, расширения User/Chat/Message |
| xtask | Локальные проверки и генератор, не публикуется |

MSRV — Rust 1.94. features фасада: `reqwest`, `dispatch`, `macros`, `fsm` и `utils` по умолчанию,
`chrono`, `time`, `redis`, `postgres`, `sqlite`, `webhook`. контекст, события, `User`, `Chat`, `Text` и типизированное
содержимое сообщений доступны через `dispatch`; `prelude` объединяет типы,
хендлеры и фильтры. `paperplane::Result<T>` сохраняет ошибки через `?`.
без `reqwest` используется `Bot::with_transport` и собственный `Transport`.

## книга, шаблон и материалы

- [книга](book/ru/src/introduction.md) на русском и
  [английском](book/en/src/introduction.md): быстрый старт, концепции,
  [39 рецептов](book/ru/src/recipes/README.md), деплой (polling, вебхук, Docker,
  systemd), тестирование, производительность, FAQ, переход с
  [aiogram](book/ru/src/migration/aiogram.md) и
  [teloxide](book/ru/src/migration/teloxide.md). весь Rust-код в главах
  подключён из проверяемых примеров и тестов. сборка: `mdbook build docs/book/ru`.
- [шаблон проекта](../templates/bot) для `cargo generate`: polling и вебхук, Dockerfile,
  CI и тесты на `paperplane-test`.
- [Сайт проекта](../site/index.html) можно открыть локально.
- [CONTRIBUTING.md](../CONTRIBUTING.md) — как собрать проект и что проверяют ворота.

## Проверка

```sh
cargo xtask ci
cargo xtask ci --full
cargo package --workspace --locked --target-dir target/package-check
```

`ci` проверяет fmt, clippy с features и без, тесты, спецификацию, codegen,
максимальные фикстуры, документацию (`docs check`: описания сгенерированного API,
ссылки на книгу в README пакетов, версия Bot API в материалах), листинги книги
(`book check`) и зависимости. `--full` дополнительно запускает бенчмарки с baseline,
60 секунд фаззинга, упаковку, сборку книги (`mdbook`), проверку шаблона проекта и
MSRV 1.94.

живой smoke компилируется с `ignore`. владелец задаёт `PAPERPLANE_TEST_TOKEN`
и `PAPERPLANE_TEST_CHAT_ID` и запускает [ночной workflow](../.github/workflows/live.yml)
или команду из [инструкции](../.github/scripts/README.md). локальные mock-сценарии
проходят без этих секретов и без Telegram.

[CHANGELOG](../CHANGELOG.md) описывает изменения в релизах.
Правила участия и проверки перед PR — в [CONTRIBUTING.md](../CONTRIBUTING.md).

## Лицензия

MIT или Apache-2.0 на выбор: [LICENSE-MIT](../LICENSE-MIT), [LICENSE-APACHE](../LICENSE-APACHE).
оба текста включены в каждый публикуемый архив.
