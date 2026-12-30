# Docker

Бот на paperplane — обычный бинарник без рантайма и без динамических плагинов,
поэтому образ собирается в две стадии: в первой компилируется релизный бинарник,
во вторую копируется только он.

## Dockerfile

```dockerfile
FROM rust:1.94-slim-bookworm AS builder

RUN apt-get update \
 && apt-get install -y --no-install-recommends build-essential cmake \
 && rm -rf /var/lib/apt/lists/*

WORKDIR /src

COPY Cargo.toml Cargo.lock ./
RUN mkdir src \
 && echo 'fn main() {}' > src/main.rs \
 && cargo build --release --locked \
 && rm -rf src

COPY src ./src
RUN cargo build --release --locked \
 && install -D -m 0755 target/release/mybot /out/mybot

FROM debian:bookworm-slim

RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --no-create-home --uid 10001 bot

COPY --from=builder /out/mybot /usr/local/bin/mybot

USER 10001:10001
ENV RUST_LOG=info
EXPOSE 8080
STOPSIGNAL SIGTERM
ENTRYPOINT ["/usr/local/bin/mybot"]
```

Что здесь важно:

- **Кэш зависимостей.** Сначала копируются только `Cargo.toml` и `Cargo.lock`, и
  сборка идёт с пустым `main`. Этот слой переиспользуется, пока манифест и
  lock-файл не изменились, поэтому правка хендлера пересобирает только ваш крейт.
  Тот же результат с меньшим количеством ручной работы даёт `cargo-chef`.
- **`--locked`.** Сборка падает, если `Cargo.lock` не соответствует манифесту, и
  никогда не обновляет версии молча. Lock-файл бинарного проекта нужно
  коммитить.
- **`build-essential cmake`.** Криптобиблиотека из зависимостей rustls собирается
  C-компилятором и cmake. Если добавятся крейты с другими нативными
  зависимостями, пакеты для них тоже ставятся в этой стадии — рантайм-образа это
  не касается.
- **`ca-certificates`.** Клиент ходит к `api.telegram.org` по HTTPS и может брать
  корневые сертификаты из системного хранилища. Без этого пакета запросы падают с
  ошибкой проверки сертификата.
- **`curl`** нужен только для `HEALTHCHECK` ниже. Боту под long polling он не
  нужен — тогда пакет можно не ставить.
- **Непривилегированный пользователь.** Боту не нужны ни root, ни запись в
  файловую систему: бинарник лежит в `/usr/local/bin`, состояние — во внешнем
  хранилище.
- **`ENTRYPOINT` в exec-форме.** Тогда бинарник становится PID 1 и сам получает
  `SIGTERM`, по которому диспетчер останавливается корректно. В shell-форме PID 1
  занял бы `/bin/sh`, и сигнал до бота не дошёл бы.

если вы подключаете paperplane по локальному пути, добавьте его каталог
в контекст сборки и скопируйте вместе с манифестом до `cargo build`.

```dockerfile
COPY crates ./crates
```

## .dockerignore

```gitignore
target
.git
.env
```

`target` — самый большой каталог в проекте, и в контексте сборки он не нужен:
кэш живёт в слоях образа. `.env` не должен попасть в образ ни при каких
обстоятельствах.

## Профиль релиза

```toml
[profile.release]
strip = true
lto = "thin"
codegen-units = 1
```

`strip` убирает отладочные символы и экономит десятки мегабайт, `lto` и
`codegen-units` дают меньший и более быстрый бинарник за время сборки.

`panic = "abort"` включать не надо: диспетчер изолирует паники хендлеров через
`catch_unwind`, и с `abort` паника в одном хендлере уронит весь процесс вместо
одного апдейта.

## Health check

Под вебхуком можно проверять живость тем же приложением, которое принимает
апдейты: в примере из главы [Вебхук](webhook.md) рядом с маршрутом Telegram
зарегистрирован `/health`.

```dockerfile
HEALTHCHECK --interval=30s --timeout=3s --start-period=10s --retries=3 \
  CMD curl -fsS http://127.0.0.1:8080/health || exit 1
```

Под long polling HTTP-сервера нет, и проверять нечего: падение процесса видит сам
Docker. Либо не задавайте `HEALTHCHECK`, либо добавьте в бота маленький
HTTP-сервер — он же пригодится для метрик.

## Токен

Токен передаётся переменной окружения `BOT_TOKEN` при запуске и никогда не
попадает в образ: ни `ENV BOT_TOKEN=...`, ни `ARG`, ни файл внутри слоя. `ARG`
виден в истории образа, а слой — всем, у кого есть образ.

