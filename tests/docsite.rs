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
        let path = format!("{}/docs/demo/{id}.ts", env!("CARGO_MANIFEST_DIR"));
        assert_eq!(
            fs::read_to_string(path).unwrap(),
            decoded,
            "{id}: browser demo differs from guide"
        );
    }
    decoded
}

#[test]
fn documented_cli() {
    let dir = tempdir().unwrap();
    let help = Command::new(env!("CARGO_BIN_EXE_contortionist"))
        .current_dir(dir.path())
        .arg("--help")
        .output()
        .unwrap();
    assert!(help.status.success());
    let usage = String::from_utf8(help.stdout).unwrap();
    for page in [
        include_str!("../docs/guide.html"),
        include_str!("../docs/examples.html"),
        include_str!("../docs/how-it-works/index.html"),
    ] {
        assert!(!page.contains("cargo "));
        for command in ["generate", "check", "verify", "view"] {
            let invocation = format!("contortionist {command}");
            assert!(usage.contains(&invocation) && page.contains(&invocation));
        }
    }
}

#[test]
fn guide_walkthrough() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let run = |command: &str, success: bool| {
        let output = Command::new(env!("CARGO_BIN_EXE_contortionist"))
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
    for name in ["Checkout", "Cart", "Pricing"] {
        fs::write(root.join(format!("{name}.ts")), snippet(name)).unwrap();
    }
    assert!(run("verify", true).contains("3 files, 2 observed dependencies"));

    fs::write(root.join("Checkout.ts"), snippet("shortcut")).unwrap();
    let error = run("verify", false);
    assert!(error.contains("missing dependency Checkout -> Cart"));
    let views = run("view", true);
    assert!(views.contains("FORBIDDEN") && views.contains("MISSING"));
    assert!(
        error.contains("forbidden dependency Checkout -> Pricing"),
        "{error}"
    );
}
