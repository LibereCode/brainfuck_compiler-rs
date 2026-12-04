//! See <./lib.rs> for modules
//!
//! # TODO:
//! - [ ] Filename via cli (replacing current hardcorded variable)
//! - [ ] Implement `BrainfuckToken::Comma` ','
//! - [ ] Write tests (module and rustdoc-codeblocks)

use std::io;

use brainfuck_compiler::parser::parse_run;

const FILENAME: &str = "hello.bf"; // "simple.bf";

fn main() -> io::Result<()> {
    // tokenizer::run(FILENAME)?;
    parse_run(FILENAME)?;

    Ok(())
}
