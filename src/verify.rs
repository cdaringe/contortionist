use crate::model::{Edges, Model};
use anyhow::{Context, Result};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::Path};

#[derive(Default)]
pub struct Report {
    pub errors: Vec<String>,
    pub gaps: Vec<String>,
    pub present: BTreeSet<String>,
    pub invalid: BTreeSet<String>,
    pub extras: BTreeSet<String>,
    pub edges: Edges,
}

fn inventory(
    root: &Path,
    dir: &Path,
    files: &mut BTreeSet<String>,
    errors: &mut Vec<String>,
) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = path
            .strip_prefix(root)?
            .to_str()
            .context("non-UTF8 path")?
            .replace(std::path::MAIN_SEPARATOR, "/");
        let ty = entry.file_type()?;
        if ty.is_dir() {
            if name != ".git" {
                inventory(root, &path, files, errors)?;
            }
        } else if !ty.is_file() {
            errors.push(format!("{name}: links and special files unsupported"));
        } else if name != "architecture.c4" {
            files.insert(name);
        }
    }
    Ok(())
}

pub fn check(root: &Path, model: &Model) -> Result<Report> {
    let mut r = Report::default();
    inventory(root, root, &mut r.extras, &mut r.errors)?;
    for (id, node) in &model.nodes {
        let path = &node.path;
        if !r.extras.remove(path) {
            r.errors.push(format!("{path}: missing {id}"));
            continue;
        }
        r.present.insert(id.clone());
        let bytes = fs::read(root.join(path))?;
        let before = r.errors.len();
        if let Some(hash) = &node.reviewed {
            if &format!("{:x}", Sha256::digest(&bytes)) != hash {
                r.errors
                    .push(format!("{path}: differs from reviewed bytes"));
            }
            r.gaps.push(format!(
                "{path}: byte approval does not prove capability or dependency coverage"
            ));
        } else {
            let expected = crate::generate::source(model, id);
            if expected.as_bytes() != bytes {
                let n = expected
                    .bytes()
                    .zip(&bytes)
                    .take_while(|(a, b)| a == *b)
                    .filter(|(a, _)| *a == b'\n')
                    .count()
                    + 1;
                r.errors.push(format!(
                    "{path}:{n}: implementation outside generated contract"
                ));
            }
        }
        if node.lang != "asset" {
            let text = std::str::from_utf8(&bytes).with_context(|| path.clone())?;
            match crate::observe::scan(&node.lang, text) {
                Err(e) => r.errors.push(format!("{path}: {e}")),
                Ok(facts) => {
                    if node.lang == "rust" && node.reviewed.is_some() {
                        let mut expected = node.functions.clone();
                        for (line, name) in facts.functions {
                            if !expected.remove(&name) {
                                r.errors.push(format!(
                                    "{path}:{line}: undeclared or duplicate function {name}"
                                ));
                            }
                        }
                        for name in expected {
                            r.errors.push(format!("{path}: missing function {name}"));
                        }
                    }
                    for (line, target) in facts.calls {
                        let edge = (id.clone(), target.clone());
                        if !model.calls.contains(&edge) {
                            r.errors.push(format!(
                                "{path}:{line}: forbidden dependency {id} -> {target}"
                            ));
                        }
                        r.edges.insert(edge);
                    }
                    for (line, effect) in facts.effects {
                        if !node.allows.contains(&effect) {
                            r.errors
                                .push(format!("{path}:{line}: undeclared capability {effect}"));
                        }
                    }
                }
            }
        }
        if before != r.errors.len() {
            r.invalid.insert(id.clone());
        }
    }
    for path in &r.extras {
        r.errors.push(format!("{path}: undeclared file"));
    }
    for (a, b) in model.calls.difference(&r.edges) {
        r.errors.push(format!("missing dependency {a} -> {b}"));
        r.invalid.insert(a.clone());
    }
    for (a, b) in &model.remote {
        r.gaps.push(format!(
            "{a} -> {b}: remote communication requires transport evidence"
        ));
    }
    Ok(r)
}
