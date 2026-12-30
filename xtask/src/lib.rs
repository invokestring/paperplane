pub mod bench;
pub mod book;
pub mod codegen;
pub mod docs;
pub mod fixtures;
pub mod fuzz;
pub mod overrides;
pub mod semver;
pub mod spec;
pub mod template;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
