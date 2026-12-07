//! See <./lib.rs> for modules
//!
//! # TODO:
//! - [ ] Filename via cli (replacing current hardcorded variable)
//! - [ ] Implement `BrainfuckToken::Comma` ','
//! - [ ] Write tests (module and rustdoc-codeblocks)

use std::io;

use brainfuck_compiler::{self, cli::run_cli};

const DEFAULT_PATH: &str = "hello.bf"; // "simple.bf";

fn main() -> io::Result<()> {
    run_cli(DEFAULT_PATH)?;
    // let _ = compiler::run();

    Ok(())
}
