use std::any::type_name;
use std::error::Error;
use std::future::Future;
use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use paperplane_client::{Bot, GetMe};
use paperplane_dispatch::{Context, Ctx, Data, Extensions, FromContext, Rejection};
use paperplane_test::{MockResponse, MockTransport};
use paperplane_types::{Message, Update, User};
use serde_json::json;

const TOKEN: &str = "42:context-secret";

fn bot(transport: MockTransport) -> Bot {
    Bot::with_transport(TOKEN.parse().unwrap(), transport).build()
}

fn context() -> Context {
    let update = serde_json::from_value(json!({
        "update_id": 17,
        "future_signal": {"value": 42}
    }))
    .unwrap();
    Context::new(bot(MockTransport::new([])), update)
}

struct Settings {
    count: AtomicUsize,
}

#[test]
fn type_map_distinguishes_types_replaces_values_and_removes_ownership() {
    let mut values = Extensions::default();
    assert!(values.is_empty());
    assert!(values.get::<String>().is_none());
    assert!(values.get_arc::<String>().is_none());
    assert!(values.insert(7_u32).is_none());
    assert!(values.insert(9_u64).is_none());
    assert_eq!(values.len(), 2);
    assert_eq!(values.get::<u32>(), Some(&7));
    assert_eq!(values.get::<u64>(), Some(&9));
    assert_eq!(*values.insert(11_u32).unwrap(), 7);
    assert_eq!(*values.remove::<u32>().unwrap(), 11);
    assert!(values.remove::<u32>().is_none());
    assert_eq!(values.len(), 1);
}

#[test]
fn cloned_type_maps_share_values_and_keep_changes_local() {
    let mut values = Extensions::default();
    values.insert(Settings {
        count: AtomicUsize::new(1),
    });
    let mut copy = values.clone();
    let original = values.get_arc::<Settings>().unwrap();
    let shared = copy.get_arc::<Settings>().unwrap();
    assert!(Arc::ptr_eq(&original, &shared));
    shared.count.fetch_add(1, Ordering::Relaxed);
    assert_eq!(original.count.load(Ordering::Relaxed), 2);
    copy.insert(Settings {
        count: AtomicUsize::new(9),
    });
    assert_eq!(
        copy.get::<Settings>()
            .unwrap()
            .count
            .load(Ordering::Relaxed),
        9
    );
    assert_eq!(
        values
            .get::<Settings>()
            .unwrap()
            .count
            .load(Ordering::Relaxed),
        2
    );
    copy.remove::<Settings>();
    assert!(copy.is_empty());
    assert_eq!(values.len(), 1);
}

#[test]
fn extending_shared_scopes_preserves_both_sources_and_overlay_priority() {
    let mut defaults = Extensions::default();
    defaults.insert(1_u32);
    defaults.insert(2_u64);
    let mut overrides = Extensions::default();
    overrides.insert(3_u32);
    let mut scoped = Extensions::default();
    scoped.extend(defaults.clone());
    scoped.extend(overrides.clone());
    assert_eq!(scoped.get::<u32>(), Some(&3));
    assert_eq!(scoped.get::<u64>(), Some(&2));
    assert_eq!(defaults.get::<u32>(), Some(&1));
    assert_eq!(overrides.get::<u64>(), None);
    assert_eq!(*scoped.remove::<u32>().unwrap(), 3);
    assert_eq!(overrides.get::<u32>(), Some(&3));
}

#[test]
fn removing_the_last_type_map_reference_releases_the_value() {
    let resource = Arc::new(());
    let weak = Arc::downgrade(&resource);
    let mut values = Extensions::default();
    values.insert(resource);
    let copy = values.clone();
    let removed = values.remove::<Arc<()>>().unwrap();
    drop(removed);
    assert!(weak.upgrade().is_some());
    drop(copy);
    assert!(weak.upgrade().is_none());
}

#[test]
fn type_map_debug_does_not_require_or_print_value_debug() {
    let mut values = Extensions::default();
    values.insert(Settings {
        count: AtomicUsize::new(1),
    });
    values.insert("private dependency value".to_owned());
    let debug = format!("{values:?}");
    assert!(debug.contains("Extensions"));
    assert!(!debug.contains("private dependency value"));
}

