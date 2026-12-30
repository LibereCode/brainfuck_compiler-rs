//! See <./lib.rs> for modules
//!
//! # TODO:
//! - [ ] Filename via cli (replacing current hardcorded variable)
//! - [ ] Implement `BrainfuckToken::Comma` ','
//! - [ ] Write tests (module and rustdoc-codeblocks)

use std::io;

use brainfuck_compiler::{self, cli::run_cli};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run_cli()?;
    // let _ = compiler::run();

    Ok(())
}
