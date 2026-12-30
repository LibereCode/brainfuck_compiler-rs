//! Takes _Tokens_ (see <./tokenizer.rs>) ~and convert to something-to-be-named (segments?).~
//! This module finishes the compiling.
//! That includes handling the logic and the order stuff should be done.

use std::io::{Stdout, Write};

use crate::{DynResult, tokenizer::BrainfuckToken};

#[derive(Debug)]
pub struct BrainfuckParse<W: Write> {
    tokens: Vec<BrainfuckToken>,
    position: usize,
    cells: [u8; u8::MAX as usize],
    ptr: u8,
    input: Vec<u8>,
    pub output: W,
}

pub trait ParseBrainfuckTokens<W> {
    fn new(tokens: Vec<BrainfuckToken>, input: Vec<u8>, stdout: W) -> Self;
    fn get_current(&self) -> Option<&BrainfuckToken>;
    fn advance(&mut self) -> Option<BrainfuckToken>;

    /// # Errors
    /// See `parser::main_matcher(cur)`
    fn walk_da_bytes(&mut self) -> DynResult<()>;
    /// # Errors
    /// Errors if it fails in writing to `self::output`.
    fn main_matcher(&mut self, cur: BrainfuckToken) -> DynResult<()>;

    fn read_input(&mut self);
    /// # Errors
    /// See `parser::main_matcher(cur)`
    fn handle_bracket_loop(&mut self) -> DynResult<()>;
}

impl<W: Write> ParseBrainfuckTokens<W> for BrainfuckParse<W> {
    fn new(tokens: Vec<BrainfuckToken>, input: Vec<u8>, output: W) -> Self {
        BrainfuckParse {
            tokens,
            position: 0usize,
            cells: [0u8; u8::MAX as usize],
            ptr: 0u8,
            input,
            output,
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
    ///
    /// # Errors
    /// See `parser::main_matcher(cur)`
    fn walk_da_bytes(&mut self) -> DynResult<()> {
        while let Some(cur) = self.advance() {
            self.main_matcher(cur)?;
        }
        Ok(())
    }
    fn main_matcher(&mut self, cur: BrainfuckToken) -> DynResult<()> {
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
            BrainfuckToken::Dot => {
                write!(self.output, "{}", char::from(self.cells[self.ptr as usize]))?;
            }
            BrainfuckToken::LeftBracket => self.handle_bracket_loop()?,
            BrainfuckToken::RightBracket => todo!(), // Left should handle or error?
            BrainfuckToken::Comma => self.read_input(),
        }
        Ok(())
    }

    fn handle_bracket_loop(&mut self) -> DynResult<()> {
        let mut still_loops = 0;
        let mut prev_ptr_val = 0;
        let first_pos = self.position;
        // Skip until matching bracket if ptr-val == 0
        if self.cells[self.ptr as usize] == 0 {
            loop {
                match self.advance() {
                    Some(BrainfuckToken::RightBracket) => return Ok(()), // XXX ????
                    // Will do the same. This make them skip until matching.
                    Some(BrainfuckToken::LeftBracket) => self.handle_bracket_loop()?,
                    _ => {}
                }
            }
        }
        // Else repeat loop until shit is 0
        loop {
            match self.advance() {
                Some(BrainfuckToken::LeftBracket) => self.handle_bracket_loop()?,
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
                Some(cur) => self.main_matcher(cur)?, // self.main_matcher(cur),
            }
        }
        Ok(())
    }

    /// This is maybe correct-ish way to read input.
    fn read_input(&mut self) {
        if self.input.is_empty() {
            // XXX What should happen if no argument byte is available?
            // Will be $ = 0 $ for now
            self.cells[self.ptr as usize] = 0u8;
        } else {
            self.cells[self.ptr as usize] = self.input.remove(0);
        }
    }
}
