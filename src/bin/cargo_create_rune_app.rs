#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    let argv = create_rune_app::normalize_argv(std::env::args().collect());
    match create_rune_app::run(&argv) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}
