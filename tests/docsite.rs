use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command};
use tempfile::tempdir;

const GUIDE: &str = include_str!("../docs/guide.html");
const HOW: &str = include_str!("../docs/how-it-works/index.html");
const RUST: &str = include_str!("../docs/tutorials/rust.html");
const CLIENT: &str = include_str!("../docs/how-to/api-client.html");
const CLI: &str = include_str!("../docs/reference/cli.html");

fn snippet(page: &str, id: &str) -> String {
    let tag = format!("<code id=\"{id}\">");
    let (text, _) = page
        .split_once(&tag)
        .and_then(|(_, rest)| rest.split_once("</code>"))
        .unwrap_or_else(|| panic!("missing or unclosed {tag}"));
    text.replace("&gt;", ">")
        .replace("&lt;", "<")
        .replace("&amp;", "&")
}

fn run(root: &Path, command: &str, success: bool) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_contortionist"))
        .current_dir(root)
        .arg(command)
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
fn documented_cli() {
    let dir = tempdir().unwrap();
    let usage = run(dir.path(), "--help", true);
    for page in [GUIDE, RUST, CLIENT, CLI, HOW] {
        assert!(!page.contains("cargo "));
    }
    for invocation in usage
        .lines()
        .map(str::trim)
        .filter(|line| line.starts_with("contortionist "))
    {
        assert!(
            CLI.contains(invocation),
            "missing CLI reference: {invocation}"
        );
    }
}

#[test]
fn guide_walkthrough() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let spec = snippet(GUIDE, "spec");
    for call in snippet(HOW, "calls").lines() {
        assert!(spec.lines().any(|line| line.trim() == call));
    }
    fs::write(root.join("architecture.c4"), spec).unwrap();
    run(root, "generate", true);
    let checkout = root.join("Checkout.ts");
    assert_eq!(
        fs::read_to_string(&checkout).unwrap(),
        snippet(GUIDE, "generated-checkout")
    );
    for name in ["Checkout", "Cart", "Pricing", "shortcut"] {
        let file = format!("{}/docs/demo/{name}.ts", env!("CARGO_MANIFEST_DIR"));
        let source = snippet(GUIDE, name);
        assert_eq!(
            fs::read_to_string(file).unwrap(),
            source,
            "{name} differs from guide"
        );
        if name != "shortcut" {
            let path = root.join(format!("{name}.ts"));
            let generated = fs::read_to_string(&path).unwrap();
            let edited = match name {
                "Pricing" => generated.replace("return x;", &snippet(GUIDE, "unit-price")),
                "Checkout" => {
                    generated.replace("return Cart.subtotal(x);", &snippet(GUIDE, "shipping"))
                }
                _ => generated,
            };
            assert_eq!(edited, source);
            fs::write(path, edited).unwrap();
        }
    }
    assert!(run(root, "verify", true).contains("3 files, 2 observed dependencies"));
    let copy = root.join("OtherCheckout.ts");
    fs::copy(&checkout, &copy).unwrap();
    assert!(run(root, "verify", false).contains("OtherCheckout.ts: undeclared file"));
    fs::remove_file(copy).unwrap();
    let original = snippet(GUIDE, "Checkout");
    fs::write(&checkout, original.replace("+ 5", "+ 7")).unwrap();
    run(root, "verify", true);
    let replace_return = |id| {
        let source = original.replace(&snippet(GUIDE, "shipping"), &snippet(GUIDE, id));
        assert_ne!(source, original);
        fs::write(&checkout, source).unwrap();
    };
    replace_return("missing-call");
    assert!(
        run(root, "verify", false).contains("Checkout.ts:3: missing required call Cart.subtotal")
    );
    fs::write(&checkout, snippet(GUIDE, "shortcut")).unwrap();
    let error = run(root, "verify", false);
    assert!(error.contains("missing dependency Checkout -> Cart"));
    assert!(
        error.contains("forbidden dependency Checkout -> Pricing"),
        "{error}"
    );
    let views = run(root, "view", true);
    assert!(views.contains("color orange #e87500"));
    let forbidden = "'FORBIDDEN' { style { color red } }";
    let missing = "'MISSING' { style { color orange } }";
    assert_eq!(views.matches(forbidden).count(), 2); // observed and diff
    assert_eq!(views.matches(missing).count(), 1); // diff only

    fs::write(&checkout, &original).unwrap();
    let model = snippet(GUIDE, "spec").replace(
        "metadata { operation 'subtotal' }",
        &snippet(GUIDE, "discount-rule"),
    );
    fs::write(root.join("architecture.c4"), model).unwrap();
    let cart =
        snippet(GUIDE, "Cart").replace("return Pricing.cost(x);", &snippet(GUIDE, "discount"));
    fs::write(root.join("Cart.ts"), cart).unwrap();
    run(root, "verify", true);
    // A required call can still have no effect on the discounted total.
    replace_return("ignored-result");
    run(root, "verify", true);
}

#[test]
fn rust_checkout() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    fs::write(
        root.join("architecture.c4"),
        include_str!("../examples/intra-rust.c4.example"),
    )
    .unwrap();
    run(root, "generate", true);
    let checkout = root.join("checkout.rs");
    assert_eq!(
        fs::read_to_string(&checkout).unwrap(),
        snippet(RUST, "generated-rust")
    );
    let pricing = root.join("pricing.rs");
    let cost = fs::read_to_string(&pricing)
        .unwrap()
        .replace("    x\n", "    (x * 12)\n");
    fs::write(pricing, cost).unwrap();
    let source = snippet(RUST, "rust-checkout");
    fs::write(&checkout, &source).unwrap();
    run(root, "verify", true);
    fs::write(checkout, source.replace("cart::subtotal", "pricing::cost")).unwrap();
    assert!(
        run(root, "verify", false)
            .contains("checkout.rs:2: forbidden dependency checkout -> pricing")
    );
}

#[test]
fn rust_api_client() {
    let dir = tempdir().unwrap();
    let root = dir.path();
    let model = include_str!("../examples/api-client/architecture.c4.example");
    let approved = include_str!("../examples/api-client/orders.rs");
    assert_eq!(approved, snippet(CLIENT, "approved-orders"));
    let spec = root.join("architecture.c4");
    let orders = root.join("orders.rs");
    fs::write(&spec, model).unwrap();
    fs::write(
        root.join("api_client.rs"),
        include_str!("../examples/api-client/api_client.rs"),
    )
    .unwrap();
    fs::write(&orders, approved).unwrap();
    run(root, "check", true);
    assert!(run(root, "verify", false).contains("INCONCLUSIVE"));
    fs::write(&orders, snippet(CLIENT, "direct-orders")).unwrap();
    let error = run(root, "check", false);
    assert!(error.contains("orders.rs:3: undeclared capability network"));
    assert!(error.contains("missing dependency orders -> api_client"));

    // Keep the required call and pin the changed bytes: network alone must fail.
    for extra in [
        "use reqwest::blocking::get;",
        "let _ = reqwest::blocking::Client::new();",
    ] {
        let changed = approved.replace("    crate::", &format!("    {extra}\n    crate::"));
        fs::write(&orders, &changed).unwrap();
        fs::write(
            &spec,
            model.replace(
                &format!("{:x}", Sha256::digest(approved)),
                &format!("{:x}", Sha256::digest(changed)),
            ),
        )
        .unwrap();
        let error = run(root, "check", false);
        assert!(
            error.contains("orders.rs:2: undeclared capability network"),
            "{error}"
        );
        assert!(
            !error.contains("missing dependency") && !error.contains("differs from reviewed bytes")
        );
    }
}
