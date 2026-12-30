# Docker

A paperplane bot is an ordinary binary with no runtime and no dynamic plugins, so
the image is built in two stages: the first one compiles the release binary, the
second one receives nothing but that binary.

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

What matters here:

- **Dependency cache.** Only `Cargo.toml` and `Cargo.lock` are copied first, and
  the build runs with an empty `main`. That layer is reused until the manifest or
  the lock file changes, so editing a handler rebuilds your crate only. The same
  result with less manual work comes from `cargo-chef`.
- **`--locked`.** The build fails when `Cargo.lock` does not match the manifest
  and never upgrades versions silently. The lock file of a binary project belongs
  in the repository.
- **`build-essential cmake`.** The crypto library behind rustls is built with a C
  compiler and cmake. When crates with other native dependencies appear, their
  packages go into this stage as well — the runtime image is not affected.
- **`ca-certificates`.** The client talks to `api.telegram.org` over HTTPS and may
  take root certificates from the system store. Without that package requests fail
  with a certificate verification error.
- **`curl`** is only needed for the `HEALTHCHECK` below. A bot under long polling
  does not need it, and then the package can be skipped.
- **An unprivileged user.** The bot needs neither root nor write access: the
  binary lives in `/usr/local/bin` and the state lives in external storage.
- **`ENTRYPOINT` in exec form.** Then the binary becomes PID 1 and receives
  `SIGTERM` itself, which is what the dispatcher needs for a clean shutdown. In
  shell form PID 1 would be `/bin/sh` and the signal would never reach the bot.

If you use a local path dependency, include that directory in the Docker
build context and copy it alongside the manifest before `cargo build`.

```dockerfile
COPY crates ./crates
```

## .dockerignore

```gitignore
target
.git
.env
```

`target` is the largest directory in the project and the build context does not
need it: the cache lives in image layers. `.env` must never end up in the image.

## Release profile

```toml
[profile.release]
strip = true
lto = "thin"
codegen-units = 1
```

`strip` removes debug symbols and saves tens of megabytes, while `lto` and
`codegen-units` trade build time for a smaller and faster binary.

Do not enable `panic = "abort"`: the dispatcher isolates handler panics with
`catch_unwind`, and with `abort` a panic in one handler kills the whole process
instead of a single update.

## Health check

Under a webhook the liveness probe can use the same application that receives
updates: in the example from the [Webhook](webhook.md) chapter a `/health` route
sits next to the Telegram route.

```dockerfile
HEALTHCHECK --interval=30s --timeout=3s --start-period=10s --retries=3 \
  CMD curl -fsS http://127.0.0.1:8080/health || exit 1
```

Under long polling there is no HTTP server and nothing to probe: Docker notices
the process exit on its own. Either leave `HEALTHCHECK` out or add a tiny HTTP
server to the bot — the same one will be useful for metrics.

## The token

The token is passed in the `BOT_TOKEN` environment variable at run time and never
goes into the image: no `ENV BOT_TOKEN=...`, no `ARG`, no file inside a layer.
`ARG` is visible in the image history, and a layer is visible to everyone who has
the image.

```sh
docker run --rm --env BOT_TOKEN="123456:your-token" mybot
```

When the token is stored in a secret file (Docker or Kubernetes), read the file
yourself and parse the value: `Token` comes from a string with an ordinary
`parse()`.

## docker compose

Build, restart policy, FSM storage and shutdown in one file:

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

- `${BOT_TOKEN:?...}` — compose substitutes the value from the environment or from
  the `.env` file next to the compose file and refuses to start when the variable
  is missing. Keep `.env` with `600` permissions and outside the repository.
- `ports` bound to `127.0.0.1` publishes the port on localhost only — the webhook
  is exposed by the reverse proxy. Under long polling the `ports` section is not
  needed at all.
- `stop_grace_period` has to be larger than the dispatcher's `shutdown_timeout`
  (30 seconds by default), otherwise Docker sends `SIGKILL` before the handlers
  finish and the unacknowledged updates arrive again after the restart.
- `depends_on` with `condition: service_healthy` avoids a start-up failure: the
  storage connection happens before the first update.
- Both storages are in one file for illustration. Keep the one you use.

## FSM storage in a container

`MemoryStorage` lives in the process: after a container restart unfinished forms
and scenes are gone. Production needs a persistent backend, enabled by a facade
feature. For example, Redis:

```toml
[dependencies]
paperplane-tg = { version = "1.1", features = ["webhook", "redis"] }
```

- `RedisStorage::connect(&redis_url, RedisStorageConfig::default())` — state and
  data under separate keys, with a configurable prefix, pool size and TTL. Enable
  persistence in Redis (`appendonly yes`), otherwise a Redis restart wipes the
  conversations.
- `PostgresStorage::connect(&database_url)` — the built-in migration creates the
  `paperplane_fsm` schema, so the role needs the right to create a schema.
- `SqliteStorage::connect("/data/fsm.sqlite").await` with the `sqlite` feature
  stores conversations in a file. Mount a persistent volume at `/data` to retain
  the data when recreating the container.
- The address comes from the environment, just like the token: `REDIS_URL` and
  `DATABASE_URL` in compose, the same variables from a Secret in Kubernetes.

The storage is shared between clones and between bot replicas, so with an external
backend the bot can be updated without losing conversations. Details about keys
and strategies are in the [State](../concepts/state.md) chapter.

## Updating

```sh
docker compose build
docker compose up -d
```

Compose stops the old container (`SIGTERM`, then waiting up to
`stop_grace_period`) and starts a new one. Under a webhook the address does not
change and the repeated `setWebhook` on start-up is idempotent; under polling the
new process continues from the confirmed offset, and the updates the old one did
not finish are delivered again by Telegram.

Next: [systemd](systemd.md) — the same binary without a container.
