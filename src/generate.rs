use crate::model::Model;
use anyhow::{Result, ensure};
use std::{fs::File, io::Write, path::Path};

// A deliberately small, deterministic boundary contract: a pure integer pipeline.
pub fn source(model: &Model, id: &str) -> String {
    let lang = model.nodes[id].lang.as_str();
    let mut imports = String::new();
    if lang == "bend" {
        imports.push_str("import Base\n");
    }
    let mut expr = "x".to_owned();
    for (_, dep) in model.calls.iter().filter(|(from, _)| from == id) {
        expr = match lang {
            "javascript" | "typescript" => {
                imports.push_str(&format!(
                    "import {{ run as run_{dep} }} from './{dep}.js';\n"
                ));
                format!("run_{dep}({expr})")
            }
            "rust" => format!("crate::{dep}::run({expr})"),
            "bend" => {
                imports.push_str(&format!("import ./{dep}.bend as {dep}\n"));
                format!("{dep}.run({expr})")
            }
            "java" => format!("{dep}.run({expr})"),
            _ => unreachable!(),
        };
    }
    match lang {
        "javascript" => format!("{imports}export function run(x) {{ return {expr}; }}\n"),
        "typescript" => {
            format!("{imports}export function run(x: number): number {{ return {expr}; }}\n")
        }
        "java" => format!(
            "public final class {id} {{\n  public static int run(int x) {{ return {expr}; }}\n}}\n"
        ),
        "rust" => format!("pub fn run(x: u32) -> u32 {{\n    {expr}\n}}\n"),
        "bend" => format!("{imports}\ndef run(x: U32) -> U32:\n  {expr}\n"),
        _ => unreachable!(),
    }
}

pub fn write_missing(root: &Path, model: &Model) -> Result<()> {
    ensure!(
        model.remote.is_empty(),
        "remote bindings require a transport contract; not generated"
    );
    let mut pending = vec![];
    for (id, node) in &model.nodes {
        if node.reviewed.is_some() {
            continue;
        }
        let path = root.join(&node.path);
        let text = source(model, id);
        if path.try_exists()? {
            ensure!(
                path.symlink_metadata()?.is_file() && std::fs::read(&path)? == text.as_bytes(),
                "refusing to overwrite {}",
                node.path
            );
        } else {
            pending.push((path, text));
        }
    }
    for (path, text) in pending {
        File::create_new(path)?.write_all(text.as_bytes())?;
    }
    Ok(())
}
