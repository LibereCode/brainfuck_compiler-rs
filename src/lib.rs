//! I prefer to put modules here (in ./lib.rs) because:
//! - Modules can be used as an api.
//! - Will perform doc-test, which I find is a nice way to do tests.

pub mod cli;
pub mod compiler;
pub mod parser;
pub mod tokenizer;
