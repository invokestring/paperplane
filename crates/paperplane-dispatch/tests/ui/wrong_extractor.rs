use paperplane_dispatch::filters::any;
use paperplane_dispatch::{HandlerResult, Router};

struct Database;

async fn handle(_: Database) -> HandlerResult {
    Ok(())
}

fn main() {
    let _router = Router::new().message(any(), handle);
}
