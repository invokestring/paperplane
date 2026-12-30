# paperplane-client

`Bot`, типизированные методы Bot API, построитель запросов и транспорт.

`Bot::from_env()` читает токен из `BOT_TOKEN`, `Bot::builder(token)` настраивает
клиента: `defaults` (общие параметры запросов), `retry` (повторы с учётом
`retry_after`), `timeout`, `api_url` локального Bot API сервера. метод возвращает
`Request<M>`, у которого есть сеттер на каждый необязательный параметр
спецификации; `await` отправляет запрос и даёт типизированный ответ.
все методы и их параметры генерируются в `src/generated` командой
`cargo xtask codegen`, поэтому покрытие совпадает со снимком спецификации.

ошибки разделены: `Error::Api` несёт код, описание, разобранный `ApiErrorKind`
и параметры ответа (`retry_after`, `migrate_to_chat_id`), `Error::Transport` —
сетевой сбой. токен не попадает в `Debug`, `Display`, логи и тексты ошибок, а URL
из ошибок транспорта вычищается.

`Transport` — точка расширения: встроенный `ReqwestTransport` включается feature
`reqwest`, тесты подставляют свой. features: `throttle` (ограничение частоты
запросов), `metrics` (счётчики запросов и ошибок).

## книга

- [Бот и запросы](../../docs/book/ru/src/concepts/bot-and-requests.md)
- [Ошибки](../../docs/book/ru/src/concepts/errors.md)
- [Деплой: long polling](../../docs/book/ru/src/deploy/polling.md)
