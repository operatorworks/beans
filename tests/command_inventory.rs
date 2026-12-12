#[test]
fn cli_reference_matches_the_command_tree() {
    let reference = include_str!("../docs/cli.md");
    let (_, inventory) = reference.split_once("<!-- command-table -->\n").unwrap();
    let (table, _) = inventory.split_once("<!-- end-command-table -->").unwrap();
    assert_eq!(table, beans::cli::command_table());
}
