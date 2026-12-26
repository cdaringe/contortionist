use crate::model::Model;
use crate::verify::Report;
use std::fmt::Write;

fn label(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || "_./- ".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect()
}

pub fn render(model: &Model, r: &Report) -> String {
    let mut out = String::from(
        "specification {\n color orange #e87500\n element graph\n element component\n}\nmodel {\n",
    );
    for mode in ["desired", "observed", "diff"] {
        writeln!(out, "  {mode}Graph = graph '{mode}' {{").unwrap();
        for (i, (id, node)) in model.nodes.iter().enumerate() {
            let present = r.present.contains(id);
            if mode == "observed" && !present {
                continue;
            }
            let (status, color) = if mode == "desired" {
                ("", "primary")
            } else if !present {
                ("missing: ", "muted")
            } else if r.invalid.contains(id) {
                ("violation: ", "red")
            } else if node.reviewed.is_some() {
                ("reviewed only: ", "amber")
            } else {
                ("", "green")
            };
            let name = match &node.system {
                Some(system) => format!("{system}/{id}"),
                None => id.clone(),
            };
            writeln!(out,"    n{i} = component '{status}{name}' {{ technology '{}' style {{ color {color} }} }}",node.lang).unwrap();
        }
        if mode != "desired" {
            for (i, path) in r.extras.iter().enumerate() {
                writeln!(
                    out,
                    "    x{i} = component 'extra: {}' {{ style {{ color red }} }}",
                    label(path)
                )
                .unwrap();
            }
        }
        let index = |name: &str| model.nodes.keys().position(|k| k == name);
        for (i, edge) in model.calls.union(&r.edges).enumerate() {
            let actual = r.edges.contains(edge);
            let desired = model.calls.contains(edge);
            if (mode == "desired" && !desired) || (mode == "observed" && !actual) {
                continue;
            }
            let (a, b) = edge;
            let source = index(a).unwrap();
            let dest = if let Some(j) = index(b)
                && (mode != "observed" || r.present.contains(b))
            {
                format!("n{j}")
            } else {
                writeln!(
                    out,
                    "    u{i} = component 'unresolved: {}' {{ style {{ color red }} }}",
                    label(b)
                )
                .unwrap();
                format!("u{i}")
            };
            let (title, style) = if !desired {
                ("FORBIDDEN", " { style { color red } }")
            } else if !actual && mode == "diff" {
                ("MISSING", " { style { color orange } }")
            } else if model.nodes[b].operation != "run"
                && (mode == "desired" || !r.invalid.contains(a))
            {
                (model.nodes[b].operation.as_str(), "")
            } else {
                ("calls", "")
            };
            writeln!(out, "    n{source} -> {dest} '{title}'{style}").unwrap();
        }
        if mode != "observed" {
            for (a, b) in &model.remote {
                writeln!(
                    out,
                    "    n{} -> n{} 'remote{}'",
                    index(a).unwrap(),
                    index(b).unwrap(),
                    if mode == "diff" { ": unverified" } else { "" }
                )
                .unwrap();
            }
        }
        out.push_str("  }\n");
    }
    out.push_str("}\nviews {\n");
    for mode in ["desired", "observed", "diff"] {
        writeln!(out, "  view {mode} of {mode}Graph {{ include * }}").unwrap();
    }
    out.push_str("}\n");
    out
}
