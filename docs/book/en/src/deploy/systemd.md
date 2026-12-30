# systemd

The bot is a single binary that reads its token from the environment and stops on
`SIGTERM`. That is enough to hand it to systemd: restarts, logs, limits and
sandboxing already exist in the system, and no custom supervisor is needed.

## Unit

`/etc/systemd/system/mybot.service`:

```ini
[Unit]
Description=Telegram bot on paperplane
Documentation=https://core.telegram.org/bots/api
Wants=network-online.target
After=network-online.target
StartLimitIntervalSec=60
StartLimitBurst=5

[Service]
Type=exec
ExecStart=/usr/local/bin/mybot
EnvironmentFile=/etc/mybot/bot.env
WorkingDirectory=/var/lib/mybot
SyslogIdentifier=mybot

Restart=on-failure
RestartSec=5s
KillSignal=SIGTERM
TimeoutStopSec=45s

DynamicUser=yes
StateDirectory=mybot
NoNewPrivileges=yes
CapabilityBoundingSet=
ProtectSystem=strict
ProtectHome=yes
PrivateTmp=yes
PrivateDevices=yes
ProtectProc=invisible
ProtectClock=yes
ProtectHostname=yes
ProtectKernelTunables=yes
ProtectKernelModules=yes
ProtectKernelLogs=yes
ProtectControlGroups=yes
RestrictAddressFamilies=AF_INET AF_INET6
RestrictNamespaces=yes
RestrictRealtime=yes
RestrictSUIDSGID=yes
LockPersonality=yes
MemoryDenyWriteExecute=yes
SystemCallArchitectures=native
SystemCallFilter=@system-service

[Install]
WantedBy=multi-user.target
```

Notes on the less obvious lines:

- `Type=exec` — the service counts as started once the process has been executed
  successfully. `Type=notify` does not fit: paperplane does not call `sd_notify`,
  so do not use `WatchdogSec` either.
- `DynamicUser=yes` — systemd creates a user and a group for the lifetime of the
  service. Nothing has to be created by hand, and the process has no home
  directory and no access to other people's files. `StateDirectory=mybot` gives it
  the one writable directory it has — `/var/lib/mybot` (physically
  `/var/lib/private/mybot`), which survives restarts.
- `CapabilityBoundingSet=` (an empty value) drops all capabilities. If the bot has
  to listen on 443 itself, without a reverse proxy, add
  `AmbientCapabilities=CAP_NET_BIND_SERVICE` and the same value in
  `CapabilityBoundingSet`.
- `ProtectSystem=strict` makes the whole file system read-only except
  `StateDirectory`. When the bot needs another directory — an archive of
  downloaded files, for instance — list it in `ReadWritePaths=`.
- `RestrictAddressFamilies=AF_INET AF_INET6` leaves network sockets only. Add
  `AF_UNIX` for PostgreSQL or Redis over a unix socket.
- `StartLimitIntervalSec`/`StartLimitBurst` guard against a restart loop: after
  five failed attempts in a minute systemd gives up until
  `systemctl reset-failed`.

The sandbox can be reviewed with the standard tool:

```sh
systemd-analyze security mybot.service
```

## The token in EnvironmentFile

`/etc/mybot/bot.env`:

```sh
BOT_TOKEN=123456:your-token
RUST_LOG=info
WEBHOOK_SECRET=s3cret
```

```sh
sudo install -D -o root -g root -m 0600 bot.env /etc/mybot/bot.env
```

systemd reads the file as root before the service drops privileges, so `0600` and
root ownership are exactly right: the bot process cannot read that file itself,
yet it receives the variables.

The lines are plain `KEY=value` pairs, without `export` and without shell
substitution. That is exactly why the token belongs in a file rather than in an
`Environment=` directive: values from the unit are visible to any user through
`systemctl show`, while a unit with `EnvironmentFile=` only stores the path.

paperplane does not leak the token either: it is absent from `Debug`, `Display`,
logs, spans and error texts, and request URLs are stripped from HTTP client
errors.

## Logs

Standard output and standard error go to journald:

```sh
journalctl -u mybot -f
journalctl -u mybot --since "1 hour ago" -p warning
journalctl -u mybot -o json-pretty
```

- The level is set by `RUST_LOG` in the `EnvironmentFile`; the format is decided
  by the `tracing` subscriber in `main` (see
  [Long polling](polling.md#logs-and-tracing)).
- `SyslogIdentifier=mybot` keeps the records recognizable when the host runs
  several services.
- Rotation and retention are journald's job (`SystemMaxUse`, `MaxRetentionSec` in
  `journald.conf`); the application knows nothing about them.

## Graceful stop

`systemctl stop mybot` sends `SIGTERM` to the main process. From there the usual
dispatcher shutdown happens: it stops reading updates, waits for running handlers
within `shutdown_timeout`, confirms the offset and runs shutdown handlers, after
which the process exits with code 0.

`TimeoutStopSec` has to be larger than the dispatcher's `shutdown_timeout` (30
seconds by default), otherwise systemd sends `SIGKILL` before the handlers
finish — and Telegram delivers the unacknowledged updates again on the next start.

`Restart=on-failure` restarts the service only on a non-zero exit code. A stop by
signal exits with 0 and triggers no restart, while an unhandled handler error or a
polling failure is returned from `run_polling`, `main` ends with an error, and
systemd brings the bot back. When a restart is wanted in any case, use
`Restart=always`.

## Updating the binary

A running binary cannot be overwritten in place, but it can be replaced:

```sh
install -m 0755 target/release/mybot /usr/local/bin/mybot.new
mv /usr/local/bin/mybot.new /usr/local/bin/mybot
sudo systemctl restart mybot
```

Within one file system `mv` only changes the directory entry, so the running
process keeps executing its previous file until the restart. The restart is the
shutdown described above plus a new process: under a webhook the address does not
change and the repeated `setWebhook` on start-up breaks nothing, under polling the
new process continues from the confirmed offset.

A rollback is the same `mv` with the previous version, so it is worth keeping it
around:

```sh
cp /usr/local/bin/mybot /usr/local/bin/mybot.previous
```

## Several bots on one host

For several bots a template unit `/etc/systemd/system/mybot@.service` is
convenient: it uses `EnvironmentFile=/etc/mybot/%i.env` and is otherwise identical
to the one above. Every bot then gets its own token file and its own state
directory:

```ini
EnvironmentFile=/etc/mybot/%i.env
StateDirectory=mybot/%i
```

```sh
sudo systemctl enable --now mybot@shop mybot@support
```

When one process serves all of them — a single paperplane dispatcher works with
any number of bots, see [Long polling](polling.md#several-bots) — there is one
unit, and the tokens are listed in one `EnvironmentFile`.
