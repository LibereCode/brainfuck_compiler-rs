//! Takes _Tokens_ (see <./tokenizer.rs>) ~and convert to something-to-be-named (segments?).~
//! This module finishes the compiling.
//! That includes handling the logic and the order stuff should be done.

use std::io;

use crate::tokenizer::{self, BrainfuckToken};

#[derive(Debug)]
pub struct BrainfuckParse {
    tokens: Vec<BrainfuckToken>,
    position: usize,
    cells: [u8; u8::MAX as usize],
    ptr: u8,
}

/// # Errors
/// `io::Error` if `brainfuck_compiler::tokenizer::run(path)` fails to open `path`.
/// See the function at <./tokenizer.rs> for more info.
///
/// # Panics
/// Don't
pub fn parse_run(path: &str) -> io::Result<()> {
    let tokens = tokenizer::run(path)?;
    let mut parse = BrainfuckParse::new(tokens);
    parse.walk_da_bytes();
    println!();
    Ok(())
}

pub trait ParseBrainfuckTokens {
    fn new(tokens: Vec<BrainfuckToken>) -> Self;
    fn get_current(&self) -> Option<&BrainfuckToken>;
    fn advance(&mut self) -> Option<BrainfuckToken>;

    fn walk_da_bytes(&mut self);
    fn main_matcher(&mut self, cur: BrainfuckToken);

    fn read_input(self);
    fn handle_bracket_loop(&mut self);
}

impl ParseBrainfuckTokens for BrainfuckParse {
    fn new(tokens: Vec<BrainfuckToken>) -> Self {
        BrainfuckParse {
            tokens,
            position: 0usize,
            cells: [0u8; u8::MAX as usize],
            ptr: 0u8,
        }
    }

    fn get_current(&self) -> Option<&BrainfuckToken> {
        self.tokens.get(self.position)
    }
    fn advance(&mut self) -> Option<BrainfuckToken> {
        let prev = self.get_current().cloned();
        if prev.is_some() {
            self.position += 1;
        }
        prev
    }

    /// Kind of the main function/loop
    fn walk_da_bytes(&mut self) {
        while let Some(cur) = self.advance() {
            self.main_matcher(cur);
        }
    }
    fn main_matcher(&mut self, cur: BrainfuckToken) {
        // println!("{self:?}");
        // println!(
        //     "ptr-val:{}\tcur-token:{cur:?}\n---",
        //     self.cells[self.ptr as usize],
        // );
        // println!("{:?}", char::from(self.cells[self.ptr as usize]));
        match cur {
            BrainfuckToken::Plus => self.cells[self.ptr as usize] += 1,
            BrainfuckToken::Minus => self.cells[self.ptr as usize] -= 1,
            BrainfuckToken::GreaterThan => self.ptr += 1,
            BrainfuckToken::LessThan => self.ptr -= 1,
            BrainfuckToken::Dot => print!("{}", char::from(self.cells[self.ptr as usize])),
            BrainfuckToken::LeftBracket => self.handle_bracket_loop(),
            BrainfuckToken::RightBracket => todo!(), // Left should handle or error?
            BrainfuckToken::Comma => todo!(),
        }
    }

    fn handle_bracket_loop(&mut self) {
        let mut still_loops = 0;
        let mut prev_ptr_val = 0;
        let first_pos = self.position;
        // Skip until matching bracket if ptr-val == 0
        if self.cells[self.ptr as usize] == 0 {
            loop {
                match self.advance() {
                    Some(BrainfuckToken::RightBracket) => return,
                    // Will do the same. This make them skip until matching.
                    Some(BrainfuckToken::LeftBracket) => self.handle_bracket_loop(),
                    _ => {}
                }
            }
        }
        // Else repeat loop until shit is 0
        loop {
            match self.advance() {
                Some(BrainfuckToken::LeftBracket) => self.handle_bracket_loop(),
                Some(BrainfuckToken::RightBracket) | None => {
                    let ptr_val = self.cells[self.ptr as usize];
                    if ptr_val == 0 {
                        break;
                    }
                    if prev_ptr_val == ptr_val {
                        still_loops += 1;
                        assert!(still_loops < 10, "Nothing ever happens...");
                    }
                    prev_ptr_val = ptr_val;
                    self.position = first_pos;
                }
                Some(cur) => self.main_matcher(cur), // self.main_matcher(cur),
            }
        }
    }

    /// TODO: how? What even is this really? Stdin? Wait until input? Crash?
    fn read_input(self) {}
}
