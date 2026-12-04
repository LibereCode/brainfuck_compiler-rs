use std::{
    collections::vec_deque::VecDeque,
    env,
    fs::read,
    io::{self, IsTerminal, Read},
};

use crate::{
    parser::{BrainfuckParse, ParseBrainfuckTokens},
    tokenizer,
};

/// Input is used for _Brainfuck's_ `,` command, which reads 1 byte of input
/// Also returns the path to the _source-brain-fuck-file_
///
/// Where input comes from is in this order of prio (with condition):
/// 1. `stdin`                       (if tty/piped)
/// 1. From joined `args`            (if any where given)
///    First argument will be treated as file-path, beyond that as input.
/// 1. Fallback to `b"fallback\n"`   (🤨)
///
/// # Errors
/// See `brainfuck_compiler::{tokenizer::run(), parser::parse_run()}`
pub fn get_input(default_path: &str) -> io::Result<(String, Vec<u8>)> {
    let mut args: Vec<String> = env::args().skip(1).collect();
    let file_path = if args.is_empty() {
        default_path.to_string()
    } else {
        args.remove(0)
    };
    let mut buf = Vec::new();

    // 1. piped (not terminal)
    let stdin = io::stdin();
    if !stdin.is_terminal() {
        stdin.lock().read_to_end(&mut buf)?; // <- maybe implement check if it is streaming stdin ?
    } else
    // 2. argv (joined, newline-separated)
    if !args.is_empty() {
        buf = args.join("\n").into_bytes();
    } else
    // 3. fallback
    {
        let fallback = b"fallback\n";
        buf = fallback.to_vec();
    }
    Ok((file_path, buf))
}

/// # Errors
/// Will fail/error if:
/// 1. `brainfuck_compiler::cli::get_input()` (stdin do be goofy)
/// 1. `read(path)` (path does not exist)
///
/// See the function at <./tokenizer.rs> for more info.
///
/// # Panics
/// Please, don't. Stay calm!
pub fn run_cli(default_path: &str) -> io::Result<()> {
    let (path, buf) = get_input(default_path)?;
    let bytes = read(path)?;
    let tokens = tokenizer::get_tokens(&bytes);
    let mut parse = BrainfuckParse::new(tokens, buf);
    parse.walk_da_bytes();
    println!();
    Ok(())
}
