# Webhook

With a webhook Telegram posts updates to your address itself. That means lower
latency and fewer requests, but it requires a public HTTPS address on port 443,
80, 88 or 8443 and a certificate Telegram trusts. Without an address there is
[long polling](polling.md), which is not less capable.

Receiving updates over HTTP is enabled by the `webhook` feature:

```toml
[dependencies]
paperplane-tg = { version = "1.1", features = ["webhook"] }
```

## In one line

`Webhook::new(url)` describes the registration, `Dispatcher::run_webhook(bots,
webhook)` starts the server:

- `Webhook::new("https://bot.example.com/telegram").listen("0.0.0.0:8080")` — the
  webhook address and the address the process listens on (`0.0.0.0:8443` by
  default);
- `run_webhook` does what `run_polling` does, but instead of `deleteWebhook` and
  polling it calls `setWebhook` and serves the path from the URL — `/telegram` for
  the address above;
- shutdown is the same: an OS signal or `dispatcher.shutdown()`, the server stops
  accepting requests, handlers finish within `shutdown_timeout`, then shutdown
  handlers run;
- `serve_webhook(bots, webhook, listener, shutdown)` takes a ready `TcpListener`
  and your own shutdown signal.

## Inside your own axum application

When the application has other routes — a health check, a Mini App backend,
payment provider webhooks — the Telegram webhook is nested into your
`axum::Router`:

```rust
{{#include ../../../../../examples/10_webhook.rs:1:12}}
```

```rust
{{#include ../../../../../examples/10_webhook.rs:14:28}}
```

- `dispatcher.webhook(bot, url)` returns a builder; `register()` calls
  `setWebhook` with the address, the secret, the router's `allowed_updates` and
  `drop_pending_updates`. When something else owns the registration (a deployment
  script, a self-signed certificate), use `prepare()` — it builds the handler
  without talking to Telegram.
- `into_router()` gives an `axum::Router` with a single `POST /` route, so it is
  mounted with `nest` under the path from the webhook URL.
- `/health` is an ordinary route next to it; Telegram knows nothing about it.

The entry point listens on the port and stops together with the dispatcher:

```rust
{{#include ../../../../../examples/10_webhook.rs:30:41}}
```

`dispatcher.shutdown_on_signal()` waits for an OS signal (Ctrl+C, `SIGTERM`),
calls `dispatcher.shutdown()` itself and only then resolves — `axum::serve` stops
accepting connections and the dispatcher waits for the handlers already in flight.
Next to it there is `dispatcher.shutdown_requested()`, which resolves only after
`dispatcher.shutdown()` is called from your own code and listens to no OS signal.
The `webhook(..).register()` path subscribes nobody to signals, so an axum
application of your own needs `shutdown_on_signal()`.

## Secret token

`secret_token(..)` is not optional in practice: the webhook address can leak, and
without a secret anyone can post forged updates to the bot. Telegram sends the
value in the `X-Telegram-Bot-Api-Secret-Token` header; 1 to 256 characters of
`A-Z`, `a-z`, `0-9`, `_` and `-` are allowed, otherwise
`WebhookError::InvalidSecretToken`. The comparison is constant-time and happens
before the body is read, and the secret itself never appears in `Debug`.

The handler answers:

| Status | When |
| --- | --- |
| 200 | the update was handled, matched no route, or its error was accepted by an `.error()` observer |
| 401 | the secret header is missing or does not match |
| 403 | `telegram_ips_only` is on and the request came from another address |
| 404 | the path carries an unknown bot id (checked after the secret) |
| 400 | the body is not an update |
| 413 | the body is larger than `body_limit` (1 MiB by default) |
| 500 | a handler returned an error nobody handled — Telegram will retry delivery |
| 503 | the dispatcher is shutting down |

The route can be checked without the network — the test from the example posts
straight into the `axum::Router`:

```rust
{{#include ../../../../../examples/10_webhook.rs:66:89}}
```

## Telegram addresses only

`telegram_ips_only(true)` accepts requests only from the Telegram networks
(`149.154.160.0/20` and `91.108.4.0/22`) and answers 403 to everything else.

The address is taken from the TCP connection, which means:

- in your own application you need
  `app.into_make_service_with_connect_info::<SocketAddr>()` — otherwise the
  request carries no address and the filter rejects everything;
