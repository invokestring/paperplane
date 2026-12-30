# paperplane-dispatch

контекст, экстракторы, хендлеры, фильтры, роутеры, middleware и исполнение paperplane.
поддерживаются ручная подача апдейтов и long polling; вебхуки относятся к M7.

`Context::new(bot, update)` владеет ботом и апдейтом. `bot()` и `update()` дают
ссылки; клоны контекста разделяют апдейт через Arc. `extensions_mut().insert(value)`
регистрирует значение по его конкретному типу. type map клонирует только Arc
значений: замена или удаление записи в одном контексте не меняет другие клоны.
значения должны быть Send + Sync + 'static, но не обязаны реализовывать Clone.
Debug type map показывает количество записей, без содержимого значений.

`FromContext::from_context(&context)` возвращает Send future, которая может
заимствовать контекст. собственные экстракторы реализуют этот же трейт.
базовые экстракторы: Bot, Update, Context, Data<T>, Ctx<E>, Option<T> и
Result<T, Rejection>. из спецификации генерируются экстракторы всех видов событий,
отправителя User, чата Chat, Text и типизированного содержимого сообщений.
изменение Update в IR обновляет эти реализации вместе с типами.

хендлер — async-функция или замыкание с результатом `HandlerResult` и до 16
аргументов `FromContext`. собственную зависимость оборачивают в `Data<T>` и
регистрируют через `Dispatcher::data`; обычный `T` без `FromContext` не извлекается.
ошибка компиляции указывает на переданный хендлер и напоминает эти исправления.
compile-fail тесты сохраняют диагностику неверного аргумента, синхронной функции
и неверного результата; исправленные варианты проверяются на компиляцию.

`Data<T>` содержит Arc<T>, разделяет зарегистрированное состояние и переживает
контекст. `Data::new(value)` создаёт такой дескриптор отдельно. `Ctx<E>` извлекает
E, добавляет бота через `bot()` и разыменовывается в E. его клоны разделяют
событие через Arc; Clone для E не требуется.

`Ctx<Message>` поддерживает `answer`, `reply`, `answer_invoice`,
`answer_media_group`, `edit_text`, `delete`, `pin`, `unpin`, `forward`, `copy_to`
и `react`. исходящий запрос автоматически получает доступные для метода топик,
business_connection_id и direct_messages_topic_id. `reply` также задаёт
reply_parameters.message_id. `forward(chat)` и `copy_to(chat)` принимают чат
назначения, настройки его топика передаются явно сеттерами запроса.

`Ctx<CallbackQuery>` предоставляет `answer()` и `edit_text(text)`; при наличии
inline_message_id редактируется inline-сообщение, иначе используются чат и ID
доступного либо недоступного сообщения. business_connection_id сохраняется у
доступного сообщения. неизвестный вид сообщения не создаёт выдуманный адрес:
его можно передать сеттерами запроса, иначе ошибку вернёт Telegram.

`Ctx<InlineQuery>::answer(results)`, `Ctx<ChatJoinRequest>::approve()/decline()`,
`Ctx<PreCheckoutQuery>::approve()/reject(error_message)` и
`Ctx<ShippingQuery>::answer(ok)` подставляют идентификаторы события. детали
доставки задаются через shipping_options/error_message. все шорткаты возвращают
обычный ленивый Request<M>: сеттеры клиента работают и заменяют подставленные
значения, сетевой запрос выполняется только при await.

`Ctx<Message>` также предоставляет `answer_checklist`, `reply_checklist`,
`edit_checklist` и `answer_guest`. `Ctx<CallbackQuery>` поддерживает
`edit_checklist`. эти специальные шорткаты возвращают `Result<Request<M>, Rejection>`:
`message.answer_checklist(checklist)?.await?`. отсутствие обязательного
business_connection_id или guest_query_id даёт MissingField с путём поля,
до отправки запроса. checklist не переносит топики, которых нет в его API.

оба контекста предоставляют `answer_ephemeral` и варианты для всех send-методов,
поддерживающих ephemeral_message_parameters: photo, live_photo, audio, document,
video, animation, voice, video_note, location, venue, contact, sticker и rich_message.
они возвращают `Result<Request<M>, Rejection>` и подставляют получателя:
отправителя Message либо автора CallbackQuery. callback также задаёт callback_query_id.
автоматическая замена исходного сообщения не включается. параметры можно заменить
сеттером ephemeral_message_parameters. топики и business connection сохраняются
там, где их принимает API.

