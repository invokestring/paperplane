use divan::counter::ItemsCount;
use paperplane_client::Bot;
use paperplane_dispatch::filters::text_eq;
use paperplane_dispatch::{Context, Ctx, Dispatcher, HandlerResult, RouteOutcome, Router};
use paperplane_test::{MockTransport, fake};
use paperplane_types::Message;
use tokio::runtime::{Builder, Runtime};

#[global_allocator]
static ALLOCATOR: divan::AllocProfiler = divan::AllocProfiler::system();

fn main() {
    divan::main();
}

fn runtime() -> Runtime {
    Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("dispatch performance tests require a current-thread Tokio runtime")
}

fn bot() -> Bot {
    Bot::with_transport(
        "42:benchmark-secret"
            .parse()
            .expect("benchmark token is a valid synthetic token"),
        MockTransport::new([]),
    )
    .build()
}

async fn handle(message: Ctx<Message>) -> HandlerResult {
    assert!(divan::black_box(&message.text).is_some());
    Ok(())
}

fn router(route_count: usize) -> Router {
    (0..route_count).fold(Router::new(), |router, index| {
        router.message(text_eq(format!("route-{index}")), handle)
    })
}

fn measure_router(
    bencher: divan::Bencher<'_, '_>,
    route_count: usize,
    text: &str,
    expected: RouteOutcome,
) {
    let runtime = runtime();
    let router = router(route_count);
    let context = Context::new(bot(), fake::message().text(text).update(1));
    bencher.counter(ItemsCount::new(1_u64)).with_inputs(|| context.clone()).bench_values(|context| {
        let outcome = runtime.block_on(router.dispatch(divan::black_box(context)))
            .expect("benchmark filters and the message extractor cannot reject their message update");
        assert_eq!(outcome, expected);
    });
}

#[divan::bench]
fn router_1(bencher: divan::Bencher<'_, '_>) {
    measure_router(bencher, 1, "route-0", RouteOutcome::Handled);
}

#[divan::bench]
fn router_100_first(bencher: divan::Bencher<'_, '_>) {
    measure_router(bencher, 100, "route-0", RouteOutcome::Handled);
}

#[divan::bench]
fn router_100_last(bencher: divan::Bencher<'_, '_>) {
    measure_router(bencher, 100, "route-99", RouteOutcome::Handled);
}

#[divan::bench]
fn router_100_miss(bencher: divan::Bencher<'_, '_>) {
    measure_router(bencher, 100, "absent", RouteOutcome::Unhandled);
}

fn measure_dispatcher(bencher: divan::Bencher<'_, '_>, route_count: usize, text: &str) {
    let runtime = runtime();
    let dispatcher = Dispatcher::new(router(route_count));
    let bot = bot();
    let update = fake::message().text(text).update(1);
    assert_eq!(
        runtime
            .block_on(dispatcher.feed(bot.clone(), update.clone()))
            .expect("the initial feed warms the default dispatcher using a valid message update"),
        RouteOutcome::Handled
    );
    bencher.counter(ItemsCount::new(1_u64)).with_inputs(|| update.clone()).bench_values(|update| {
        let outcome = runtime.block_on(dispatcher.feed(bot.clone(), divan::black_box(update)))
            .expect("a warmed dispatcher with default configuration and non-failing message routes accepts each feed");
        assert_eq!(outcome, RouteOutcome::Handled);
    });
}

#[divan::bench]
fn dispatcher_1(bencher: divan::Bencher<'_, '_>) {
    measure_dispatcher(bencher, 1, "route-0");
}

#[divan::bench]
fn dispatcher_100_last(bencher: divan::Bencher<'_, '_>) {
    measure_dispatcher(bencher, 100, "route-99");
}
