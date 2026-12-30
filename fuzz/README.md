# Фаззинг

`paperplane-fuzz` — отдельный неопубликуемый workspace. Фаззингом покрыт весь
разбор внешних данных: апдейты, разметка и сущности, команды, callback data,
тело вебхука, `initData` и deep links.

```sh
rustup toolchain install nightly
rustup component add --toolchain nightly rust-src llvm-tools-preview
cargo install --locked cargo-fuzz
cargo xtask fuzz --seconds 600
```

`cargo xtask fuzz` запускает каждую цель по очереди с указанным бюджетом
(по умолчанию 60 секунд на цель, как в `cargo xtask ci --full`). Отдельную цель
удобно гонять напрямую:

```sh
cargo +nightly fuzz run parse_markup target/fuzz/corpus/parse_markup \
  --fuzz-dir fuzz --codegen-units 16 --sanitizer address --target-dir fuzz/target \
  -- -max_total_time=60 -max_len=65536 -timeout=10 -rss_limit_mb=2048
```

## Цели

| Цель | Что разбирает | Что проверяет кроме отсутствия паники |
| --- | --- | --- |
| `parse_update` | `Update` из произвольного JSON | сериализация, повторный разбор и равенство DTO |
| `parse_markup` | `html::parse`, `markdown::parse` | смещения сущностей внутри текста и по границам UTF-16, `render → parse` сохраняет текст, `parse(escape(text)) == plain(text)` |
| `render_entities` | `Message::html_text`, `Message::markdown_text`, `FormattedText::validate_entities`, `split_text` | произвольные диапазоны сущностей рисуются в разметку, которая разбирается обратно с тем же текстом; разрезание сохраняет текст целиком, каждый UTF-16 юнит и корректные смещения в каждой части |
| `parse_command` | `CommandArguments`, `BotCommands::parse` (derive) | позиции в ошибках — границы символов внутри аргументов, `rest` не оставляет хвоста, разбор детерминирован |
| `callback_data` | `CallbackDataReader`, `CallbackData` (derive) | `pack → unpack` и `unpack → pack` взаимно обратны, читатель принимает только свой префикс, лимит 64 байта одинаков для записи и чтения |
| `deep_link` | `deep_link::start/startgroup/startapp/decode_payload` | ссылка ведёт на запрошенного бота и несёт весь payload, `encode → decode` взаимно обратны, 48 байт после `encode_payload` всегда влезают в `start` |
| `init_data` | `web_app::validate`, `web_app::validate_signature`, `login_widget::validate` | корректно подписанные данные не отбраковываются как `InvalidHash`, а поля читаются ровно теми, что подписаны |
| `webhook_request` | HTTP-слой вебхука целиком: метод, путь, заголовки, тело, затем фильтры команд, deep link, regex и callback data | статус всегда из ожидаемого набора; при верном секрете и разборе тела — 200 или 500, при неразобранном теле — 400, при неверном секрете — 401 (проверка секрета раньше разбора) |

Сборка использует AddressSanitizer по умолчанию. В Windows нужны компоненты
MSVC C++ Build Tools и C++ AddressSanitizer. `xtask` находит каталог с
`clang_rt.asan_dynamic-x86_64.dll` через установленный MSVC и добавляет его
в PATH только дочернего процесса.
Установка описана в [Rust Fuzz Book](https://rust-fuzz.github.io/book/cargo-fuzz/windows/setup.html).
Глобальное окружение агент не меняет.

## Начальный корпус

Для `parse_update` используются 114 JSON только из
`fixtures/updates/generated`, включая будущие поля и виды. Данные владельца
из `recorded` не включаются. Среди начальных входов есть регрессии точного
round-trip большого f64 и цепочки вложенных `pinned_message`.

Начальные входы остальных целей лежат в `fuzz/seeds/<цель>`. Цели, которые
читают вход как текст (`parse_markup`), получают готовую разметку; остальные
читают вход через `arbitrary::Unstructured`, поэтому их seeds — короткие
байтовые заготовки с осмысленными подстроками (`cart:add:7:3`, `/mute user 5`,
`auth_date=1700000000&query_id=AAE`), от которых libFuzzer стартует мутации.
Сами значения перебираются внутри цели: генераторы в `fuzz/src/lib.rs` выбирают
виды сущностей, крайние смещения `i64`, UTF-16 суррогаты и варианты payload.

`xtask` копирует начальные входы в `target/fuzz/corpus/<цель>`, сохраняя ранее
найденные входы. Аварийные входы сохраняются в
`target/fuzz/artifacts/<цель>`. Отсутствующие инструменты и любые сбои
возвращают ненулевой код.

Лимиты libFuzzer: вход 65536 байт, один вход 10 секунд, память 2048 МиБ.
Ночной workflow запускает ту же команду на 600 секунд; корпус кешируется,
корпус, аварийные входы и лог публикуются как artifacts даже при сбое.
Явный Bash включает pipefail, поэтому `tee` не скрывает ошибку фаззинга.

Глубокие цепочки `pinned_message` и `reply_to_message`, массивы RichText,
проверки отсутствующих, повторяющихся и null-полей дополнительно покрыты
типизированными регрессионными тестами. Найденные фаззингом входы
превращаются в обычные тесты в соответствующем крейте. Отчёты и корпус
доступны в [ночных запусках](https://github.com/invokestring/paperplane/actions/workflows/fuzz.yml).
Не добавляйте в корпус персональные данные или настоящие токены.

У workspace собственный Cargo.lock и таблица workspace.dependencies. Общая
версия serde_json и все lints проверяются на совпадение с основным workspace.
Цели собираются против настоящих крейтов (`paperplane-types`,
`paperplane-utils`, `paperplane-dispatch` с фичей `webhook`,
`paperplane-client`, `paperplane-test`, derive-макросы), поэтому фаззинг
проверяет тот же код, что и бот.
`libfuzzer-sys` 0.4.13 использует (MIT OR Apache-2.0) AND NCSA; NCSA — разрешительная
лицензия LLVM libFuzzer, добавленная в deny.toml. Проверки fmt/clippy/deny и запрет
комментариев охватывают fuzz-крейт, хотя обычный workspace его не собирает.
