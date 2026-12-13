#[test]
fn cli_reference_matches_the_command_tree() {
    let reference = include_str!("../docs/cli.md");
    let (_, inventory) = reference.split_once("<!-- command-table -->\n").unwrap();
    let (table, _) = inventory.split_once("<!-- end-command-table -->").unwrap();
    assert_eq!(table, beans::cli::command_table());
}

#[test]
fn build_reference_matches_the_committed_placeholder() {
    let Ok(output) = std::process::Command::new("git")
        .args(["show", "HEAD:ui/dist/index.html"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
    else {
        return;
    };
    if output.status.success() {
        assert_eq!(
            output.stdout,
            include_bytes!("../ui/fixtures/placeholder.html")
        );
    }
}