#[tokio::test]
async fn bot_extraction_preserves_the_original_transport() {
    let user: User = serde_json::from_value(json!({
        "id":42,"is_bot":true,"first_name":"context bot"
    }))
    .unwrap();
    let transport = MockTransport::new([MockResponse::ok::<GetMe>(&user).unwrap()]);
    let initial = context();
    let context = Context::new(bot(transport.clone()), initial.update().clone());
    let extracted = Bot::from_context(&context).await.unwrap();
    assert_eq!(extracted.get_me().await.unwrap(), user);
    transport.journal().expect::<GetMe>();
    transport.assert_finished();
    assert!(!format!("{context:?}").contains(TOKEN));
}

#[tokio::test]
async fn update_extraction_keeps_the_id_and_unknown_payload() {
    let context = context();
    let extracted = Update::from_context(&context).await.unwrap();
    assert_eq!(extracted, *context.update());
    assert_eq!(
        serde_json::to_value(extracted).unwrap(),
        json!({"update_id":17,"future_signal":{"value":42}})
    );
}

#[tokio::test]
async fn update_extraction_preserves_deep_message_chains_on_the_default_stack() {
    let mut message = json!({
        "message_id": 1, "date": 1, "chat": {"id": 1, "type": "private"}
    });
    for depth in 0..100 {
        let mut parent = json!({
            "message_id": 1, "date": 1, "chat": {"id": 1, "type": "private"}
        });
        let field = if depth % 2 == 0 {
            "pinned_message"
        } else {
            "reply_to_message"
        };
        parent[field] = message;
        message = parent;
    }
    let update: Update =
        serde_json::from_value(json!({"update_id": 31, "message": message})).unwrap();
    let context = Context::new(bot(MockTransport::new([])), update);
    let extracted = Update::from_context(&context).await.unwrap();
    assert_eq!(extracted, *context.update());
}

#[tokio::test]
async fn context_extraction_shares_the_update_and_isolates_extension_changes() {
    let mut context = context();
    context.extensions_mut().insert(7_u32);
    let mut extracted = Context::from_context(&context).await.unwrap();
    assert!(std::ptr::eq(context.update(), extracted.update()));
    assert!(Arc::ptr_eq(
        &context.extensions().get_arc::<u32>().unwrap(),
        &extracted.extensions().get_arc::<u32>().unwrap()
    ));
    extracted.extensions_mut().insert(9_u32);
    assert_eq!(context.extensions().get::<u32>(), Some(&7));
}

#[tokio::test]
async fn data_extraction_shares_nonclone_state_and_outlives_the_context() {
    let mut context = context();
    context.extensions_mut().insert(Settings {
        count: AtomicUsize::new(4),
    });
    let extracted = Data::<Settings>::from_context(&context).await.unwrap();
    let copy = extracted.clone();
    assert!(Arc::ptr_eq(&extracted.0, &copy.0));
    extracted.count.fetch_add(1, Ordering::Relaxed);
    assert_eq!(copy.count.load(Ordering::Relaxed), 5);
    drop(context);
    assert_eq!(extracted.count.load(Ordering::Relaxed), 5);
}

#[test]
fn data_can_wrap_and_clone_nonclone_values() {
    let data = Data::new(Settings {
        count: AtomicUsize::new(3),
    });
    let copy = data.clone();
    assert!(Arc::ptr_eq(&data.0, &copy.0));
    assert_eq!(copy.count.load(Ordering::Relaxed), 3);
}

#[tokio::test]
async fn missing_data_reports_the_requested_type_and_registration_hint() {
    let context = context();
    let Err(error) = Data::<Settings>::from_context(&context).await else {
        panic!("missing dependency was extracted");
    };
    assert!(
        matches!(error, Rejection::MissingData { data_type } if data_type == type_name::<Settings>())
    );
    assert!(error.to_string().contains("Dispatcher::data"));
    assert!(error.source().is_none());
}

#[tokio::test]
async fn optional_data_distinguishes_registered_and_missing_types() {
    let mut context = context();
    assert!(
        Option::<Data<u32>>::from_context(&context)
            .await
            .unwrap()
            .is_none()
    );
    context.extensions_mut().insert(7_u32);
    let extracted = Option::<Data<u32>>::from_context(&context)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(*extracted, 7);
}

#[derive(Debug)]
struct InvalidField;

