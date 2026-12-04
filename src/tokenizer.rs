//! Turn raw source (String) into _tokens_.
//! _Tokens_ are then passed to <./parser.rs>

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

#[must_use]
/// Will turn an array of bytes (`b"b for bytes"`; | `String::from("foobar").as_bytes()`); )
/// into `tokens: Vec<BrainfuckToken>`
pub fn get_tokens(bytes: &[u8]) -> Vec<BrainfuckToken> {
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
