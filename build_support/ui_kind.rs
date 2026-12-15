use scraper::{Html, Selector};
use std::{fs, path::Path};

pub fn embedded_ui_kind(root: &Path) -> &'static str {
    let Ok(index) = fs::read(root.join("index.html")) else {
        return "incomplete";
    };
    if index == include_bytes!("../ui/fixtures/placeholder.html") {
        return "placeholder";
    }
    let Ok(html) = std::str::from_utf8(&index) else {
        return "incomplete";
    };
    let document = Html::parse_document(html);
    let entries = Selector::parse("script[src], img[src], link[href]").unwrap();
    let mut script = false;
    for element in document.select(&entries) {
        let is_script = element.value().name() == "script";
        let attribute = if element.value().name() == "link" {
            let rel = element.attr("rel").unwrap_or_default();
            if !rel.split_ascii_whitespace().any(|token| {
                ["stylesheet", "modulepreload", "preload", "icon"]
                    .iter()
                    .any(|kind| token.eq_ignore_ascii_case(kind))
            }) {
                continue;
            }
            "href"
        } else {
            "src"
        };
        let url = element.attr(attribute).unwrap().trim();
        let path = url.split(['?', '#']).next().unwrap();
        let path = path
            .strip_prefix('/')
            .or_else(|| path.strip_prefix("./"))
            .unwrap_or(path);
        if path.contains([':', '\\'])
            || path.split('/').any(|part| matches!(part, "" | "." | ".."))
            || !fs::metadata(root.join(path)).is_ok_and(|asset| asset.is_file() && asset.len() > 0)
        {
            return "incomplete";
        }
        script |= is_script;
    }
    if script { "full" } else { "incomplete" }
}
