//! Native application boundaries built on the verified kernel and retained domain.
pub use beans_kernel as kernel;
pub mod cli;
pub mod domain;
pub mod gitops;
pub mod markdown;
pub mod ops;
pub mod server;
mod upgrade;
pub mod vault;

/// Native command dispatch.
pub fn run() -> std::process::ExitCode {
    if std::env::args_os().len() == 1 {
        upgrade::check_for_updates();
        println!("{}", cli::command().render_long_help());
        return std::process::ExitCode::SUCCESS;
    }
    let matches = match cli::command().try_get_matches() {
        Ok(matches) => matches,
        Err(error) => {
            if error.kind() != clap::error::ErrorKind::DisplayHelp {
                upgrade::check_for_updates();
            }
            let code = error.exit_code() as u8;
            let _ = error.print();
            return std::process::ExitCode::from(code);
        }
    };
    let json = matches.get_flag("json");
    if !matches
        .subcommand_name()
        .is_some_and(cli::is_binary_identity)
    {
        upgrade::check_for_updates();
    }
    match cli::execute(matches) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            if let Some(receipt) = error.receipt() {
                if json {
                    println!(
                        "{}",
                        error.response().cloned().unwrap_or_else(
                            || serde_json::json!({"error":error.to_string(),"receipt":receipt})
                        )
                    );
                } else {
                    gitops::diagnostics::message(format!("bn: receipt {receipt}\n").into_bytes());
                }
            }
            gitops::diagnostics::warning(b"bn: ", &error);
            std::process::ExitCode::FAILURE
        }
    }
}
