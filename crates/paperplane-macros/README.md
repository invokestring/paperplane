# paperplane-macros

Макросы для [paperplane-tg](https://crates.io/crates/paperplane-tg). Фича `macros` включена по умолчанию. В приложении достаточно `use paperplane::prelude::*;`.

- `#[derive(BotCommands)]` разбирает команды и их аргументы, формирует справку и меню. [Пример команд](../../examples/02_commands.rs).
- `#[derive(CallbackData)]` упаковывает данные кнопок и восстанавливает типизированное значение в обработчике. [Пример клавиатуры](../../examples/03_keyboards.rs).
- `#[derive(States)]` задаёт состояния диалога. [Пример анкеты](../../examples/04_fsm.rs).
- `t!` проверяет ключи локализации Fluent при компиляции. [Пример локализации](../../examples/12_localization.rs).

При переименовании зависимости задайте путь к фасаду через `#[paperplane(crate = "::renamed")]`. Для прямого использования подкрейтов доступен путь `::paperplane_dispatch`.

[Фильтры](../../docs/book/ru/src/concepts/filters.md) · [Состояния](../../docs/book/ru/src/concepts/state.md)
