pub mod analyze;
pub mod coverage;
pub mod diff;
mod fetch;
pub mod ir;
mod markdown;
pub mod parse;
pub mod snapshot;

pub use fetch::{fetch, print_version};
