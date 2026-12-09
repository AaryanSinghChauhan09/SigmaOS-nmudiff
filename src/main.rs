// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! nmudiff — compare two Debian package metadata files (.dsc/.changes).

use std::env;
use std::fs;
use std::process::ExitCode;

use sigmaos_nmudiff::{diff_control, parse_deb822, render_diff};

const USAGE: &str = "usage: nmudiff <old-file> <new-file>\n\
\x20  Compares deb822 metadata (.dsc/.changes/debian/control style)\n\
\x20  field by field; file-list fields report added/removed/changed files.\n\
\x20  -h, --help  this help\n";

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        eprint!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if args.len() != 2 {
        eprint!("{USAGE}");
        return ExitCode::from(2);
    }
    let (old_path, new_path) = (&args[0], &args[1]);
    let old_text = match fs::read_to_string(old_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("nmudiff: cannot read {old_path}: {e}");
            return ExitCode::from(1);
        }
    };
    let new_text = match fs::read_to_string(new_path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("nmudiff: cannot read {new_path}: {e}");
            return ExitCode::from(1);
        }
    };
    let diffs = diff_control(&parse_deb822(&old_text), &parse_deb822(&new_text));
    print!("{}", render_diff(old_path, new_path, &diffs));
    ExitCode::SUCCESS
}