- behind a reverse proxy the filter sees the proxy address. Filter on the proxy
  there and leave `telegram_ips_only` off in the application. paperplane does not
  trust headers such as `X-Forwarded-For`: anyone can forge them unless the proxy
  rewrites them.

## Reverse proxy and TLS

Telegram requires HTTPS, but the bot process usually listens on plain HTTP on
localhost while TLS terminates on nginx, Caddy or traefik. A minimal nginx:

```nginx
server {
    listen 443 ssl;
    server_name bot.example.com;

    ssl_certificate     /etc/letsencrypt/live/bot.example.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/bot.example.com/privkey.pem;

    location /telegram {
        allow 149.154.160.0/20;
        allow 91.108.4.0/22;
        deny all;

        client_max_body_size 1m;
        proxy_pass http://127.0.0.1:8080;
    }

    location /health {
        proxy_pass http://127.0.0.1:8080;
    }
}
```

- The network filter belongs on the proxy — it sees the real client address.
- Align `client_max_body_size` with the handler's `body_limit`: 1 MiB by default,
  and the largest update is one with a long message and its entities.
- `max_connections(..)` limits how many simultaneous connections Telegram keeps to
  your address (the `max_connections` parameter of `setWebhook`).
- Telegram accepts a self-signed certificate, but then the public key has to be
  passed to `setWebhook` in the `certificate` parameter. `Webhook` has no such
  option: build the handler with `prepare()` and call
  `bot.set_webhook(url).certificate(InputFile::path(..)).secret_token(..)`
  yourself. The same request exposes `ip_address` when the address has to be
  pinned around DNS.

## Answering with a method in the HTTP response

The first answer to an update can go straight into the HTTP response body,
without a separate request to Telegram. The `WebhookReply` extractor accepts any
request: `reply.send(msg.answer("pong")).await?`. When the update did not arrive
through a webhook, the response is already taken or the request carries files, the
same call performs an ordinary request, so one handler works under a webhook,
under polling and under `Dispatcher::feed`. Telegram returns no result in this
case, so `send` yields `()`.

## Background processing

`background(true)` answers 200 immediately and handles the update in the
background. The response latency stops depending on the handler, but handler
errors only reach the log and Telegram never retries delivery. Without the flag
the response status depends on the result of processing, and Telegram retries the
update after a 500.

## Several bots

`dispatcher.webhooks(bots, url)` and `run_webhook([first, second], webhook)` serve
several bots from one server: the bot id is appended to the path from the URL, so
the address becomes `https://bot.example.com/telegram/<id>`. The path carries the
id, not the token, so the token never reaches the proxy logs. A request with an
unknown id gets a 404 — after the secret check, so the list of bots cannot be
probed without the secret. For a single bot the same mode is enabled by
`Webhook::bot_id_in_path(true)`.

## Health check

The webhook has no built-in health endpoint: the handler only answers `POST` on
its own path. The options are:

- your own axum application with a `/health` route next to the Telegram route, as
  in the example above; the same address goes into the image `HEALTHCHECK`
  ([Docker](docker.md)) and into load balancer probes;
- `bot.get_webhook_info()` — what Telegram thinks about delivery:
  `pending_update_count`, `last_error_date` and `last_error_message`. It is handy
  from an administrative command or on a schedule: a growing
  `pending_update_count` means that updates do not arrive or are not handled fast
  enough.

## Local Bot API server

Your own `telegram-bot-api` instance removes file size limits and returns files as
paths on disk instead of download links. Before the move the bot has to leave the
cloud API:

```rust
{{#include ../../../../../examples/25_local_api.rs:27:30}}
```

```rust
{{#include ../../../../../examples/25_local_api.rs:32:49}}
```

- `logOut` is a required step: after it the cloud API hands the bot over to the
  local server. It is called once and cannot be undone until a `logOut` on the
  local server.
- `api_url(..)` sets the server address; the rest of the code does not change.
- On a local server `get_file` returns an absolute path, and `download_to_path`
  copies the file from disk without any network request. In the example the
  archived file is named after `file_unique_id`, so the name chosen by the user
  never reaches the path.
- The local server speaks HTTP and usually lives next to the bot — in another
  container of the same compose file or on the same host.

Next: [Docker](docker.md) for the image and compose, [systemd](systemd.md) for
running as a service on the host.
