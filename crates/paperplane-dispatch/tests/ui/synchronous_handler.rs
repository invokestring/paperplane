use paperplane_dispatch::filters::any;
use paperplane_dispatch::{HandlerResult, Router};

fn handle() -> HandlerResult {
    Ok(())
}

fn main() {
    let _router = Router::new().message(any(), handle);
}
