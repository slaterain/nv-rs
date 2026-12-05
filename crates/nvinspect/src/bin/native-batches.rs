//! `native-batches [--root DIR] write | show <batch ID> | summary | find <address>..`: the
//! translated functions still without a native version, in numbered batches that contributors claim
//! (`nvinspect::native_batches`, `NATIVE-BATCHES.md`). Run it from the repository's top folder (or
//! name that folder with `--root`).
//!
//! - `write` writes `NATIVE-BATCHES.md`, keeping every batch already in it, and adds new batches
//!   for the functions left that no batch covers.
//! - `show <batch ID>` lists the batch's functions still without a native version.
//! - `summary` gives translated, native and left functions per crate, and the totals.
//! - `find <address>..` names each function's file, whether it is native, and its batch.

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut root = PathBuf::from(".");
    if args.first().map(String::as_str) == Some("--root") {
        if args.len() < 2 {
            eprintln!("native-batches: --root takes a folder");
            return ExitCode::from(2);
        }
        root = PathBuf::from(args.remove(1));
        args.remove(0);
    } else if !root.join("crates").is_dir() {
        // Not run from the top folder: the checkout this program was built from.
        root = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    }
    match nvinspect::native_batches::run(&root, &args) {
        Ok(out) => {
            print!("{out}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("native-batches: {e}");
            ExitCode::from(2)
        }
    }
}
