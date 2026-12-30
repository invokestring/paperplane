# systemd

Бот — один бинарник, который читает токен из окружения и останавливается по
`SIGTERM`. Этого достаточно, чтобы отдать его systemd: перезапуск, логи, лимиты и
изоляция уже есть в системе, свой супервизор не нужен.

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

Пояснения к неочевидным строкам:

- `Type=exec` — сервис считается запущенным после успешного запуска процесса.
  `Type=notify` не подходит: paperplane не вызывает `sd_notify`, поэтому
  `WatchdogSec` тоже не используйте.
- `DynamicUser=yes` — systemd создаёт пользователя и группу на время работы
  сервиса. Ничего не нужно заводить вручную, а у процесса нет домашнего каталога
  и прав на чужие файлы. `StateDirectory=mybot` даёт ему единственный каталог с
  записью — `/var/lib/mybot` (физически `/var/lib/private/mybot`), который
  сохраняется между перезапусками.
- `CapabilityBoundingSet=` (пустое значение) снимает все capabilities. Если бот
  должен сам слушать 443 без обратного прокси, добавьте
  `AmbientCapabilities=CAP_NET_BIND_SERVICE` и то же значение в
  `CapabilityBoundingSet`.
- `ProtectSystem=strict` делает всю файловую систему только для чтения, кроме
  `StateDirectory`. Если боту нужен ещё один каталог — например архив
  скачанных файлов, — перечислите его в `ReadWritePaths=`.
- `RestrictAddressFamilies=AF_INET AF_INET6` оставляет только сетевые сокеты. Для
  PostgreSQL или Redis через unix-сокет добавьте `AF_UNIX`.
- `StartLimitIntervalSec`/`StartLimitBurst` защищают от цикла перезапусков: пять
  неудачных попыток за минуту, и systemd прекращает попытки до `systemctl reset-failed`.

Проверить изоляцию можно штатно:

```sh
systemd-analyze security mybot.service
```

## Токен в EnvironmentFile

`/etc/mybot/bot.env`:

```sh
BOT_TOKEN=123456:ваш-токен
RUST_LOG=info
WEBHOOK_SECRET=s3cret
```

```sh
sudo install -D -o root -g root -m 0600 bot.env /etc/mybot/bot.env
```

Файл читает systemd от имени root ещё до того, как сервис уронит привилегии,
поэтому права `0600` и владелец root — то, что нужно: процесс бота сам этот файл
прочитать не сможет, а переменные получит.

Строки — простые пары `KEY=value` без экспорта и без подстановок оболочки.
Именно поэтому токен задаётся файлом, а не директивой `Environment=` в unit-е:
значения из unit-а видны в `systemctl show` любому пользователю, а в unit-е с
`EnvironmentFile=` хранится только путь.

Сам paperplane токен не разглашает: его нет в `Debug`, `Display`, логах, span-ах
и текстах ошибок, а URL запросов в ошибках HTTP-клиента очищается.

## Логи

Стандартный вывод и поток ошибок уходят в journald:

```sh
journalctl -u mybot -f
journalctl -u mybot --since "1 hour ago" -p warning
journalctl -u mybot -o json-pretty
```

- Уровень задаётся переменной `RUST_LOG` в `EnvironmentFile`; формат — тем, как
  настроен подписчик `tracing` в `main` (см. [Long polling](polling.md#логи-и-трейсинг)).
- `SyslogIdentifier=mybot` делает записи узнаваемыми, когда на хосте несколько
  сервисов.
- Ротацию и срок хранения настраивает journald (`SystemMaxUse`,
  `MaxRetentionSec` в `journald.conf`), приложению об этом знать не нужно.

## Корректная остановка

`systemctl stop mybot` отправляет `SIGTERM` главному процессу. Дальше работает
обычная остановка диспетчера: он перестаёт читать апдейты, ждёт работающие
хендлеры в пределах `shutdown_timeout`, подтверждает offset и выполняет
shutdown-хендлеры, после чего процесс выходит с кодом 0.

`TimeoutStopSec` должен быть больше `shutdown_timeout` диспетчера (по умолчанию 30
секунд), иначе systemd пришлёт `SIGKILL` раньше, чем хендлеры закончат, —
незавершённые апдейты Telegram доставит заново после запуска.

`Restart=on-failure` перезапускает сервис только при ненулевом коде выхода.
Остановка по сигналу даёт 0 и перезапуска не вызывает, а необработанная ошибка
хендлера или ошибка опроса возвращается из `run_polling`, `main` завершается
ошибкой, и systemd поднимает бота заново. Если перезапуск нужен в любом случае,
поставьте `Restart=always`.

## Обновление бинарника

Запущенный бинарник нельзя перезаписать на месте, но можно заменить:

```sh
install -m 0755 target/release/mybot /usr/local/bin/mybot.new
mv /usr/local/bin/mybot.new /usr/local/bin/mybot
sudo systemctl restart mybot
```

`mv` в пределах одной файловой системы меняет только запись в каталоге, поэтому
работающий процесс продолжает выполнять свой прежний файл до перезапуска.
Перезапуск — это остановка со всеми шагами выше и новый процесс: под вебхуком
адрес не меняется и повторный `setWebhook` при старте ничего не ломает, под
polling новый процесс продолжает с подтверждённого offset.

Откат — тот же `mv` с сохранённой прежней версией, поэтому предыдущий бинарник
стоит оставлять рядом:

```sh
cp /usr/local/bin/mybot /usr/local/bin/mybot.previous
```

## Несколько ботов на одном хосте

Для нескольких ботов удобен шаблон `/etc/systemd/system/mybot@.service`: в нём
`EnvironmentFile=/etc/mybot/%i.env`, а остальное — как выше. Тогда каждый бот
получает свой файл с токеном и свой каталог состояния:

```ini
EnvironmentFile=/etc/mybot/%i.env
StateDirectory=mybot/%i
```

```sh
sudo systemctl enable --now mybot@shop mybot@support
```

Если ботов обслуживает один процесс — у paperplane один диспетчер работает со
сколькими угодно ботами, см. [Long polling](polling.md#несколько-ботов), — unit
остаётся один, а токены перечисляются в одном `EnvironmentFile`.
