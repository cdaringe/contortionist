use std::collections::BTreeSet;
use syn::visit::{self, Visit};

#[derive(Default)]
pub struct Facts {
    pub calls: BTreeSet<(usize, String)>,
    pub effects: BTreeSet<(usize, String)>,
    pub functions: BTreeSet<(usize, String)>,
}

impl<'ast> Visit<'ast> for Facts {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        if let Some(root) = path.segments.first()
            && root.ident == "reqwest"
        {
            self.effects
                .insert((root.ident.span().start().line, "network".into()));
        }
        let mut parts = path.segments.iter();
        if let Some(first) = parts.next()
            && first.ident == "crate"
            && let Some(second) = parts.next()
        {
            self.calls
                .insert((second.ident.span().start().line, second.ident.to_string()));
        }
        for segment in &path.segments {
            let effect = match segment.ident.to_string().as_str() {
                "fs" | "File" => "filesystem",
                "Command" => "process",
                "net" | "TcpStream" | "UdpSocket" => "network",
                "print" | "println" | "eprintln" | "eprint" => "console",
                _ => continue,
            };
            self.effects
                .insert((segment.ident.span().start().line, effect.into()));
        }
        visit::visit_path(self, path);
    }
    fn visit_signature(&mut self, signature: &'ast syn::Signature) {
        self.functions.insert((
            signature.ident.span().start().line,
            signature.ident.to_string(),
        ));
        visit::visit_signature(self, signature);
    }
    fn visit_use_path(&mut self, path: &'ast syn::UsePath) {
        if path.ident == "reqwest" {
            self.effects
                .insert((path.ident.span().start().line, "network".into()));
        }
        if path.ident == "crate"
            && let syn::UseTree::Path(next) = path.tree.as_ref()
        {
            self.calls
                .insert((next.ident.span().start().line, next.ident.to_string()));
        }
        visit::visit_use_path(self, path);
    }
}

// Extra diagnostics for noncanonical code, never the basis of a closed-world pass.
pub fn scan(lang: &str, text: &str, java_operations: &BTreeSet<&str>) -> Result<Facts, syn::Error> {
    let mut facts = Facts::default();
    if lang == "rust" {
        facts.visit_file(&syn::parse_file(text)?);
        return Ok(facts);
    }
    for (i, line) in text.lines().enumerate() {
        let n = i + 1;
        let s = line.trim();
        match lang {
            "typescript" if s.starts_with("import ") || s.contains("require(") => {
                if let Some(name) = s.split(['\'', '"']).nth(1) {
                    let name = name
                        .trim_start_matches("./")
                        .trim_end_matches(".js")
                        .trim_end_matches(".ts");
                    facts.calls.insert((n, name.to_owned()));
                }
            }
            "bend" if s.starts_with("import ") && s != "import Base" => {
                if let Some(name) = s.split_whitespace().nth(1) {
                    facts.calls.insert((
                        n,
                        name.trim_start_matches("./")
                            .trim_end_matches(".bend")
                            .to_owned(),
                    ));
                }
            }
            "java" => {
                for part in s.rsplit('(').skip(1) {
                    if let Some((receiver, operation)) = part.rsplit_once('.')
                        && java_operations.contains(operation)
                        && let Some(name) = receiver
                            .rsplit(|c: char| !c.is_alphanumeric() && c != '_')
                            .next()
                    {
                        facts.calls.insert((n, name.into()));
                    }
                }
                if let Some(name) = s.strip_prefix("import ") {
                    facts.calls.insert((n, name.trim_end_matches(';').into()));
                }
            }
            _ => {}
        }
        for (effect, patterns) in [
            (
                "network",
                &[
                    "fetch(",
                    "TcpStream",
                    "std::net",
                    "java.net",
                    "IO.udp",
                    "IO.http",
                ][..],
            ),
            (
                "filesystem",
                &["fs::", "File::", "node:fs", "java.nio.file", "IO.file"],
            ),
            (
                "process",
                &["Command::", "ProcessBuilder", "child_process", "IO.exec"],
            ),
            (
                "console",
                &[
                    "println!",
                    "print!",
                    "System.out",
                    "console.log",
                    "IO.print",
                ],
            ),
        ] {
            if patterns.iter().any(|p| s.contains(p)) {
                facts.effects.insert((n, effect.into()));
            }
        }
    }
    Ok(facts)
}
