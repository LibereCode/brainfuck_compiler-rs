//! Will create a binary, that can compile brainfuck into another binary.
//!
//! In reality it will be an embedded `rustc`, that in turn will create
//! rust-binaries based on the parsed brainfuck.
//! A classic _compiler->compiler_ compiling compiler.
//!
//! Currently just source from unrelated rust-scratch
//!
//! # TODO:
//! - [ ] figure out how to produce machine-code instead of just printing.

// use std::{
//     env,
//     error::Error,
//     ffi::OsString,
//     fs,
//     path::{Path, PathBuf},
//     process::{self, Command},
// };
//
// /// `OUTPUT_EXE` (`argv[2]`|`args.skip(1)[1]`) is **Optional**
// ///
// /// # Errors
// /// Possible errors/failures:
// /// 1. To `canonicalize()` `INPUT_FILE` (get absolute path).
// /// 1. See `embed()` for more.
// pub fn compiler_run() -> Result<(), Box<dyn Error>> {
//     let args: Vec<OsString> = env::args_os().skip(1).collect();
//     if args.is_empty() {
//         return Err("usage: embedc INPUT_FILE[ OUTPUT_EXE]".into());
//     }
//
//     let input = fs::canonicalize(&args[0])?;
//     let output = if args.len() == 1 {
//         // by default,
//         PathBuf::from(
//             input
//                 .to_string_lossy()
//                 .rsplit_once('.')
//                 .unwrap_or(("embedc.out", ""))
//                 .0,
//         )
//     } else {
//         PathBuf::from(&args[1])
//     };
//
//     // Why isn't it called something like.... "absolute_path" or "realpath"
//
//     embed(&input, output)
// }
//
// /// # Errors
// /// Possible errors/failures:
// /// 1. Getting current working directory.
// /// 1. Create directories to `OUTPUT_FILE`.
// /// 1. See `generate_source()`
// /// 1. _Rustc_ exit status is bad.
// pub fn embed(input: &Path, output: PathBuf) -> Result<(), Box<dyn Error>> {
//     let output = if output.is_absolute() {
//         output
//     } else {
//         env::current_dir()?.join(output)
//     };
//
//     // roughly equivalent to (sh) `work="$(mktemp --directory)/embedc-$PID"`
//     // (assuming PID==program pid, which it isn't... Yes)
//     let work = env::temp_dir().join(format!("embedc-{}", process::id()));
//     fs::create_dir_all(&work)?;
//     let src_path = work.join("main.rs");
//     fs::write(&src_path, generate_source(input))?;
//
//     let status = Command::new("rustc")
//         .args(["--edition=2021", "-C", "opt-level=3", "-o"])
//         .arg(&output)
//         .arg(&src_path)
//         .status();
//
//     let _ = fs::remove_dir_all(&work);
//
//     let status = status?;
//     if !status.success() {
//         return Err("rustc failed".into());
//     }
//     Ok(())
// }
//
// /// `include_bytes!` embeds content of `input` at _comp-time_,
// /// removing the need for executable to keep it _run-time_.
// fn generate_source(input: &Path) -> String {
//     format!(
//         "static DATA: &[u8] = include_bytes!({:?});\n\
//          fn main() {{\n\
//          \x20   use std::io::Write;\n\
//          \x20   let mut out = std::io::stdout().lock();\n\
//          \x20   let _ = out.write_all(DATA);\n\
//          \x20   let _ = out.flush();\n\
//          }}\n",
//         input.display().to_string()
//     )
// }
