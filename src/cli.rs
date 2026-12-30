use std::{
    collections::HashMap,
    env,
    fs::read,
    io::{self, IsTerminal, Read},
    ops::Deref,
};

use crate::{
    DynResult,
    parser::{BrainfuckParse, ParseBrainfuckTokens},
    tokenizer,
};

const VERSION: &str = "0.1.0";

const DEFAULT_PATH: &str = "hello.bf"; /* "simple.bf"; */

pub type StrPairMap = HashMap<&'static str, Option<String>>;

#[derive(Debug)]
pub enum Opt {
    /// -'f'|--"flag"
    Flag(char, &'static str),
    /// -'f'|--"flag" `<meta_arg>`
    Arg(char, &'static str, &'static str),
}

#[derive(Debug)]
pub enum ArgParseError {
    MissingArg(String),
    //NotImplementedFlag(String),
    UnknownFlag(String),
}
impl std::fmt::Display for ArgParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArgParseError::MissingArg(s) => write!(f, "MissingArg({s})"),
            //ArgParseError::NotImplementedFlag(s) => write!(f, "NotImplemetedFlag({s})"),
            ArgParseError::UnknownFlag(s) => write!(f, "UnknownFlag({s})"),
        }
    }
}
impl std::error::Error for ArgParseError {}

/// # Errors
/// Will error if bad arguments AND|OR order were provided.
///
/// # Panics
/// Could panic, but mostly from checked `expect()`.
pub fn arg_parse(args: &[&str], opts: &[Opt]) -> DynResult<(StrPairMap, Vec<String>)> {
    let mut flags: HashMap<&'static str, Option<String>> = opts
        .iter()
        .map(|o| {
            let long = match o {
                Opt::Flag(_, l) | Opt::Arg(_, l, _) => *l,
            };
            (long, None)
        })
        .collect();

    let mut positionals = Vec::new();
    let mut i = 0;

    while i < args.len() {
        let arg = args[i];

        if let Some(long) = arg.strip_prefix("--") {
            // long flag
            let entry = opts
                .iter()
                .find(|o| match o {
                    Opt::Flag(_, l) | Opt::Arg(_, l, _) => *l == long,
                })
                .ok_or_else(|| ArgParseError::UnknownFlag(format!("--{long}")))?;

            match entry {
                Opt::Flag(_, lo) => {
                    *flags
                        .get_mut(lo)
                        .unwrap_or_else(|| panic!("--{long} already found")) = Some(String::new());
                }
                Opt::Arg(_, lo, _) => {
                    i += 1;
                    let val = args.get(i).ok_or_else(|| {
                        ArgParseError::MissingArg(format!(
                            "--{lo} need <arg>, but was positioned last."
                        ))
                    })?;
                    *flags.get_mut(lo).unwrap() = Some(val.to_string());
                }
            }
        } else if let Some(shorts) = arg.strip_prefix('-') {
            // short flags, possibly grouped
            let mut j = 0;
            while j < shorts.len() {
                let c = shorts[j..]
                    .chars()
                    .next()
                    .expect("At least 1 char(short flag) left.");
                let entry = opts
                    .iter()
                    .find(|o| match o {
                        Opt::Flag(s, _) | Opt::Arg(s, _, _) => *s == c,
                    })
                    .ok_or_else(|| ArgParseError::UnknownFlag(format!("-{c}")))?;

                match entry {
                    Opt::Flag(sh, lo) => {
                        *flags
                            .get_mut(lo)
                            .unwrap_or_else(|| panic!("-{sh} already found")) = Some(String::new());
                        j += c.len_utf8();
                    }
                    Opt::Arg(sh, lo, _) => {
                        let rest = &shorts[j + c.len_utf8()..];
                        if rest.is_empty() {
                            // `-f arg` (next token)
                            i += 1;
                            let val = args.get(i).ok_or_else(|| {
                                ArgParseError::MissingArg(format!(
                                    "-{sh} need <arg>, but was positioned last."
                                ))
                            })?;
                            *flags
                                .get_mut(lo)
                                .unwrap_or_else(|| panic!("-{sh} already found")) =
                                Some(val.to_string());
                        } else {
                            // `-farg` (same token)
                            *flags
                                .get_mut(lo)
                                .unwrap_or_else(|| panic!("-{sh} already found")) =
                                Some(rest.to_string());
                        }
                        break; // last char in group (if it takes an arg)
                    }
                }
            }
        } else {
            positionals.push(arg.to_string());
        }

        i += 1;
    }

    Ok((flags, positionals))
}

