use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::stream::{self, Stream, StreamExt};
use paperplane_client::{
    Bot, Defaults, DeleteWebhook, GetUpdates, HttpBody, HttpRequest, HttpResponse, SendMessage,
    SendMessageDraft, SendRichMessage, SendRichMessageDraft, Transport, TransportFuture,
};
use paperplane_dispatch::filters::any;
use paperplane_dispatch::{
    Concurrency, Ctx, Dispatcher, HandlerResult, Polling, RouteOutcome, Router, StreamedAnswer,
    UpdateExecutor,
};
use paperplane_test::{Journal, MockResponse, MockTransport, RecordedRequest};
use paperplane_types::{Message, ParseMode, Update};
use serde_json::{Value, json};
use tokio::sync::Notify;
use tokio::time::Instant;

fn incoming() -> Message {
    serde_json::from_value(json!({
        "message_id": 1,
        "date": 1,
        "chat": {"id": 7, "type": "private"},
        "from": {"id": 7, "is_bot": false, "first_name": "Анна"},
        "text": "расскажи"
    }))
    .unwrap()
}

fn starting_update() -> Update {
    serde_json::from_value(json!({"update_id": 1, "message": incoming()})).unwrap()
}

fn sent() -> MockResponse {
    MockResponse::ok::<SendMessage>(&incoming()).unwrap()
}

fn drafted() -> MockResponse {
    MockResponse::ok::<SendMessageDraft>(&true).unwrap()
}

fn responses(drafts: usize, messages: usize) -> Vec<MockResponse> {
    (0..drafts)
        .map(|_| drafted())
        .chain((0..messages).map(|_| sent()))
        .collect()
}

fn bot(responses: Vec<MockResponse>) -> (Bot, Journal) {
    let transport = MockTransport::new(responses);
    let journal = transport.journal();
    let bot = Bot::with_transport("42:stream-secret".parse().unwrap(), transport).build();
    (bot, journal)
}

fn chunks(
    parts: &[&str],
    yielded: &Arc<AtomicUsize>,
) -> impl Stream<Item = String> + Send + 'static + use<> {
    let parts: Vec<String> = parts.iter().map(|part| (*part).to_owned()).collect();
    let yielded = Arc::clone(yielded);
    stream::iter(parts).then(move |part| {
        let yielded = Arc::clone(&yielded);
        async move {
            tokio::time::sleep(Duration::from_millis(200)).await;
            yielded.fetch_add(1, Ordering::SeqCst);
            part
        }
    })
}

fn requests(journal: &Journal) -> Vec<(&'static str, Value)> {
    journal
        .snapshot()
        .unwrap()
        .into_iter()
        .map(|request| match request {
            RecordedRequest::Api {
                method,
                body: HttpBody::Json(body),
            } => (method, serde_json::from_slice(&body).unwrap()),
            other => panic!("unexpected request {other:?}"),
        })
        .collect()
}

