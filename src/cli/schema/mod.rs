mod channels;
mod content;
mod handoffs;
mod issues;
mod plans;
mod prompts;
mod requests;

pub(super) fn commands() -> Vec<clap::Command> {
    let mut commands = vec![
        clap::Command::new("serve")
            .about("Serve the board on loopback. Open the private launch URL printed to a terminal. API clients send X-Bn-Token and application/json for writes. Restarting rotates the token.")
            .arg(
                clap::Arg::new("host")
                    .long("host")
                    .default_value("127.0.0.1"),
            )
            .arg(clap::Arg::new("launch-url-file").long("launch-url-file").value_name("PATH").value_parser(clap::value_parser!(std::path::PathBuf)).help("Create a private launch URL file in a caller-owned mode-0700 directory outside the hub (required for redirected stderr)"))
            .arg(clap::Arg::new("port").long("port").default_value("3000")),
    ];
    commands.extend(channels::commands());
    commands.extend(issues::commands());
    commands.extend(requests::commands());
    commands.extend(handoffs::commands());
    commands.extend(plans::commands());
    commands.extend(prompts::commands());
    commands.extend(content::commands());
    commands
}