```sh
docker run --rm --env BOT_TOKEN="123456:ваш-токен" mybot
```

Если токен хранится в секрете-файле (Docker или Kubernetes), прочитайте файл сами
и разберите значение: `Token` получается из строки обычным `parse()`.

## docker compose

Сборка, перезапуск, хранилище FSM и остановка в одном файле:

```yaml
services:
  bot:
    build: .
    restart: unless-stopped
    environment:
      BOT_TOKEN: ${BOT_TOKEN:?BOT_TOKEN is required}
      REDIS_URL: redis://redis:6379
      DATABASE_URL: postgres://bot:${POSTGRES_PASSWORD:?}@postgres:5432/bot
      RUST_LOG: info
    ports:
      - "127.0.0.1:8080:8080"
    stop_grace_period: 45s
    depends_on:
      redis:
        condition: service_healthy
      postgres:
        condition: service_healthy

  redis:
    image: redis:7-alpine
    command: ["redis-server", "--appendonly", "yes"]
    restart: unless-stopped
    volumes:
      - redis:/data
    healthcheck:
      test: ["CMD", "redis-cli", "ping"]
      interval: 10s
      timeout: 3s
      retries: 5

  postgres:
    image: postgres:17-alpine
    restart: unless-stopped
    environment:
      POSTGRES_USER: bot
      POSTGRES_PASSWORD: ${POSTGRES_PASSWORD:?}
      POSTGRES_DB: bot
    volumes:
      - postgres:/var/lib/postgresql/data
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U bot -d bot"]
      interval: 10s
      timeout: 3s
      retries: 5

volumes:
  redis:
  postgres:
```

- `${BOT_TOKEN:?...}` — compose подставит значение из окружения или из файла
  `.env` рядом с compose-файлом и откажется запускаться, если переменной нет.
  Файл `.env` держите с правами `600` и вне репозитория.
- `ports` с адресом `127.0.0.1` публикует порт только на localhost — наружу
  вебхук отдаёт обратный прокси. Под long polling раздел `ports` не нужен вовсе.
- `stop_grace_period` должен быть больше `shutdown_timeout` диспетчера (по
  умолчанию 30 секунд), иначе Docker пришлёт `SIGKILL` раньше, чем хендлеры
  закончат работу, и необработанные апдейты придут заново после перезапуска.
- `depends_on` с `condition: service_healthy` избавляет от падения на старте:
  подключение к хранилищу происходит до первого апдейта.
- Оба хранилища в одном файле — для примера. Оставьте то, которое используете.

## Хранилище FSM в контейнере

`MemoryStorage` живёт в процессе: после перезапуска контейнера незаконченные
анкеты и сцены пропадают. Для эксплуатации нужен постоянный бэкенд, он
включается feature фасада. Например, Redis:

```toml
[dependencies]
paperplane-tg = { version = "1.1", features = ["webhook", "redis"] }
```

- `RedisStorage::connect(&redis_url, RedisStorageConfig::default())` — состояние и
  данные отдельными ключами, настраиваемые префикс, размер пула и TTL. Включите
  в Redis сохранение на диск (`appendonly yes`), иначе перезапуск Redis очистит
  диалоги.
- `PostgresStorage::connect(&database_url)` — встроенная миграция создаёт схему
  `paperplane_fsm`, поэтому роль должна иметь право создавать схему.
- `SqliteStorage::connect("/data/fsm.sqlite").await` с feature `sqlite` хранит
  диалоги в файле. Подключите постоянный volume к `/data`, чтобы данные
  сохранялись при пересоздании контейнера.
- Адрес берётся из окружения, как и токен: в compose это `REDIS_URL` и
  `DATABASE_URL`, в Kubernetes — те же переменные из Secret.

Хранилище разделяется между клонами и между репликами бота, поэтому с внешним
бэкендом бот можно обновлять без потери диалогов. Подробности о ключах и
стратегиях — в главе [Состояния](../concepts/state.md).

## Обновление

```sh
docker compose build
docker compose up -d
```

Compose остановит старый контейнер (`SIGTERM`, затем ожидание
`stop_grace_period`) и запустит новый. Под вебхуком адрес не меняется, повторный
`setWebhook` при старте идемпотентен; под polling новый процесс продолжит с
подтверждённого offset, а апдейты, которые старый не успел обработать, Telegram
доставит заново.

Дальше: [systemd](systemd.md) — тот же бинарник без контейнера.
