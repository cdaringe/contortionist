use std::{fs, process::Command};
use tempfile::tempdir;

fn snippet(id: &str) -> String {
    let tag = format!("<code id=\"{id}\">");
    let (text, _) = include_str!("../docs/guide.html")
        .split_once(&tag)
        .and_then(|(_, rest)| rest.split_once("</code>"))
        .unwrap_or_else(|| panic!("missing or unclosed {tag}"));
    let decoded = text
        .replace("&gt;", ">")
        .replace("&lt;", "<")
        .replace("&amp;", "&");
    if id != "spec" {
        let path = format!("{}/docs/demo/{id}.js", env!("CARGO_MANIFEST_DIR"));
        assert_eq!(
            fs::read_to_string(path).unwrap(),
            decoded,
            "{id}: browser demo differs from guide"
        );
    }
    decoded
}

#[test]
fn guide_walkthrough() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let run = |command: &str, success: bool| {
        let output = Command::new(env!("CARGO_BIN_EXE_arch"))
            .arg(command)
            .arg(root)
            .output()
            .unwrap();
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(output.status.success(), success, "{command}: {text}");
        text
    };

    fs::write(root.join("architecture.c4"), snippet("spec")).unwrap();
    run("generate", true);
    for name in ["Checkout", "Basket", "Pricing"] {
        fs::write(root.join(format!("{name}.js")), snippet(name)).unwrap();
    }
    assert!(run("verify", true).contains("3 files, 2 observed dependencies"));

    fs::write(root.join("Checkout.js"), snippet("shortcut")).unwrap();
    let error = run("verify", false);
    assert!(error.contains("missing dependency Checkout -> Basket"));
    let views = run("view", true);
    assert!(views.contains("FORBIDDEN") && views.contains("MISSING"));
    assert!(
        error.contains("forbidden dependency Checkout -> Pricing"),
        "{error}"
    );
}
