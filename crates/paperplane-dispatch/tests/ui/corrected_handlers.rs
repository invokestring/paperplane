use paperplane_dispatch::filters::any;
use paperplane_dispatch::{Ctx, Data, Dispatcher, HandlerResult, Router};
use paperplane_types::Message;

struct Database;

async fn with_dependency(_: Ctx<Message>, _: Data<Database>) -> HandlerResult {
    Ok(())
}

async fn asynchronous() -> HandlerResult {
    Ok(())
}

async fn with_result() -> HandlerResult {
    Ok(())
}

fn main() {
    let router = Router::new()
        .message(any(), with_dependency)
        .message(any(), asynchronous)
        .message(any(), with_result);
    let _dispatcher = Dispatcher::new(router).data(Database);
}
