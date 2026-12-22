mod arithmetic;
mod diagram;
mod generate;
mod model;
mod observe;
mod verify;

use anyhow::{Result, bail, ensure};
use std::{env, fs, path::Path};

fn main() -> Result<()> {
    let mut args = env::args().skip(1);
    let command = args.next().unwrap_or_default();
    let dir = args.next().unwrap_or_else(|| ".".into());
    ensure!(args.next().is_none(), "expected one project directory");
    let root = Path::new(&dir).canonicalize()?;
    let spec = root.join("architecture.c4");
    ensure!(
        spec.symlink_metadata()?.is_file(),
        "expected regular architecture.c4"
    );
    let model = crate::model::parse(&fs::read_to_string(spec)?)?;
    if command == "generate" {
        return crate::generate::write_missing(&root, &model);
    }
    let report = crate::verify::check(&root, &model)?;
    match command.as_str() {
        "view" => {
            let views = crate::diagram::render(&model, &report);
            print!("{views}");
        }
        "check" | "verify" => {
            for issue in &report.errors {
                eprintln!("{issue}");
            }
            for gap in &report.gaps {
                eprintln!("INCONCLUSIVE: {gap}");
            }
            ensure!(
                report.errors.is_empty(),
                "{} violations",
                report.errors.len()
            );
            ensure!(
                command != "verify" || report.gaps.is_empty(),
                "verification incomplete"
            );
            println!(
                "{command}: {} files, {} observed dependencies{}",
                report.present.len(),
                report.edges.len(),
                if report.gaps.is_empty() {
                    ""
                } else {
                    " (structural checks only)"
                }
            );
        }
        _ => bail!("usage: arch generate|check|verify|view [directory]"),
    }
    Ok(())
}