/// Print help and exits.
/// The _help-msg_ is compatible with `help2man`.
fn help(arg0: &str) {
    println!(
        "Usage: {arg0} [OPTION]...
A compiler|script-runner for the brainfuck language.

\t-h, --help       \t\tPrint this message (help) and exit
\t-v, --version    \t\tPrint version and exit

\t-f, --file=path  \t\tChoose target brainfuck file.
"
    );
    std::process::exit(0);
}
fn version() {
    println!("v{VERSION}");
    std::process::exit(0);
}

// fn argparse() -.

/// Input is used for _Brainfuck's_ `,` command, which reads 1 byte of input
/// Also returns the path to the _source-brain-fuck-file_
///
/// Where input comes from is in this order of prio (with condition):
/// 1. `stdin`                       (if tty/piped)
/// 2. From joined `args`            (if any where given)
///    First argument will be treated as file-path, beyond that as input.
/// 3. Fallback to `b"fallback\n"`   (🤨)
///
/// # Errors
/// See `brainfuck_compiler::{tokenizer::run(), parser::parse_run()}`
///
/// # Panics
/// Arg0 always defined, so can't panic.
pub fn get_input(args: &[String]) -> io::Result<Vec<u8>> {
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
    Ok(buf)
}

/// `(flags:HashMap<&str, Option<String>>, positionals:Vec<String>)`
///
/// # Errors
/// Will error if `arg_parse` fails.
pub fn match_args(args: &mut env::Args) -> DynResult<(StrPairMap, Vec<String>)> {
    let opts = vec![
        Opt::Arg('f', "file", "FILE"),
        Opt::Flag('h', "help"),
        // Opt::Flag('v', "verbose"),
        Opt::Flag('V', "version"),
    ];
    let args_raw: Vec<String> = args.collect();
    let args_refs: Vec<&str> = args_raw.iter().map(String::deref).collect();
    arg_parse(&args_refs, &opts)
}

/// # Errors
/// Will fail/error if:
/// 1. `brainfuck_compiler::cli::get_input()` (stdin do be goofy)
/// 2. `read(path)` (path does not exist)
/// 3. `ArgParseError(s)` (Failed to parse arguments)
///
/// See the function at <./tokenizer.rs> for more info.
///
/// # Panics
/// Please, don't. Stay calm!
pub fn run_cli() -> DynResult<()> {
    let mut args = env::args();
    let arg_0 = args.next().expect("Arg 0 is always defined.");

    let (flags, positionals) = match_args(&mut args)?;

    let mut path = DEFAULT_PATH;
    for &k in flags.keys() {
        if let Some(val) = flags.get(k)
            && let Some(v) = val.as_ref()
        {
            match k {
                "help" => {
                    help(&arg_0);
                }
                "version" => version(),
                "file" => {
                    if v.is_empty() {
                        Err(ArgParseError::MissingArg(
                            "-f|--file need <arg>, got none.".to_string(),
                        ))?;
                    }
                    path = v;
                }
                fl => {
                    Err(ArgParseError::UnknownFlag(fl.to_string()))?;
                }
            }
        }
    }

    let input = get_input(&positionals)?;
    let bytes = read(path)?;
    let tokens = tokenizer::get_tokens(&bytes);
    let mut parse = BrainfuckParse::new(tokens, input, io::stdout().lock());
    parse.walk_da_bytes()?;
    println!();
    Ok(())
}
