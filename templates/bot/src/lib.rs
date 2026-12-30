mod handlers;
mod runtime;

pub use runtime::{Launch, LaunchError, RunError, run};

use paperplane::prelude::*;

#[must_use]
pub fn router() -> Router {
    Router::new()
        .include(handlers::router())
        .error(any(), handlers::report)
}

#[must_use]
pub fn dispatcher() -> Dispatcher {
    Dispatcher::new(router())
}