`edit_ephemeral_text`, `edit_ephemeral_rich_message`, `edit_ephemeral_caption`,
`edit_ephemeral_media`, `edit_ephemeral_reply_markup` и `delete_ephemeral` используют
ephemeral_message_id. у `Ctx<Message>` первый аргумент — receiver_user_id:
`message.delete_ephemeral(receiver)?.await?`; событие Message не хранит получателя
исходящего ephemeral-сообщения. у callback получателем служит автор нажатия:
`callback.delete_ephemeral()?.await?`. отсутствующий ephemeral ID даёт MissingField,
обычный message_id его не заменяет. для inline callback, отсутствующего или
неизвестного message специальные операции возвращают MissingField; отправка
ephemeral-ответа доступна и из inaccessible message с известным чатом, а его
редактирование требует доступного ephemeral ID. все успешные результаты содержат
обычный Request с рабочими сеттерами и multipart-загрузкой файлов.

`Option<T>` превращает только отсутствие события, поля или зависимости в None.
ошибки Invalid сохраняются вместе с source. `Result<T, Rejection>` передаёт
любой результат извлечения самому хендлеру, включая отсутствие зависимости.
для обязательного `Data<T>` ошибка сообщает тип и подсказывает `Dispatcher::data`.

события извлекаются из соответствующего UpdateKind; Message доступен для обычных,
изменённых, канальных, бизнес- и гостевых сообщений. Text читает только Message.text,
включая пустую строку; подпись caption остаётся отдельным полем сообщения.
Contact, Location, SuccessfulPayment и остальные именованные типы читают свои поля
независимо от другого содержимого. Poll доступен и из Update.poll, и из Message.poll.
Vec<PhotoSize> выбирает первое непустое photo/new_chat_photo, Vec<User> — новых участников.
простые поля вроде заголовка, флагов и migration ID доступны через Ctx<Message>.

User всегда означает отправителя. left_chat_member и другие целевые пользователи
не подменяют его. для callback используется callback.from; Chat берётся из доступного
или inaccessible message. callback с inline_message_id не получает выдуманный Chat.
sender_chat и voter_chat обозначают акторов, а не origin, и не подменяют Chat.
Boost использует user из source; unclaimed и неизвестный source могут не иметь User.
неизвестный Update сохраняется целиком, но не интерпретируется как известное событие.

генерируемые future хранят ссылку на Context и извлекают DTO при poll, без сохранения
большого результата внутри future и без фоновых задач. тест ограничивает размер
Message/Option/Result/Ctx future 128 байтами.

контекст и экстракторы не создают фоновых задач, таймеров или глобального состояния.

`Handler<Args>` принимает обычные async fn и повторно вызываемые замыкания Fn,
которые возвращают HandlerResult. Один macro_rules реализует все арности 0..=16.
аргументы извлекаются слева направо; первая Rejection останавливает извлечение
и не вызывает пользовательскую функцию. Option/Result позволяют обработать
отсутствие аргумента внутри самого хендлера.

`HandlerError` — Box<dyn std::error::Error + Send + Sync + 'static>:
ошибки клиента и приложения проходят через `?`, сохраняют исходный тип,
downcast и source. `Err(Skip.into())` возвращает отдельный управляющий сигнал,
который Router сможет использовать для перехода к следующему маршруту.

`handler.erase()` регистрирует функцию в Arc<dyn ErasedHandler> без Clone/Debug
для самого замыкания. Debug показывает только тип функции, без захваченных значений.
`Arc::clone(&handler).call(context)` возвращает Send + 'static boxed future;
регистрация допускает параллельные вызовы с независимыми Context. аргументы
должны быть Send + 'static, но не обязаны быть Sync. захваченное состояние
функции должно быть Send + Sync + 'static.

future владеет регистрацией и контекстом до завершения/отмены, включая хендлер
без аргументов. Drop отменяет текущий экстрактор или хендлер и освобождает
принадлежащие вызову ресурсы; отдельные фоновые задачи библиотека не создаёт.

`Filter<E>::check(&event, &context)` возвращает Send future с FilterResult:
Matched(Extensions), Rejected или исходная операционная ошибка. асинхронные
фильтры реализуют этот трейт, обычные Fn(&E) -> bool поддерживаются напрямую.
`filter_fn(closure)` или FilterExpr::new(custom_filter) добавляет операции `&`,
`|`, `!`; `any()` совпадает без дополнительных данных.

`a & b` выполняется слева направо. если a совпал, b видит его данные поверх
исходного контекста. итог содержит объединение привязок, правая запись одного
типа заменяет левую. отказ или ошибка не меняют исходную type map.
`a | b` останавливается на первом совпадении; `!a` отбрасывает данные a.
ошибка не превращается в отказ даже под `!` и не запускает следующую ветвь.

