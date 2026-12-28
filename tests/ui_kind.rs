#[path = "../build_support/ui_kind.rs"]
mod ui_kind;

#[test]
fn classifies_embedded_entry_urls() {
    let root = std::env::temp_dir().join(format!("beans-ui-{:016x}", getrandom::u64().unwrap()));
    for dir in ["assets", "cdn.example/assets"] {
        let dir = root.join(dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("app.js"), "export {}").unwrap();
    }
    assert_eq!(ui_kind::embedded_ui_kind(&root), "incomplete");
    std::fs::write(
        root.join("index.html"),
        include_bytes!("../ui/fixtures/placeholder.html"),
    )
    .unwrap();
    assert_eq!(ui_kind::embedded_ui_kind(&root), "placeholder");
    for (html, expected) in [
        (r#"<script src="./assets/app.js"></script>"#, "full"),
        (
            r#"<script src="/assets/app.js"></script><link rel="preconnect" href="https://cdn.example">"#,
            "full",
        ),
        (
            r#"<script src="/assets/app.js"></script><img src="/assets/missing.png">"#,
            "incomplete",
        ),
        (r#"<SCRIPT SRC="/assets/app.js"></SCRIPT>"#, "full"),
        (r#"<script src="/assets/app.js?v=1"></script>"#, "full"),
        (
            r#"<script src="//cdn.example/assets/app.js"></script>"#,
            "incomplete",
        ),
        (
            r#"<script src="/assets/app.js"></script><link rel="stylesheet" href = "/assets/missing.css">"#,
            "incomplete",
        ),
        (
            r#"<!-- <script src="/assets/app.js"></script> -->"#,
            "incomplete",
        ),
    ] {
        std::fs::write(root.join("index.html"), html).unwrap();
        assert_eq!(ui_kind::embedded_ui_kind(&root), expected, "{html}");
    }
    std::fs::write(
        root.join("index.html"),
        r#"<script src="/assets/app.js"></script>"#,
    )
    .unwrap();
    std::fs::write(root.join("assets/app.js"), "").unwrap();
    assert_eq!(ui_kind::embedded_ui_kind(&root), "incomplete");
    std::fs::remove_dir_all(root).unwrap();
}
