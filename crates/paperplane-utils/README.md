# paperplane-utils

то, что нужно почти каждому боту помимо вызовов Bot API: форматирование текста,
клавиатуры, deep links, валидация подписей Telegram.

форматирование строится на `StyledText`: `bold`, `italic`, `code`, `link`,
`blockquote` и прочие entity складываются макросом `text!` и уходят в запрос
вместе с готовыми `entities` — без `parse_mode` и без экранирования руками.
`html` и `markdown` остаются для случаев, когда разметку нужно собрать строкой;
`split_text(text, limit)` режет длинный текст по границам строк и entity под
лимиты `MESSAGE_TEXT_LIMIT` и `CAPTION_LIMIT`.

`InlineKeyboard` и `ReplyKeyboard` собирают клавиатуру из кнопок и раскладывают
её методом `adjust([..])`; `Pagination` делает листалку, `Button::callback`
принимает типизированный `CallbackData`. `MediaGroupBuilder` собирает альбом,
`RichMessage` — блочное rich-сообщение (параграфы, заголовки, код, кнопки).

`deep_link::start`, `startgroup` и `startapp` строят ссылки `t.me` с полезной
нагрузкой (`encode_payload`/`decode_payload` переносят произвольные байты).
`web_app::validate` проверяет `initData` Mini App, `login_widget::validate` —
данные Telegram Login; обе сверяют HMAC-SHA256 без раннего выхода по первому
различию и умеют отличить просроченные данные (`is_expired`). расширения `UserExt`, `ChatExt`,
`MessageLinkExt` и `MessageTextExt` добавляют `full_name`, `mention`, ссылку на
сообщение и текст с entity.

## книга

- [Бот и запросы](../../docs/book/ru/src/concepts/bot-and-requests.md)
- [Быстрый старт](../../docs/book/ru/src/quick-start.md)
