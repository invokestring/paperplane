# paperplane-types

типы Bot API: объекты, перечисления, union-ы и виды апдейтов. ядро написано
руками (`ChatId`, `UserId`, `Recipient`, `UnixTime`, `InputFile`, `FormattedText`,
`CallbackData`, `LinkPreview`, `ResponseParameters`), остальное лежит в
`src/generated` и производится `cargo xtask codegen` из снимка спецификации.

имена полей и типов совпадают с Bot API в snake_case; единственное исключение —
поле `type`, которое называется `kind` с `#[serde(rename = "type")]`. у каждого
сгенерированного типа есть описание из спецификации и ссылка на главу
`core.telegram.org/bots/api`, поэтому docs.rs читается как сама документация
Telegram.

разбор никогда не паникует на данных Telegram: неизвестные поля игнорируются,
неизвестные варианты union-ов попадают в `Unknown`, новые виды апдейтов — в
`UpdateKind::Unknown`. `Message::content()` и `Message::content_type()` дают
содержимое сообщения одним значением вместо перебора `Option`-полей.

features: `chrono` и `time` добавляют преобразования `UnixTime` в типы этих
библиотек.

## книга

- [Введение](../../docs/book/ru/src/introduction.md)
- [Бот и запросы](../../docs/book/ru/src/concepts/bot-and-requests.md)
