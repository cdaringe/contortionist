use crate::model::Model;
use anyhow::{Result, ensure};
use std::{collections::BTreeSet, fs::File, io::Write, path::Path};

pub struct Boundary {
    prefix: String,
    suffix: &'static str,
    callees: Vec<String>,
    editable: bool,
    bend: bool,
}

impl Boundary {
    pub fn source(&self) -> String {
        let expr = self
            .callees
            .iter()
            .fold("x".to_owned(), |expr, name| format!("{name}({expr})"));
        format!("{}{expr}{}", self.prefix, self.suffix)
    }

    pub fn validate(&self, text: &str) -> Result<()> {
        if self.editable
            && let Some(body) = text
                .strip_prefix(&self.prefix)
                .and_then(|tail| tail.strip_suffix(self.suffix))
        {
            let line = self.prefix.lines().count();
            let required = self.callees.iter().cloned().collect();
            return crate::arithmetic::validate(body, &required, self.bend)
                .map_err(|e| anyhow::anyhow!("{line}: {e}"));
        }
        let expected = self.source();
        if expected != text {
            let line = expected
                .bytes()
                .zip(text.bytes())
                .take_while(|(a, b)| a == b)
                .filter(|(a, _)| *a == b'\n')
                .count()
                + 1;
            anyhow::bail!("{line}: implementation outside generated contract");
        }
        Ok(())
    }
}

pub fn boundary(model: &Model, id: &str) -> Boundary {
    let node = &model.nodes[id];
    let lang = node.lang.as_str();
    let operation = &node.operation;
    let mut imports = String::new();
    let mut bindings = BTreeSet::from([operation.clone(), "x".to_owned()]);
    // Preserve component ID order even when operation names differ.
    let mut callees = Vec::new();
    if lang == "bend" {
        imports.push_str("import Base\n");
    }
    for (_, dep) in model.calls.iter().filter(|(from, _)| from == id) {
        let target = &model.nodes[dep].operation;
        let name = match lang {
            "typescript" => {
                // Retain the exact import contract for existing run-based modules.
                let legacy = target == "run";
                let mut local = if legacy {
                    format!("run_{dep}")
                } else {
                    dep.clone()
                };
                while !bindings.insert(local.clone()) {
                    local.insert(0, '_');
                }
                if legacy {
                    imports.push_str(&format!("import {{ run as {local} }} from './{dep}.js';\n"));
                    local
                } else {
                    imports.push_str(&format!("import * as {local} from './{dep}.ts';\n"));
                    format!("{local}.{target}")
                }
            }
            "rust" => format!("crate::{dep}::{target}"),
            "bend" => {
                imports.push_str(&format!("import ./{dep}.bend as {dep}\n"));
                format!("{dep}.{target}")
            }
            "java" => format!("{dep}.{target}"),
            _ => unreachable!(),
        };
        callees.push(name);
    }
    let (prefix, suffix) = match lang {
        "typescript" => {
            let header = format!("{imports}export function {operation}(x: number): number {{");
            if operation == "run" {
                (format!("{header} return "), "; }\n")
            } else {
                (format!("{header}\n  return "), ";\n}\n")
            }
        }
        "java" => (
            format!(
                "public final class {id} {{\n  public static int {operation}(int x) {{ return "
            ),
            "; }\n}\n",
        ),
        "rust" => (
            format!("pub fn {operation}(x: u32) -> u32 {{\n    "),
            "\n}\n",
        ),
        "bend" => (
            format!("{imports}\ndef {operation}(x: U32) -> U32:\n  "),
            "\n",
        ),
        _ => unreachable!(),
    };
    Boundary {
        prefix,
        suffix,
        callees,
        editable: node.arithmetic,
        bend: lang == "bend",
    }
}

pub fn write_missing(root: &Path, model: &Model, local_only: bool) -> Result<()> {
    ensure!(
        local_only || model.remote.is_empty(),
        "remote bindings require a transport contract; use generate --local-only to skip them"
    );
    let mut pending = vec![];
    for (id, node) in &model.nodes {
        if node.reviewed.is_some() {
            continue;
        }
        let path = root.join(&node.path);
        let contract = boundary(model, id);
        if path.try_exists()? {
            ensure!(
                path.symlink_metadata()?.is_file()
                    && contract.validate(&std::fs::read_to_string(&path)?).is_ok(),
                "refusing to overwrite {}",
                node.path
            );
        } else {
            pending.push((path, contract.source()));
        }
    }
    for (path, text) in pending {
        File::create_new(path)?.write_all(text.as_bytes())?;
    }
    Ok(())
}
