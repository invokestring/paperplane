# Участие в paperplane

[Откройте issue](https://github.com/invokestring/paperplane/issues/new/choose) с описанием задачи или ошибки. Приложите версию Rust, версию крейта и минимальный пример без токена и личных данных. О проблемах безопасности сообщайте [приватно](SECURITY.md).

Для изменений сделайте форк и создайте ветку от `main`. Изменения публичного API лучше сначала обсудить в issue с примером кода, который будет писать пользователь.

## Сборка и проверка

Понадобятся стабильный Rust с `rustfmt` и `clippy`, Python 3.12 и `cargo-deny`. Минимальная версия компилятора для библиотеки — 1.94. Диагностики компилятора в тестах проверяются на текущем stable.

```sh
cargo build --workspace --all-features
cargo test -p paperplane-dispatch
cargo test -p paperplane-tg --example testing
```

Для тестов диалогов используйте [TestBot](docs/book/ru/src/testing.md). Обычные тесты не требуют подключения к Telegram. Интеграционные тесты Redis и PostgreSQL запускаются с Docker, а [живой тест](.github/scripts/README.md) — только с отдельным тестовым ботом и чатом.

Перед отправкой PR:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-targets --all-features
cargo xtask ci
```

`cargo xtask ci` объединяет проверки кода, примеров, генератора и документации. Для `cargo xtask ci --full` дополнительно нужны nightly, Rust 1.94, `llvm-tools-preview`, `cargo-fuzz`, `cargo-llvm-cov`, `cargo-hack`, `cargo-semver-checks` и `mdbook`. Подробности: [сборка](docs/guide.md#проверка), [фаззинг](fuzz/README.md), [бенчмарки](benches/README.md).

## Изменения в Bot API

[Bot API watch](.github/workflows/bot-api-watch.yml) отслеживает выпуски Telegram. Изменения в `generated/` вносите через [генератор](codegen/README.md) и `codegen/overrides.toml`. Для обновления снимка и кода:

```sh
cargo xtask spec fetch
cargo xtask spec parse
cargo xtask fixtures generate
cargo xtask codegen
cargo xtask codegen --check
cargo xtask spec coverage
```

Имена полей и методов повторяют Telegram в `snake_case`. Новые неизвестные варианты входящих данных должны сохраняться в `Unknown`. Проверяйте это на [синтетических фикстурах](fixtures/README.md). Не добавляйте записи настоящих чатов.

## Pull request

- Один PR решает одну задачу. Опишите наблюдаемое изменение и способ проверки.
- Для исправления ошибки добавьте тест, который воспроизводит её до правки.
- Добавляйте зависимости через `[workspace.dependencies]` и объясняйте выбор в PR.
- В проекте запрещён `unsafe`. Документацию к сгенерированным типам пишет генератор; объяснения к остальному коду размещайте в книге, примерах и описании PR.
- При изменении публичного поведения обновите примеры и документацию. Учитывайте [архитектуру](docs/architecture.md) и [совместимость версий](docs/versioning.md).