при совпадении вызывающая сторона применяет данные через
`context.extensions_mut().extend(data)` перед вызовом хендлера. откат относится
к привязкам, а не к внутренним изменениям общего Arc-состояния или внешним
действиям фильтра. context клонируется только при непустых промежуточных данных.
замыкания не обязаны быть Clone/Debug; локальное заимствование допустимо до
регистрации в Router. Debug выражения показывает типы, без captured values.

встроенные `text`, `text_eq`, `starts_with`, `contains` проверяют Message.text,
включая пустую строку, с точным регистром и без перехода к caption.
`content(ContentType::Photo)` использует Message::content_type(): owned enum
генерируется из того же списка, что и MessageContent, с тем же приоритетом полей.
`has_entity` ищет тип в entities и caption_entities, включая Unknown.

`from_users([UserId(7)])`, `in_chats([ChatId(-20)])` и `chat_type(ChatType::Group)`
используют отправителя и origin из Context для любого события. они разделяют
генерируемые selectors с экстракторами User/Chat и не клонируют DTO при проверке.
пустой набор идентификаторов и отсутствующий отправитель/чат не совпадают.

`forwarded` учитывает forward_origin и is_automatic_forward; `is_reply` проверяет
все явные поля ответа, включая внешнее сообщение, цитату, story, checklist и poll.
`successful_payment` проверяет одноимённое поле. `ephemeral` требует
ephemeral_message_id: нулевой message_id сам по себе бывает и у отложенного сообщения.
`guest` распознаёт UpdateKind::GuestMessage или непустой guest_query_id.

`callback_data_eq` сравнивает data целиком, `callback_prefix` — начало data;
оба требуют наличия data и сохраняют регистр. game-only callback не совпадает.
`chat_member_transition(JOIN | LEAVE | PROMOTED)` принимает любое из выбранных
изменений. Restricted учитывает is_member, PROMOTED означает повышение до
administrator/owner; переход administrator → owner также считается повышением.
неизвестный статус с любой стороны не интерпретируется как выход или вход.

все эти предикаты возвращают FilterExpr, поддерживают композицию и не добавляют
данных в Context.

`regex(r"order:(?P<id>\d+)")?` компилирует выражение при создании фильтра.
ошибочный синтаксис возвращается как regex::Error. поиск работает в Message.text;
флаги и якоря задаются самим выражением. отсутствие text или совпадения отклоняет
фильтр. пустое совпадение считается присутствующим, включая пустую строку.

при совпадении данные включают `Captures`, доступный как аргумент хендлера или
через Data<Captures>. `get(0)` возвращает всё совпадение, `get(1)` — первую группу,
`name("id")` — именованную. неизвестный индекс/имя и необязательная отсутствующая
группа возвращают None. len включает нулевую группу, поэтому пустая строка в
нулевой группе не делает Captures пустым.

Captures владеет одной копией исходного текста и диапазонами групп, не копирует
каждую подстроку. его клоны разделяют текст, диапазоны и таблицу имён через Arc.
результат переживает исходный Context и фильтр; параллельные проверки независимы.
без применённых данных экстрактор возвращает MissingField, Option<Captures> — None.

`command("start")` проверяет имя целиком в начале Message.text. по умолчанию
префикс `/`, регистр точный; `.prefixes(['/', '!'])` и `.ignore_case(true)`
меняют эти правила. имя содержит 1–32 ASCII-буквы, цифры или `_`. ведущие пробелы,
caption и неполные токены не совпадают. CommandMatch сохраняет prefix/name/mention
и args; разделительные пробелы после команды удаляются, остаток args сохраняется.
кавычки и разделение на типизированные аргументы обрабатывает реализация BotCommands.

`@botname` всегда сравнивается без учёта ASCII-регистра. `.bot_username("my_bot")`
задаёт имя явно, иначе используется `BotUser(user)` из Extensions; id ответа
getMe должен совпадать с Context.bot().id(). отсутствующая или чужая metadata
даёт MissingData, бот без username не совпадает. `.ignore_mention(true)` явно
отключает проверку адресата. Фильтр не обращается к сети.

`commands::<T>()` вызывает `BotCommands::parse(&CommandMatch, ignore_case)`.
Ok(None) означает неподдержанную команду, Err сохраняет исходную ошибку для
обработчика ошибок. Ok(Some(value)) переносит T и CommandMatch в Extensions.
trait также предоставляет commands() для BotCommand metadata и стандартный
`help_text()`. Трейт можно реализовать вручную или через `#[derive(BotCommands)]`.
CommandMatch извлекается готовым из данных фильтра, без повторного разбора.

