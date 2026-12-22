use std::{fs, path::Path, process::Command};
use tempfile::tempdir;

fn run(root: &Path, command: &str, success: bool) -> String {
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
}

#[test]
fn boundaries() {
    for (lang, ext, dep, extra, effect) in [
        (
            "rust",
            "rs",
            "use crate::Other::run as other;",
            "fn another() {}",
            "fn log() { println!(\"ping\"); }",
        ),
        (
            "java",
            "java",
            "import Other;",
            "class Another {}",
            "class Log { void log() { System.out.println(1); } }",
        ),
        (
            "javascript",
            "js",
            "import './Other.js';",
            "function another() {}",
            "console.log(1);",
        ),
        (
            "typescript",
            "ts",
            "import './Other.js';",
            "function another() {}",
            "console.log(1);",
        ),
        (
            "bend",
            "bend",
            "import ./Other.bend as Other",
            "def another(x: U32) -> U32:\n  x",
            "def log() -> IO(Unit):\n  IO.print(\"ping\")",
        ),
    ] {
        let d = tempdir().unwrap();
        let root = d.path();
        fs::write(root.join("architecture.c4"),format!("specification {{ element {lang} relationship calls }}\nmodel {{ Entry = {lang} 'Entry' Leaf = {lang} 'Leaf' Other = {lang} 'Other' Entry -[calls]-> Leaf }}")).unwrap();
        assert!(run(root, "verify", false).contains("missing Entry"));
        run(root, "generate", true);
        run(root, "generate", true);
        run(root, "verify", true);
        let file = root.join(format!("Entry.{ext}"));
        let original = fs::read_to_string(&file).unwrap();
        let orphan = root.join(format!("Orphan.{ext}"));
        fs::write(&orphan, extra).unwrap();
        assert!(run(root, "verify", false).contains("undeclared file"));
        fs::remove_file(orphan).unwrap();
        for (change, line, diagnostic) in [
            (extra, 1, "implementation outside generated contract"),
            (
                effect,
                if lang == "bend" { 2 } else { 1 },
                "undeclared capability console",
            ),
            (dep, 1, "forbidden dependency Entry -> Other"),
        ] {
            fs::write(&file, format!("{change}\n{original}")).unwrap();
            let result = run(root, "verify", false);
            assert!(
                result.contains(&format!("Entry.{ext}:{line}: {diagnostic}")),
                "{result}"
            );
        }
        run(root, "generate", false);
        let diagram = run(root, "view", true);
        assert!(diagram.contains("FORBIDDEN") && diagram.contains("view diff"));
    }
}

#[test]
fn arithmetic_contracts() {
    for (lang, ext, call) in [
        ("rust", "rs", "crate::Leaf::run(x)"),
        ("javascript", "js", "run_Leaf(x)"),
        ("typescript", "ts", "run_Leaf(x)"),
        ("java", "java", "Leaf.run(x)"),
        ("bend", "bend", "Leaf.run(x)"),
    ] {
        let d = tempdir().unwrap();
        let root = d.path();
        let spec = format!(
            "specification {{ element {lang} relationship calls }}
            model {{
                Entry = {lang} 'Entry' {{ metadata {{ body 'arithmetic' }} }}
                Leaf = {lang} 'Leaf'
                Entry -[calls]-> Leaf
            }}"
        );
        fs::write(root.join("architecture.c4"), spec).unwrap();
        run(root, "generate", true);
        let path = root.join(format!("Entry.{ext}"));
        let generated = fs::read_to_string(&path).unwrap();
        let annotation = if lang == "bend" { ": U32" } else { "" };
        let edited = generated.replace(
            call,
            &format!("(({call} * 3 {annotation}) + 1 {annotation})"),
        );
        if lang == "bend" {
            fs::write(&path, generated.replace(call, &format!("({call} + 1)"))).unwrap();
            assert!(run(root, "verify", false).contains("require : U32"));
        }
        assert_ne!(edited, generated);
        fs::write(&path, &edited).unwrap();
        run(root, "verify", true);
        run(root, "generate", true);
        assert_eq!(fs::read_to_string(&path).unwrap(), edited);
        for change in [
            "x",
            "other(CALL)",
            "CALL; another()",
            "(CALL + 01)",
            "(CALL + x.foo)",
            "CALL /* hidden */",
            "CALL\nextra",
            "(CALL * 2) + 5",
        ] {
            let bad = generated.replace(call, &change.replace("CALL", call));
            fs::write(&path, bad).unwrap();
            let diagnostic = run(root, "verify", false);
            assert!(
                diagnostic.contains(&format!("Entry.{ext}:")),
                "{diagnostic}"
            );
            if change == "x" {
                assert!(diagnostic.contains("missing required call"));
            }
        }
    }
}

#[test]
fn remote_is_not_a_local_call() {
    let d = tempdir().unwrap();
    let spec = d.path().join("architecture.c4");
    let prefix = "specification { element rust element java relationship calls relationship remote } model { api = rust 'API' Db = java 'DB'";
    fs::write(&spec, format!("{prefix} }}")).unwrap();
    run(d.path(), "generate", true);
    for (kind, expected) in [("calls", "use remote"), ("remote", "INCONCLUSIVE")] {
        fs::write(&spec, format!("{prefix} api -[{kind}]-> Db }}")).unwrap();
        assert!(run(d.path(), "verify", false).contains(expected));
    }
}

#[test]
fn reviewed_code_is_not_proof() {
    use sha2::{Digest, Sha256};
    let d = tempdir().unwrap();
    let src = "fn run() {}\n";
    let hash = Sha256::digest(src);
    fs::write(d.path().join("architecture.c4"),format!("specification {{ element rust }} model {{ app = rust 'App' {{ metadata {{ functions 'run' reviewed '{hash:x}' }} }} }}")).unwrap();
    let path = d.path().join("app.rs");
    fs::write(&path, src).unwrap();
    run(d.path(), "check", true);
    assert!(run(d.path(), "verify", false).contains("INCONCLUSIVE"));
    fs::write(path, "fn run() {}\nfn shadow() {}\n").unwrap();
    let result = run(d.path(), "check", false);
    assert!(result.contains("reviewed bytes") && result.contains("duplicate function shadow"));
}