impl FromContext for InvalidField {
    async fn from_context(_: &Context) -> Result<Self, Rejection> {
        tokio::task::yield_now().await;
        Err(Rejection::Invalid {
            extractor: "InvalidField",
            source: Box::new(io::Error::new(io::ErrorKind::InvalidData, "invalid value")),
        })
    }
}

#[tokio::test]
async fn optional_extraction_preserves_invalid_data_errors_and_their_source() {
    let error = Option::<InvalidField>::from_context(&context())
        .await
        .unwrap_err();
    assert!(matches!(
        error,
        Rejection::Invalid {
            extractor: "InvalidField",
            ..
        }
    ));
    assert_eq!(
        error
            .source()
            .unwrap()
            .downcast_ref::<io::Error>()
            .unwrap()
            .kind(),
        io::ErrorKind::InvalidData
    );
}

#[tokio::test]
async fn result_extraction_passes_success_and_rejections_to_the_handler() {
    let mut context = context();
    assert!(matches!(
        Result::<Data<u32>, Rejection>::from_context(&context)
            .await
            .unwrap(),
        Err(Rejection::MissingData { .. })
    ));
    context.extensions_mut().insert(7_u32);
    assert_eq!(
        *Result::<Data<u32>, Rejection>::from_context(&context)
            .await
            .unwrap()
            .unwrap(),
        7
    );
    let invalid = Result::<InvalidField, Rejection>::from_context(&context)
        .await
        .unwrap()
        .unwrap_err();
    assert_eq!(invalid.source().unwrap().to_string(), "invalid value");
}

#[derive(Debug)]
struct CurrentUpdateId(i64);

impl FromContext for CurrentUpdateId {
    async fn from_context(context: &Context) -> Result<Self, Rejection> {
        tokio::task::yield_now().await;
        Ok(Self(context.update().update_id))
    }
}

#[tokio::test]
async fn typed_message_context_shares_the_update_and_outlives_the_source() {
    let update = serde_json::from_value(json!({
        "update_id": 17,
        "edited_message": {
            "message_id": 3, "date": 1, "chat": {"id": 7, "type": "private"}, "text": "edited"
        }
    }))
    .unwrap();
    let source = Context::new(bot(MockTransport::new([])), update);
    let message = Ctx::<Message>::from_context(&source).await.unwrap();
    let whole = Ctx::<Update>::from_context(&source).await.unwrap();
    assert!(std::ptr::eq(
        std::ptr::from_ref(&*message),
        source.origin_message().unwrap()
    ));
    assert!(std::ptr::eq(std::ptr::from_ref(&*whole), source.update()));
    let copy = message.clone();
    drop((whole, message, source));
    assert_eq!(copy.text.as_deref(), Some("edited"));
    assert!(matches!(
        Ctx::<Message>::from_context(&context()).await,
        Err(Rejection::MissingEvent { event: "Message" })
    ));
}

#[tokio::test]
async fn typed_context_extracts_and_shares_nonclone_events_with_the_bot() {
    let context = context();
    let extracted = Ctx::<CurrentUpdateId>::from_context(&context)
        .await
        .unwrap();
    let copy = extracted.clone();
    assert_eq!(extracted.0, 17);
    assert!(std::ptr::eq(
        std::ptr::from_ref(&*extracted),
        std::ptr::from_ref(&*copy)
    ));
    assert_eq!(
        format!("{:?}", extracted.bot()),
        format!("{:?}", context.bot())
    );
    assert!(!format!("{extracted:?}").contains(TOKEN));
}

#[test]
fn typed_context_can_own_a_manually_supplied_event() {
    let event = Ctx::new(bot(MockTransport::new([])), CurrentUpdateId(31));
    assert_eq!(event.0, 31);
    assert_eq!(event.clone().0, 31);
}

fn assert_send_sync<T: Send + Sync>() {}

fn assert_send_future(_: impl Future + Send) {}

#[test]
fn contexts_extractors_and_their_futures_are_send_without_a_static_borrow() {
    assert_send_sync::<Context>();
    assert_send_sync::<Extensions>();
    assert_send_sync::<Data<Settings>>();
    assert_send_sync::<Ctx<CurrentUpdateId>>();
    let context = context();
    assert_send_future(Data::<Settings>::from_context(&context));
    assert_send_future(Ctx::<CurrentUpdateId>::from_context(&context));
    assert_send_future(Option::<Data<Settings>>::from_context(&context));
    assert_send_future(Result::<Data<Settings>, Rejection>::from_context(&context));
}