`deep_link()` принимает /start с непустым payload из `[A-Za-z0-9_-]` до 64 байт.
DeepLink содержит payload и kind Start/StartGroup по private/group/supergroup chat;
каналы и неизвестные типы чатов отклоняются. ссылка с URL-параметром startgroup
присылает /start@bot, а не команду /startgroup, согласно
[Telegram Bot Features](https://core.telegram.org/bots/features#deep-linking).
Фильтр поддерживает те же настройки префикса, регистра и адресата.
Для создания ссылок и кодирования payload используйте `paperplane-utils`.

`Router::new().message(filter, handler)` регистрирует маршрут. методы всех видов
апдейтов генерируются из IR вместе с typed selectors; .message, .edited_message
и .business_message наблюдают каждый свой UpdateKind. фильтр заимствует исходное
событие, хендлер использует обычные FromContext-аргументы. регистрация не требует
Clone/Debug для фильтра или функции; клоны Router разделяют регистрации через Arc.

`router.dispatch(context).await` вручную проводит Context через зарегистрированные
маршруты и возвращает RouteOutcome::Handled/Unhandled либо исходный HandlerError.
маршруты проверяются по порядку, успешный хендлер останавливает поиск. Matched
данные применяются только к scoped Context текущего маршрута; исходный Context
не меняется. Skip продолжает поиск и не переносит привязки предыдущего маршрута.
остальные ошибки направляются error-наблюдателям или возвращаются вызывающему коду.

allowed_updates() возвращает отсортированный набор зарегистрированных имён,
без дублей. пустой Router возвращает Unhandled и пустой список. dispatch не
обращается к сети и не создаёт фоновых задач; отмена освобождает текущий Context
и future фильтра/хендлера.

`include(child)` принимает Router или Arc<Router>. сначала проверяются свои
маршруты, затем children в порядке include, с полным обходом каждой ветви до
следующего sibling. позиция include среди builder-вызовов не меняет этот порядок.
клоны Router разделяют children через Arc.

`.filter(from_users([UserId(7)]))` задаёт общий Filter<Update> для роутера и потомков.
фильтры выполняются по порядку, каждый видит данные предыдущих. отказ пропускает
subtree, сохраняя возможность следующего sibling; ошибка возвращается вызывающему
коду. parent data наследуются child, его замены и данные маршрутов остаются
внутри этой ветви. откат касается bindings, не внутреннего Arc-состояния.

allowed_updates включает все descendants без дублей. обход дерева и сбор списка
итеративные, без рекурсивных futures; проверена цепочка из 256 include. отмена
dispatch освобождает Context всех ожидающих ветвей и текущую операцию.

`.unknown(filter, handler)` принимает Filter<Update> и обрабатывает только
UpdateKind::Unknown, сохраняя весь raw payload. известный, но не обработанный
вид не направляется unknown-наблюдателю. `.error(filter, handler)` принимает
Filter<ErrorEvent>; первым проверяется роутер сбоя, затем его родители. error
наблюдатели соседних ветвей не участвуют, общие router filters повторно не запускаются.

ErrorEvent извлекается готовым из Context. `error()` даёт исходную ошибку,
`context()` — её scoped Context, `update()`/`update_id()` — исходный апдейт,
`user()`/`chat()` используют те же роли, что и экстракторы. Display показывает
текст ошибки; Clone разделяет error через Arc. данные совпавшего фильтра исходного
маршрута доступны и error-хендлеру. `api_error(ApiErrorKind::BotBlocked)` проверяет
реальный ApiError по source chain, не классифицирует произвольные строки.

успешный error-хендлер завершает обработку как Handled; Skip продолжает поиск
без переноса его привязок. ошибка error-фильтра или error-хендлера возвращается
как ErrorHandlingError с исходным event и новым source, без повторного error dispatch.
если наблюдателей ошибок в ancestry нет, возвращается прежний HandlerError.
если они проверяли ErrorEvent, но никто не обработал, возвращается сам ErrorEvent;
его source() указывает на исходную ошибку и сохраняет downcast. так сохранённые
клонами события остаются действительными после возврата dispatch.

unknown/error регистрации не добавляют служебных имён в allowed_updates.

`on_startup(handler)` и `on_shutdown(handler)` принимают async fn с экстракторами
до 16 аргументов. для ручного вызова используются run_startup/run_shutdown с
LifecycleContext::new(bot); его extensions регистрируют зависимости как у Context.
LifecycleContext содержит Bot/Extensions, апдейта у него нет. экстракторы Bot,
Data<T>, Option/Result и LifecycleContext доступны без выдуманного события.

`FromContext<Source = Context>` сохраняет прежний синтаксис обычных экстракторов;
собственный lifecycle-экстрактор реализует FromContext<LifecycleContext>.
LifecycleHandler::erase_lifecycle и ErasedLifecycleHandler::call_lifecycle
используют общий механизм регистрации и макрос арностей с обычными Handler.
Clone/Debug для функции и Sync для принадлежащих хендлеру аргументов не нужны.

startup выполняет собственные хуки по порядку, затем children в порядке include,
останавливаясь при первой ошибке. shutdown проходит узлы и регистрации в обратном
порядке и пытается выполнить каждый cleanup-хук. LifecycleError::Startup сохраняет
source; Shutdown — первый source и все последующие other_errors. event filters
и error observers в lifecycle не запускаются. отмена освобождает текущий Context
и операцию без фонового продолжения; shared dependencies изменяются через Data<T>.

`Middleware::handle(Context, Next)` возвращает Send future с HandlerResult.
`from_fn(async_fn)` принимает сигнатуру из примера 6, включая named async fn.
собственный middleware реализует тот же trait; erase() стирает его в Arc без
Clone/Debug для функции или captured state. Debug показывает только имена типов.

`Next::new(handler, middleware)` создаёт исполняемую цепочку из Arc<dyn ErasedHandler>
и Arc<[Arc<dyn ErasedMiddleware>]>. первый зарегистрированный middleware входит
снаружи, выход происходит в обратном порядке. Next::run(context).await потребляет
продолжение один раз; Next не Clone. отсутствие вызова next.run останавливает
цепочку, данные из Context доступны обычным экстракторам хендлера.

цепочки разделяют immutable регистрации, но имеют свой индекс и Context.
ошибки и Skip проходят как прежний HandlerResult, без преобразования в строки.
run ленивый: до первого poll пользовательский код не запускается. отмена
освобождает текущий Context/future, без фоновых задач. интеграция middleware
с outer/inner update/event уровнями Router поддерживает четыре точки регистрации.

`Router::layer(middleware)` оборачивает обработку update этого роутера и потомков
до общих Filter<Update>. `inner_layer` начинается после этих фильтров и окружает
маршруты и children. `event_layer` оборачивает каждую попытку маршрута перед его
фильтром, `inner_event_layer` — хендлер после совпадения. event layers родителей
наследуются детьми, parent-first; выход из всех цепочек идёт в обратном порядке.
rejected filter не запускает соответствующий inner слой.

middleware передаёт изменённый Context через next.run. bindings update слоя
наследуются его subtree, event bindings остаются в текущей попытке маршрута;
соседние ветви и исходный Context не меняются. ошибка до next.run видит последний
переданный scope, неподанные продолжению локальные изменения не коммитятся.

корневой outer update слой окружает также error observers, поэтому его финализация
видит результат reporting. непринятая ошибка не запускает тех же observers снова;
новая ошибка финализации после успешной обработки получает отдельный error dispatch.
event layers применяются и к error-маршрутам. их сбой возвращается как
ErrorHandlingError::Middleware без рекурсивного reporting.

unhandled continuation передаёт Skip, который dispatch превращает в Unhandled;
обычная ошибка фильтра со значением Skip сохраняется как operational error.
Router snapshots разделяют Arc регистраций, builders используют copy-on-write.
обход обычных узлов остаётся итеративным, даже под root middleware; проверена
глубина 256, параллельные вызовы и освобождение всех scope при отмене.

`Router::new().layer(TracingMiddleware)` добавляет INFO span `update` с полями
update_id, kind, chat_id и user_id. origin/actor извлекаются теми же borrowed
selectors, что экстракторы; отсутствующие id не подменяются нулями. неизвестный
вид получает kind="unknown". дочерние spans и события пользовательского кода
входят в этот span только при poll future, без enter guard через await.

при завершении span получает elapsed_ms и outcome: handled, skipped, error
или cancelled при отмене. Skip и исходные типизированные ошибки возвращаются
без изменений. middleware не выводит DTO, тексты сообщений, callback data,
имена пользователей, токены и содержимое ошибок даже на уровне TRACE.
подписчик tracing выбирается приложением; для вывода завершённых span можно
включить tracing_subscriber::fmt::format::FmtSpan::CLOSE.

`Router::new().layer(CallbackAnswerMiddleware)` отправляет пустой ответ на callback
после обработчика и error observers, если успешного ответа ещё не было. ручной
ответ через Bot, его клон или execute подавляет автоответ только после `Ok(true)`.
ошибка, `false`, неотправленный запрос и ответ на другой callback его не подавляют.
наблюдение действует только в течение обработки, разделяется клонами одного Bot
и удаляется при завершении или отмене; истории callback в памяти не остаётся.

успешный автоответ сохраняет исходный результат обработчика. если автоответ
не удался, CallbackAnswerError хранит ошибку клиента и, при наличии, ошибку
обработчика. непринятые и пропущенные callback тоже получают пустой ответ.
вложенные слои не дублируют успешный ответ. отмена освобождает наблюдение
и текущий запрос без запуска фоновой задачи.

`Router::new().message(any(), handler.with(ChatAction::Typing))` добавляет флаг
действия выбранному обработчику. метод with доступен через трейт Handler.
он использует существующую Middleware/Next цепочку; фильтры выполняются раньше,
а аргументы обработчика извлекаются обычным механизмом. захваченные зависимости
не обязаны реализовывать Clone или Debug. альтернативная регистрация на уровне
роутера — `inner_event_layer(ChatActionMiddleware::new(ChatAction::UploadPhoto))`.

middleware опрашивает обработчик первым. если он сразу завершился, запрос статуса
не отправляется. для таймера нужен Tokio runtime с включённым временем.
пока обработчик ожидает, sendChatAction отправляется сразу,
затем через 4,5 секунды после каждого подтверждённого ответа. успешное завершение,
ошибка, Skip и отмена прекращают таймер и текущий запрос статуса без фоновых задач.
медленный ответ sendChatAction не задерживает завершение обработчика.

чат берётся из общего generated selector. сообщения и доступные callback message
сохраняют message_thread_id/business_connection_id; stopped_message_generation
и deleted_business_messages передают свои соответствующие поля. inline callback
и другие события без чата пропускаются. каналы и личные сообщения каналам
пропускаются по ограничениям Bot API. недоступное callback message даёт только
известный чат, без выдуманного топика.

ошибка клиента или false от sendChatAction возвращается как ChatActionError
и отменяет незавершённый обработчик. source сохраняет ошибку клиента для error
observers. успешные запросы статуса сохраняют исходный результат обработчика.

`Ctx<Message>` предлагает `answer_*` и `reply_*` для фото, live photo, аудио,
документов, видео, анимаций, голосовых и video note, стикеров, платных медиа,
альбомов, геопозиции, мест, контактов, опросов, костей, игр, счетов и rich messages.
`answer`/`reply` отправляют текст. шорткаты подставляют чат и доступные
message_thread_id, business_connection_id, direct_messages_topic_id, если метод
принимает эти поля. `reply_*` также задаёт reply_parameters.message_id.
например, `msg.reply_photo(InputFile::path("photo.png")).caption("Подпись").await?`.

`Ctx<Message>` и `Ctx<CallbackQuery>` поддерживают `edit_text`, `edit_caption`,
`edit_media`, `edit_live_location`, `stop_live_location` и `edit_reply_markup`.
у callback inline_message_id имеет приоритет перед вложенным сообщением.
`edit_caption("")` очищает подпись; `edit_reply_markup()` убирает клавиатуру,
а сеттер `.reply_markup(...)` задаёт новую. возвращается обычный ленивый
`Request<M>`: его сеттеры переопределяют контекстные значения, загрузки и ошибки
обрабатывает клиент. checklist и специальные guest/ephemeral-шорткаты пока
доступны только через методы Bot.

`UpdateExecutor::new(router, Concurrency::default())?` создаёт движок исполнения.
`submit(context)` сразу ставит апдейт в очередь и возвращает `DispatchTask`:
`task.await` даёт обычный `Result<RouteOutcome, HandlerError>`. для submit нужен
Tokio runtime; конструктор можно вызвать до его запуска. порядок определяется
поступлением submit, а не порядком ожидания результатов. удаление DispatchTask
отменяет ожидающий или исполняемый апдейт; результат задачи нельзя отсоединить.
движок привязан к runtime первого submit. после остановки этого runtime новые
подачи возвращают ExecutionError::Cancelled, для другого runtime нужен новый движок.

`Concurrency::per_chat(limit)` сохраняет порядок внутри чата, а у событий без чата —
внутри пользователя. ключ дополнительно содержит ID бота; пространство ID чатов
отделено от пользователей. неизвестные события без обоих ID не блокируют друг друга.
по умолчанию limit = 256. `Unordered { limit }` ограничивает только число активных
апдейтов; `Sequential` обрабатывает все по одному. нулевой limit возвращает
InvalidConcurrency. `Concurrency::keyed(limit, fn(&Context) -> Option<i64>)` задаёт
свою группировку; None не требует последовательности, ID бота добавляется всегда.

ожидание занятого ключа не расходует активный слот. один служебный планировщик
владеет JoinSet, и каждый исполняемый апдейт получает отдельную Tokio-задачу.
ключ удаляется сразу после её завершения; истории чатов нет. счётчики active(),
pending(), active_keys() показывают последний снимок планировщика, pending не
включает ещё не принятые им команды. submit не ограничивает число ожидающих
апдейтов: источник должен ограничивать количество удерживаемых DispatchTask.
при удалении всех задач и движка планировщик закрывается; остановка runtime
освобождает ожидающие контексты и отменяет активные задачи через JoinSet.

`.handler_timeout(duration)` ограничивает извлечение аргументов и сам обработчик,
без времени ожидания очереди и без внешних middleware. по умолчанию таймаута нет.
ExecutionError::TimedOut и ExecutionError::Panicked идут через обычные error observers
с контекстом маршрута, включая данные фильтров. паники фильтров и middleware тоже
изолированы; паника при обработке ошибки возвращается как ErrorHandlingError,
повторного error-события нет. payload паники не включается в ошибки библиотеки;
стандартный panic hook Rust принадлежит приложению и остаётся действующим.

`Polling::new(bot, &router)` — источник апдейтов с `next_update().await?`.
перед первым getUpdates он один раз вызывает deleteWebhook; настройка
`.drop_pending_updates(true)` действует на этот вызов. false или ошибка
deleteWebhook останавливает чтение с PollingError. по умолчанию запрос ждёт
30 секунд и получает не более 100 апдейтов; `.timeout(15_u32)` меняет секунды.
allowed_updates берётся из роутера, включая вложенные роутеры.

offset обновляется по выданным апдейтам, оставшиеся элементы ответа хранятся
внутри Polling. пустые ответы не меняют offset. транспортные ошибки с разрешённым
повтором, таймауты и HTTP/API 5xx ждут backoff: 500 мс с удвоением до 30 секунд,
jitter от половины до полного интервала. успешный ответ сбрасывает интервал.
429 учитывает retry_after; постоянные ошибки возвращаются с исходным source.
отмена next_update немедленно удаляет его HTTP future или таймер backoff,
фоновых повторов нет.

`confirm().await?` подтверждает offset коротким getUpdates с limit=1, timeout=0;
если апдейтов ещё не выдавали, запроса нет. ответ не продвигает offset:
полученные в нём более новые апдейты остаются неподтверждёнными в Telegram.
при завершении приложения confirm нужно вызывать после ожидания обработчиков.
`polling.run(&executor).await?` читает апдейты до Ctrl+C, а на Unix также до SIGTERM.
`run_until(&executor, shutdown_future).await?` использует переданную future без
регистрации системных сигналов. `shutdown_signal()` доступна отдельно и возвращает
ошибку при невозможности регистрации; скрытой задачи для ожидания сигналов нет.

runner удерживает не больше DispatchTask, чем общий лимит движка. следующий сетевой
getUpdates выполняется после завершения предыдущей пачки, поскольку новый offset
подтверждает старые апдейты в Telegram. элементы буфера при этом подаются параллельно
в пределах лимита; PerChat и другие политики исполняет существующий UpdateExecutor.

при shutdown чтение прекращается первым. runner ждёт принятые задания до
`.shutdown_timeout(duration)` (по умолчанию 30 секунд), затем вызывает abort
оставшихся DispatchTask и дожидается фактического удаления их future. после этого
подтверждается завершённый префикс: более поздний успешный апдейт за незавершённым
не продвигает offset. необработанный буфер и отменённые задания не подтверждаются.
без завершённых апдейтов запроса подтверждения нет.

необработанная ошибка хендлера или источника останавливает чтение с тем же порядком
завершения. PollingRunError сохраняет source; при нескольких ошибках вариант Multiple
хранит первую и other_errors, включая ошибки финального подтверждения. штатная
отмена после таймаута не добавляет фиктивную ошибку хендлера. Drop future runner
отменяет его задания без подтверждения offset. DispatchTask::abort() запрашивает
отмену и сохраняет возможность дождаться её результата через await.

`Dispatcher::new(router).data(service)` регистрирует зависимость по её точному
типу; обработчик получает `Data<Service>`. Clone/Debug от Service не требуются.
повторная регистрация того же типа заменяет значение. каждый Context получает
собственную type map с общими Arc значений, поэтому изменения middleware не
переходят в следующие апдейты.

`dispatcher.feed(bot, update).await?` вручную подаёт апдейт и возвращает
RouteOutcome::Handled или Unhandled. feed не получает getMe, не вызывает startup
и shutdown hooks и не отправляет запросов от своего имени. для команд с @mention
можно явно зарегистрировать BotUser или задать bot_username в фильтре; настройка
BotUser при запуске polling устанавливается отдельно для каждого бота. конструктор и ещё не опрошенная
future feed не требуют запущенного Tokio runtime. начало обработки — первый poll.

все feed одного Dispatcher используют один UpdateExecutor. `.concurrency(policy)`
и `.handler_timeout(duration)` настраивают существующий движок; нулевой limit
возвращает DispatcherError::InvalidConcurrency. ошибки обработчиков сохраняют
source, bot_id и update_id в DispatcherError::Handler. отмена future feed отменяет
её DispatchTask. Dispatcher можно разделять через Arc; он владеет одним состоянием
исполнения и не реализует Clone.

расширение реализует `Extension::register(self, router, data) -> Router`: регистрирует
значения через data.insert, добавляет middleware и lifecycle hooks обычными методами
Router и возвращает его. `.extension(value)` применяет регистрацию немедленно,
объект расширения не хранится и не обязан быть Clone/Debug/Send/Sync. значения
зависимостей и middleware по-прежнему соблюдают обычные границы Send/Sync.
изменение Router, policy или handler timeout создаёт движок заново при следующем
использовании; настройки следует завершить до приёма апдейтов.

`dispatcher.run_polling(bot).await?` принимает одного Bot, массив или Vec<Bot>.
`run_polling_until(bots, shutdown_future)` использует заданную future завершения;
обычный run_polling ждёт Ctrl+C/SIGTERM через общий shutdown_signal. пустой набор
и повторяющиеся ID ботов отклоняются до сетевых запросов. один Dispatcher допускает
только один активный запуск; все боты и ручные feed используют общий executor.

для каждого начавшего запуск бота порядок такой: getMe и проверка id/is_bot,
необязательный setMyCommands, startup hooks, deleteWebhook и polling. результат
getMe регистрируется как BotUser в локальном контексте этого бота и передаётся
хендлерам и lifecycle hooks вместе с общими data. `.publish_commands::<Command>()`
берёт список из BotCommands::commands; false от setMyCommands считается ошибкой.
`.drop_pending_updates(true)` передаёт настройку источнику Polling.

`shutdown()` запрашивает общее завершение. `dispatcher.shutdown_signal()` даёт
независимую от заимствования Dispatcher future этого запроса; она сама не регистрирует
системные сигналы. после запроса новые feed возвращают ShuttingDown. runner сначала
останавливает и дожидается всех источников с их подтверждениями offset, затем
закрывает приём executor и ждёт также ручные feed. эти задания выполняются независимо
от того, опрашивает ли вызывающий код future результата. после timeout оставшиеся
задания отменяются, и runner дожидается реального удаления future перед shutdown hooks.
общие ресурсы не закрываются, пока другой бот ещё использует их в хендлере.

shutdown hooks вызываются после завершения работы всех ботов, по одному lifecycle
контексту на начавшего запуск бота, в обратном порядке Router. они выполняются также
при ошибке подготовки/getMe/startup. паника lifecycle-хендлера превращается в
ExecutionError::Panicked; остальные shutdown hooks продолжают выполняться.
DispatcherError сохраняет source и bot_id; Multiple хранит первую и остальные ошибки.
ошибка одного бота запрашивает завершение других источников. `.shutdown_timeout(...)`
задаёт время ожидания работы (по умолчанию 30 секунд); время самих shutdown hooks
зависит от их реализации. принудительное удаление future run_polling отменяет
источники, но не может выполнить async shutdown hooks: для graceful shutdown
нужно запросить shutdown и дождаться runner. завершённый Dispatcher не перезапускается,
для нового жизненного цикла создаётся новый экземпляр.

## книга

- [Роутер и хендлеры](../../docs/book/ru/src/concepts/router-and-handlers.md)
- [Фильтры](../../docs/book/ru/src/concepts/filters.md)
- [Экстракторы](../../docs/book/ru/src/concepts/extractors.md)
- [Middleware](../../docs/book/ru/src/concepts/middleware.md)
- [Ошибки](../../docs/book/ru/src/concepts/errors.md)
- [Деплой: long polling](../../docs/book/ru/src/deploy/polling.md)
- [Деплой: вебхук](../../docs/book/ru/src/deploy/webhook.md)
