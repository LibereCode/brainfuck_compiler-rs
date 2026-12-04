//! Turn raw source (String) into _tokens_.
//! _Tokens_ are then passed to <./parser.rs>

use std::{fs::read, io};

#[derive(Debug, Clone)]
pub enum BrainfuckToken {
    GreaterThan,
    LessThan,
    Plus,
    Minus,
    Dot,
    Comma,
    LeftBracket,
    RightBracket,
}

fn get_tokens(bytes: &[u8]) -> Vec<BrainfuckToken> {
    let mut tokens: Vec<BrainfuckToken> = Vec::new();

    for byte in bytes {
        tokens.push(match byte {
            b'>' => BrainfuckToken::GreaterThan,
            b'<' => BrainfuckToken::LessThan,
            b'+' => BrainfuckToken::Plus,
            b'-' => BrainfuckToken::Minus,
            b'.' => BrainfuckToken::Dot,
            b',' => BrainfuckToken::Comma,
            b'[' => BrainfuckToken::LeftBracket,
            b']' => BrainfuckToken::RightBracket,
            _ => continue,
        });
    }

    tokens
}

/// # Errors
/// Will error if it fails to open the file.
pub fn run(path: &str) -> io::Result<Vec<BrainfuckToken>> {
    let bytes = read(path)?;

    let tokens = get_tokens(&bytes);
    // println!("{tokens:?}");

    Ok(tokens)
}
