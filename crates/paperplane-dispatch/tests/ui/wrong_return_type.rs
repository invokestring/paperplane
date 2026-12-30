use paperplane_dispatch::Router;
use paperplane_dispatch::filters::any;

async fn handle() -> u32 {
    42
}

fn main() {
    let _router = Router::new().message(any(), handle);
}