fn texts(requests: &[(&'static str, Value)], method: &str) -> Vec<String> {
    requests
        .iter()
        .filter(|(name, _)| *name == method)
        .map(|(_, body)| body["text"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test(start_paused = true)]
async fn the_draft_follows_the_stream_at_a_limited_rate_and_ends_with_a_message() {
    let (bot, journal) = bot(responses(3, 1));
    let yielded = Arc::new(AtomicUsize::new(0));
    let started = Instant::now();
    let answer = Ctx::new(bot, incoming())
        .answer_streaming(chunks(&["a", "b", "c", "d", "e", "f"], &yielded))
        .await
        .unwrap();
    assert_eq!(started.elapsed(), Duration::from_millis(1200));
    assert_eq!(answer.text, "abcdef");
    assert_eq!(answer.messages.len(), 1);
    assert!(!answer.stopped);
    let requests = requests(&journal);
    assert_eq!(texts(&requests, "sendMessageDraft"), ["", "ab", "abcde"]);
    assert_eq!(texts(&requests, "sendMessage"), ["abcdef"]);
    assert_eq!(requests.last().unwrap().0, "sendMessage");
    let draft_id = requests[0].1["draft_id"].as_i64().unwrap();
    assert_ne!(draft_id, 0);
    for (_, body) in &requests[..3] {
        assert_eq!(body["draft_id"], draft_id);
        assert_eq!(body["chat_id"], 7);
        assert_eq!(body.get("can_stop"), None);
        assert_eq!(body.get("keep_on_stop"), None);
    }
}

#[tokio::test(start_paused = true)]
async fn a_quiet_stream_still_shows_its_latest_text_after_the_interval() {
    let (bot, journal) = bot(responses(2, 1));
    let slow = stream::iter(["начало".to_owned(), " конец".to_owned()])
        .enumerate()
        .then(|(index, part)| async move {
            let pause = if index == 0 { 100 } else { 5_000 };
            tokio::time::sleep(Duration::from_millis(pause)).await;
            part
        });
    let answer = Ctx::new(bot, incoming())
        .answer_streaming(slow)
        .interval(Duration::from_secs(1))
        .await
        .unwrap();
    assert_eq!(answer.text, "начало конец");
    let requests = requests(&journal);
    assert_eq!(texts(&requests, "sendMessageDraft"), ["", "начало"]);
    assert_eq!(texts(&requests, "sendMessage"), ["начало конец"]);
}

#[tokio::test(start_paused = true)]
async fn stop_flags_and_the_topic_are_sent_with_every_draft() {
    let (bot, journal) = bot(responses(1, 1));
    let mut message = incoming();
    message.message_thread_id = Some(55);
    Ctx::new(bot, message)
        .answer_streaming(stream::iter(["готово".to_owned()]))
        .can_stop(true)
        .keep_on_stop(true)
        .await
        .unwrap();
    let requests = requests(&journal);
    assert_eq!(requests[0].1["can_stop"], true);
    assert_eq!(requests[0].1["keep_on_stop"], true);
    assert_eq!(requests[0].1["message_thread_id"], 55);
    assert_eq!(requests[1].1["message_thread_id"], 55);
}

fn stopped_update(draft_id: i64, chat_id: i64) -> Update {
    serde_json::from_value(json!({
        "update_id": 9,
        "stopped_message_generation": {
            "chat": {"id": chat_id, "type": "private"},
            "draft_id": draft_id
        }
    }))
    .unwrap()
}

struct Stopped {
    answer: StreamedAnswer,
    requests: Vec<(&'static str, Value)>,
    yielded: usize,
    handled: usize,
}

async fn streamed_until_stop(
    keep_on_stop: bool,
    stopped_chat: i64,
    draft_offset: i64,
    drafts: usize,
) -> Stopped {
    let (bot, journal) = bot(responses(drafts, 1));
    let yielded = Arc::new(AtomicUsize::new(0));
    let answer = Arc::new(Mutex::new(None));
    let streamed = Arc::clone(&answer);
    let track = Arc::clone(&yielded);
    let handled = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&handled);
    let router = Router::new()
        .message(any(), move |message: Ctx<Message>| {
            let streamed = Arc::clone(&streamed);
            let stream = chunks(&["a", "b", "c", "d", "e", "f"], &track);
            async move {
                let answer = message
                    .answer_streaming(stream)
                    .can_stop(true)
                    .keep_on_stop(keep_on_stop)
                    .await?;
                *streamed.lock().unwrap() = Some(answer);
                Ok(()) as HandlerResult
            }
        })
        .stopped_message_generation(any(), move || {
            let counter = Arc::clone(&counter);
            async move {
                counter.fetch_add(1, Ordering::SeqCst);
                Ok(()) as HandlerResult
            }
        });
    let dispatcher = Dispatcher::new(router);
    let (stream, stop) = tokio::join!(dispatcher.feed(bot.clone(), starting_update()), async {
        tokio::time::sleep(Duration::from_millis(700)).await;
        let draft_id = requests(&journal)[0].1["draft_id"].as_i64().unwrap();
        dispatcher
            .feed(bot, stopped_update(draft_id + draft_offset, stopped_chat))
            .await
    });
    assert_eq!(stream.unwrap(), RouteOutcome::Handled);
    assert_eq!(stop.unwrap(), RouteOutcome::Handled);
    Stopped {
        answer: answer.lock().unwrap().take().unwrap(),
        requests: requests(&journal),
        yielded: yielded.load(Ordering::SeqCst),
        handled: handled.load(Ordering::SeqCst),
    }
}

#[tokio::test(start_paused = true)]
async fn a_user_stop_cancels_the_stream_and_the_draft_is_left_to_disappear() {
    let stopped = streamed_until_stop(false, 7, 0, 2).await;
    assert!(stopped.answer.stopped);
    assert_eq!(stopped.answer.text, "abc");
    assert_eq!(stopped.answer.messages, []);
    assert_eq!(stopped.yielded, 3);
    assert_eq!(stopped.handled, 1);
    assert_eq!(texts(&stopped.requests, "sendMessageDraft"), ["", "ab"]);
    assert_eq!(
        texts(&stopped.requests, "sendMessage"),
        Vec::<String>::new()
    );
}

#[tokio::test(start_paused = true)]
async fn a_kept_draft_is_sent_as_a_message_when_the_user_stops() {
    let stopped = streamed_until_stop(true, 7, 0, 2).await;
    assert!(stopped.answer.stopped);
    assert_eq!(stopped.answer.messages.len(), 1);
    assert_eq!(stopped.yielded, 3);
    assert_eq!(texts(&stopped.requests, "sendMessage"), ["abc"]);
}

#[tokio::test(start_paused = true)]
async fn a_stop_for_another_draft_or_chat_does_not_cancel_the_stream() {
    for (chat, offset) in [(7, 1), (8, 0)] {
        let stopped = streamed_until_stop(false, chat, offset, 3).await;
        assert!(!stopped.answer.stopped);
        assert_eq!(stopped.answer.text, "abcdef");
        assert_eq!(stopped.yielded, 6);
        assert_eq!(stopped.handled, 1);
        assert_eq!(texts(&stopped.requests, "sendMessage"), ["abcdef"]);
    }
}

#[derive(Debug)]
struct PollingStop {
    inner: MockTransport,
    draft_ready: Notify,
}

impl Transport for PollingStop {
    fn send(&self, request: HttpRequest) -> TransportFuture<'_> {
        Box::pin(async move {
            if request.method == "getUpdates" {
                let HttpBody::Json(body) = &request.body else {
                    panic!("expected JSON");
                };
                let payload: GetUpdates = serde_json::from_slice(body).unwrap();
                if payload.timeout == Some(0) && payload.limit == Some(100) {
                    assert_eq!(payload.offset, None);
                    self.draft_ready.notified().await;
                    let draft = requests(&self.inner.journal())
                        .into_iter()
                        .find(|(name, _)| *name == "sendMessageDraft")
                        .unwrap()
                        .1;
                    let id = draft["draft_id"].as_i64().unwrap();
                    return Ok(HttpResponse {
                        status: 200,
                        body: serde_json::to_vec(&json!({
                            "ok": true,
                            "result": [starting_update(), stopped_update(id, 7)]
                        }))
                        .unwrap(),
                    });
                }
            }
            let draft = request.method == "sendMessageDraft";
            let result = self.inner.send(request).await;
            if draft {
                self.draft_ready.notify_one();
            }
            result
        })
    }
}

#[tokio::test(start_paused = true)]
async fn polling_reads_the_stop_event_when_the_stream_occupies_all_handler_slots() {
    let transport = MockTransport::new([
        MockResponse::ok::<DeleteWebhook>(&true).unwrap(),
        MockResponse::ok::<GetUpdates>(&vec![starting_update()]).unwrap(),
        drafted(),
        MockResponse::ok::<GetUpdates>(&Vec::new()).unwrap(),
    ]);
    let bot = Bot::with_transport(
        "42:stream-secret".parse().unwrap(),
        PollingStop {
            inner: transport.clone(),
            draft_ready: Notify::new(),
        },
    )
    .build();
    let stop = Arc::new(Notify::new());
    let done = Arc::clone(&stop);
    let router = Router::new()
        .message(any(), |message: Ctx<Message>| async move {
            let result = message
                .answer_streaming(stream::pending())
                .can_stop(true)
                .await?;
            assert!(result.stopped);
            Ok(()) as HandlerResult
        })
        .stopped_message_generation(any(), move || {
            done.notify_one();
            async { Ok(()) as HandlerResult }
        });
    let executor = UpdateExecutor::new(router.clone(), Concurrency::Sequential).unwrap();
    tokio::time::timeout(
        Duration::from_secs(3),
        Polling::new(bot, &router).run_until(&executor, stop.notified()),
    )
    .await
    .unwrap()
    .unwrap();
    let journal = transport.journal();
    journal.expect::<DeleteWebhook>();
    assert_eq!(journal.expect::<GetUpdates>().offset, None);
    journal.expect::<SendMessageDraft>();
    assert_eq!(journal.expect::<GetUpdates>().offset, Some(10));
    transport.assert_finished();
}

#[tokio::test(start_paused = true)]
async fn text_longer_than_one_message_continues_in_a_new_draft() {
    let (bot, journal) = bot(vec![drafted(), drafted(), sent(), drafted(), sent()]);
    let parts = ["x".repeat(4000), "y".repeat(200), "z".to_owned()];
    let long = stream::iter(parts).then(|part| async move {
        tokio::time::sleep(Duration::from_millis(600)).await;
        part
    });
    let answer = Ctx::new(bot, incoming())
        .answer_streaming(long)
        .await
        .unwrap();
    assert_eq!(answer.messages.len(), 2);
    assert_eq!(answer.text.len(), 4201);
    let requests = requests(&journal);
    let tail = format!("{}z", "y".repeat(104));
    assert_eq!(
        texts(&requests, "sendMessage"),
        [format!("{}{}", "x".repeat(4000), "y".repeat(96)), tail]
    );
    assert_eq!(
        texts(&requests, "sendMessageDraft"),
        [String::new(), "x".repeat(4000), "y".repeat(104)]
    );
    let ids: Vec<i64> = requests
        .iter()
        .filter(|(method, _)| *method == "sendMessageDraft")
        .map(|(_, body)| body["draft_id"].as_i64().unwrap())
        .collect();
    assert_eq!(ids[0], ids[1]);
    assert_ne!(ids[1], ids[2]);
}

#[tokio::test(start_paused = true)]
async fn streamed_text_is_plain_unless_a_parse_mode_is_chosen() {
    let transport = MockTransport::new(responses(1, 1));
    let journal = transport.journal();
    let bot = Bot::with_transport("42:stream-secret".parse().unwrap(), transport)
        .defaults(Defaults::new().parse_mode(ParseMode::Html))
        .build();
    Ctx::new(bot, incoming())
        .answer_streaming(stream::iter(["a < b".to_owned()]))
        .await
        .unwrap();
    for (_, body) in requests(&journal) {
        assert_eq!(body.get("parse_mode"), None, "{body}");
        assert_eq!(body["entities"], json!([]), "{body}");
    }
    let (bot, journal) = self::bot(responses(1, 1));
    Ctx::new(bot, incoming())
        .answer_streaming(stream::iter(["<b>a</b>".to_owned()]))
        .parse_mode(ParseMode::Html)
        .await
        .unwrap();
    for (_, body) in requests(&journal) {
        assert_eq!(body["parse_mode"], "HTML", "{body}");
        assert_eq!(body.get("entities"), None, "{body}");
    }
}

#[tokio::test(start_paused = true)]
async fn an_empty_stream_shows_the_placeholder_and_sends_nothing() {
    let (bot, journal) = bot(responses(1, 0));
    let answer = Ctx::new(bot, incoming())
        .answer_streaming(stream::iter(Vec::<String>::new()))
        .await
        .unwrap();
    assert_eq!(answer.text, "");
    assert_eq!(answer.messages, []);
    assert!(!answer.stopped);
    let requests = requests(&journal);
    assert_eq!(texts(&requests, "sendMessageDraft"), [""]);
    assert_eq!(requests.len(), 1);
}

#[tokio::test(start_paused = true)]
async fn a_rejected_draft_ends_the_answer_with_an_error() {
    let rejected = MockResponse::json::<SendMessageDraft>(
        400,
        &json!({"ok": false, "error_code": 400, "description": "Bad Request: chat is not private"}),
    )
    .unwrap();
    let (bot, journal) = bot(vec![rejected]);
    let error = Ctx::new(bot, incoming())
        .answer_streaming(stream::iter(["a".to_owned()]))
        .await
        .unwrap_err();
    assert!(error.to_string().contains("draft"), "{error}");
    assert_eq!(requests(&journal).len(), 1);
}

#[tokio::test(start_paused = true)]
async fn rich_markdown_is_streamed_through_rich_drafts_and_a_rich_message() {
    let rich_draft = || MockResponse::ok::<SendRichMessageDraft>(&true).unwrap();
    let rich_sent = MockResponse::ok::<SendRichMessage>(&incoming()).unwrap();
    let (bot, journal) = bot(vec![rich_draft(), rich_draft(), rich_sent]);
    let yielded = Arc::new(AtomicUsize::new(0));
    let answer = Ctx::new(bot, incoming())
        .answer_streaming(chunks(
            &["# Итог\n", "- раз\n", "- два", "\n- три"],
            &yielded,
        ))
        .rich_markdown()
        .can_stop(true)
        .await
        .unwrap();
    assert_eq!(answer.text, "# Итог\n- раз\n- два\n- три");
    assert_eq!(answer.messages.len(), 1);
    let requests = requests(&journal);
    let methods: Vec<&str> = requests.iter().map(|(method, _)| *method).collect();
    assert_eq!(
        methods,
        [
            "sendRichMessageDraft",
            "sendRichMessageDraft",
            "sendRichMessage"
        ]
    );
    assert_eq!(
        requests[0].1["rich_message"],
        json!({"markdown": "# Итог\n"})
    );
    assert_eq!(
        requests[1].1["rich_message"],
        json!({"markdown": "# Итог\n- раз\n- два"})
    );
    assert_eq!(requests[0].1["can_stop"], true);
    assert_eq!(requests[0].1["draft_id"], requests[1].1["draft_id"]);
    assert_eq!(
        requests[2].1["rich_message"],
        json!({"markdown": "# Итог\n- раз\n- два\n- три"})
    );
}

#[tokio::test(start_paused = true)]
async fn rich_html_is_not_split_and_an_empty_rich_stream_sends_nothing() {
    let rich_sent = MockResponse::ok::<SendRichMessage>(&incoming()).unwrap();
    let (bot, journal) = bot(vec![rich_sent]);
    let long = format!("<p>{}</p>", "я".repeat(5000));
    let parts = stream::iter([long.clone()]).then(|part| async move {
        tokio::time::sleep(Duration::from_millis(100)).await;
        part
    });
    let answer = Ctx::new(bot, incoming())
        .answer_streaming(parts)
        .rich_html()
        .await
        .unwrap();
    assert_eq!(answer.messages.len(), 1);
    let recorded = requests(&journal);
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].0, "sendRichMessage");
    assert_eq!(recorded[0].1["rich_message"], json!({"html": long}));
    let (bot, journal) = self::bot(Vec::new());
    let answer = Ctx::new(bot, incoming())
        .answer_streaming(stream::iter(Vec::<String>::new()))
        .rich_markdown()
        .await
        .unwrap();
    assert_eq!(answer.messages, []);
    assert_eq!(requests(&journal), []);
}
