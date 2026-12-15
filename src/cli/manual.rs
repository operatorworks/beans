//! A portable roff manual generated from the actual Clap command tree.
fn commands() -> Vec<(String, clap::Command)> {
    fn visit(command: &clap::Command, prefix: &str, commands: &mut Vec<(String, clap::Command)>) {
        for child in command
            .get_subcommands()
            .filter(|child| !child.is_hide_set())
        {
            let path = format!("{prefix} {}", child.get_name());
            commands.push((path.clone(), child.clone()));
            if child.get_name() != "help" {
                visit(child, &path, commands);
            }
        }
    }
    let mut root = super::command();
    root.build();
    let mut commands = vec![("bn".to_string(), root.clone())];
    visit(&root, "bn", &mut commands);
    commands.sort_by(|a, b| a.0.cmp(&b.0));
    commands
}

pub(super) fn paths() -> Vec<String> {
    commands()
        .into_iter()
        .filter(|(_, cmd)| !cmd.is_subcommand_required_set())
        .map(|(path, _)| path)
        .collect()
}

pub fn command_table() -> String {
    let mut out = String::from("| Command | Arguments | Local flags |\n| --- | --- | --- |\n");
    for (path, command) in commands() {
        let mut operands = Vec::new();
        let mut flags = Vec::new();
        for arg in command
            .get_arguments()
            .filter(|arg| !arg.is_hide_set() && !arg.is_global_set())
        {
            if arg.get_id() == "help" {
                continue;
            }
            let mut label = format!("`{}`", arg.to_string().replace('|', "\\|"));
            if arg.get_long().is_some()
                && let Some(short) = arg.get_short()
            {
                label = format!("`-{short}`, {label}");
            }
            if !arg.get_default_values().is_empty() {
                let values = arg
                    .get_default_values()
                    .iter()
                    .map(|v| v.to_string_lossy())
                    .collect::<Vec<_>>()
                    .join(", ");
                label.push_str(&format!(" (default `{values}`)"));
            }
            if arg.is_required_set() && !arg.is_positional() {
                label.push_str(" (required)");
            }
            if arg.is_positional() {
                operands.push(label);
            } else {
                flags.push(label);
            }
        }
        if command.has_subcommands() && command.get_name() != "help" {
            operands.push(
                if command.is_subcommand_required_set() {
                    "`<COMMAND>`"
                } else {
                    "`[COMMAND]`"
                }
                .into(),
            );
        }
        if command.get_name() == "help" {
            operands.push("`[COMMAND]...`".into());
        }
        flags.sort();
        out.push_str(&format!(
            "| `{path}` | {} | {} |\n",
            operands.join(", "),
            flags.join(", ")
        ));
    }
    out
}

pub(super) fn render() -> String {
    let mut root = super::command();
    root.build();
    let mut out = format!(
        ".TH BN 1 \"\" \"Beans {}\"\n.SH NAME\nbn \\- git-backed issues and wiki\n.SH SYNOPSIS\n.nf\n{}\n.fi\n.SH COMMANDS\n",
        env!("CARGO_PKG_VERSION"),
        escape(&root.render_usage().to_string())
    );
    fn walk(command: &clap::Command, path: &str, out: &mut String) {
        for child in command.get_subcommands() {
            let path = format!("{path} {}", child.get_name());
            out.push_str(&format!(
                ".SS {}\n{}\n",
                escape(&path),
                escape(
                    &child
                        .get_about()
                        .map(ToString::to_string)
                        .unwrap_or_default()
                )
            ));
            let mut copy = child.clone();
            out.push_str(&format!(
                ".nf\n{}\n.fi\n",
                escape(&copy.render_long_help().to_string())
            ));
            walk(child, &path, out);
        }
    }
    walk(&root, "bn", &mut out);
    out
}
fn escape(s: &str) -> String {
    s.replace('\\', "\\e")
        .replace('-', "\\-")
        .lines()
        .map(|line| {
            if line.starts_with(['.', '\'']) {
                format!("\\&{line}")
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
