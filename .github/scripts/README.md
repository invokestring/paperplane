# Bot API watcher

`bot_api_watch.py` подготавливает изменения для workflow `bot-api-watch.yml`.
Запуск происходит раз в час или вручную через `workflow_dispatch`.

Последовательность: версия снимка → резервная копия IR → fetch → новая версия
→ parse → diff → CHANGELOG → fixtures generate → codegen → `cargo xtask ci`.
При неизменной версии
генерация не запускается. Ожидаемый сбой возвращает ненулевой код, сохраняя
версию, описание PR и полный лог в `target/bot-api-watch/`.

Шаг создания PR использует `always()` и признак изменения версии, поэтому
выполняется и после сбоя подготовки. В описание попадают diff, результат
проверки и ограниченный по размеру фрагмент лога. Полный лог сохраняется
артефактом. Fetch без известной новой версии завершается ошибкой без PR.

Для локальной проверки без GitHub и сетевых запросов:

```sh
python -B .github/scripts/test_bot_api_watch.py
```

Эти сценарии включены в `cargo xtask ci` через интеграционный тест `xtask`.
Они проверяют подготовку PR и настройку workflow; реальный запуск GitHub
Actions и открытие PR требуют репозитория и разрешений владельца.

По умолчанию используется `github.token`. Для создания PR владелец должен
разрешить это в **Settings → Actions → General → Workflow permissions**.
Когда GitHub запрашивает подтверждение CI на таком PR, проверьте изменения и
нажмите **Approve workflows to run**. Альтернатива — отдельный секрет
`BOT_API_WATCH_TOKEN` с правами на содержимое и PR этого репозитория.
Локальные тесты не обращаются к Telegram и не публикуют изменений.

## Живой smoke

`live_smoke_gate.py` включает шаг живого теста только при наличии обоих секретов:
`PAPERPLANE_TEST_TOKEN` и `PAPERPLANE_TEST_CHAT_ID`. значения не выводятся в логи
или step outputs. отсутствие секретов явно отмечается как skipped.

`live.yml` запускается ежедневно в 03:05 UTC или вручную. одновременные запуски
для тестового чата последовательно используют общую concurrency group.
тест вызывает getMe/sendMessage/sendPhoto/editMessageText/deleteMessage/sendMediaGroup
и очищает созданные сообщения, собирая ошибки очистки без потери исходной ошибки.
боту нужны права отправлять и удалять собственные сообщения в указанном чате.

обычный CI компилирует живой тест с `ignore`; локальная проверка сценария использует
`cargo test -p paperplane-client --test live_journey` и MockTransport.
проверка credential gate без Telegram: `python -B .github/scripts/test_live_smoke_gate.py`.
владелец настраивает секреты и выполняет настоящий запуск workflow или
`cargo test -p paperplane-client --test live -- --ignored --test-threads=1`.
