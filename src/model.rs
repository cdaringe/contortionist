use anyhow::{Context, Result, bail, ensure};
use likec4_syntax::ast::{AstNode, ElementProperty, Root};
use std::collections::{BTreeMap, BTreeSet};

pub type Edges = BTreeSet<(String, String)>;
#[derive(Default)]
pub struct Model {
    pub nodes: BTreeMap<String, Node>,
    pub calls: Edges,
    pub remote: Edges,
}
pub struct Node {
    pub system: Option<String>,
    pub lang: String,
    pub operation: String,
    pub path: String,
    pub reviewed: Option<String>,
    pub allows: BTreeSet<String>,
    pub functions: BTreeSet<String>,
    pub arithmetic: bool,
}

fn valid_id(id: &str) -> bool {
    id.starts_with(|c: char| c.is_ascii_alphabetic())
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

pub fn parse(text: &str) -> Result<Model> {
    let parsed = likec4_syntax::parse(text);
    ensure!(parsed.ok(), "LikeC4: {:?}", parsed.errors());
    let root = Root::cast(parsed.syntax()).context("missing LikeC4 root")?;
    ensure!(
        root.models().count() == 1
            && root.specifications().count() == 1
            && root.imports().count() == 0
            && root.deployments().count() == 0,
        "expected a single local specification and model"
    );
    let spec = root.specifications().next().unwrap();
    let kinds: BTreeSet<_> = spec.element_kinds().filter_map(|k| k.name()).collect();
    let rels: BTreeSet<_> = spec.relationship_kinds().filter_map(|k| k.name()).collect();
    let body = root.models().next().unwrap();
    ensure!(
        body.extend_elements().count() + body.extend_relations().count() == 0,
        "extensions unsupported"
    );
    let mut model = Model::default();
    let mut paths = BTreeSet::new();
    for el in body.elements() {
        let id = el.name().context("missing component id")?;
        ensure!(valid_id(&id), "invalid id {id}");
        let lang = el.kind_token().context("missing kind")?.to_string();
        ensure!(kinds.contains(&lang), "undeclared kind {lang}");
        let ext = match lang.as_str() {
            "rust" => "rs",
            "java" => "java",
            "typescript" => "ts",
            "bend" => "bend",
            "asset" => "",
            _ => bail!("unsupported kind {lang}"),
        };
        let mut meta = BTreeMap::new();
        if let Some(b) = el.body() {
            ensure!(
                b.statements().count() == 0,
                "nested models unsupported: {id}"
            );
            for p in b.properties() {
                if let ElementProperty::MetadataProperty(m) = p {
                    for attr in m.body().context("missing metadata")?.attributes() {
                        let key = attr.key_token().context("missing key")?.to_string();
                        let value = attr
                            .value_token()
                            .context("expected scalar metadata")?
                            .to_string();
                        ensure!(
                            meta.insert(key.clone(), value.trim_matches(['\'', '"']).to_owned())
                                .is_none(),
                            "duplicate {key}"
                        );
                    }
                }
            }
        }
        let system = meta.remove("system");
        if let Some(name) = &system {
            ensure!(valid_id(name), "{id}: invalid system id {name}");
        }
        let reviewed = meta.remove("reviewed");
        let operation = match meta.remove("operation") {
            None => "run".to_owned(),
            Some(name) => {
                ensure!(
                    reviewed.is_none(),
                    "{id}: operation requires a generated module"
                );
                ensure!(valid_id(&name), "{id}: invalid operation name {name}");
                name
            }
        };
        let arithmetic = match meta.remove("body").as_deref() {
            None => false,
            Some("arithmetic") if reviewed.is_none() => true,
            _ => bail!("{id}: only body 'arithmetic' on generated boundaries is supported"),
        };
        let path = meta.remove("path").unwrap_or_else(|| format!("{id}.{ext}"));
        let allows = meta
            .remove("allows")
            .unwrap_or_default()
            .split_whitespace()
            .map(String::from)
            .collect::<BTreeSet<_>>();
        let functions = meta
            .remove("functions")
            .unwrap_or_default()
            .split_whitespace()
            .map(String::from)
            .collect::<BTreeSet<_>>();
        ensure!(
            functions.is_empty() || (lang == "rust" && reviewed.is_some()),
            "functions applies only to reviewed Rust"
        );
        ensure!(
            allows
                .iter()
                .all(|a| matches!(a.as_str(), "console" | "network" | "filesystem" | "process")),
            "unknown capability on {id}"
        );
        ensure!(meta.is_empty(), "unknown metadata on {id}: {meta:?}");
        ensure!(
            path.split('/')
                .all(|s| !matches!(s, "" | "." | ".." | ".git") && !s.contains(['\\', ':']))
                && path != "architecture.c4"
                && paths.insert(path.to_lowercase()),
            "invalid or duplicate path {path}"
        );
        if let Some(hash) = &reviewed {
            ensure!(
                hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit()),
                "invalid reviewed SHA-256 for {id}"
            );
        } else {
            ensure!(
                lang != "asset" && path == format!("{id}.{ext}") && allows.is_empty(),
                "{id}: custom paths, assets and capabilities require reviewed bytes"
            );
        }
        ensure!(
            model
                .nodes
                .insert(
                    id.clone(),
                    Node {
                        system,
                        lang,
                        operation,
                        path,
                        reviewed,
                        allows,
                        functions,
                        arithmetic
                    }
                )
                .is_none(),
            "duplicate id {id}"
        );
    }
    ensure!(!model.nodes.is_empty(), "empty model");
    if model.nodes.values().any(|node| node.system.is_some()) {
        for (id, node) in &model.nodes {
            ensure!(
                node.lang == "asset" || node.system.is_some(),
                "{id}: specify system on every source component or none"
            );
        }
    }
    for r in body.relations() {
        let a = r.source().context("missing source")?.text();
        let b = r.target().context("missing target")?.text();
        let kind = r
            .kind_ref()
            .context("use -[calls]-> or -[remote]->")?
            .to_string();
        ensure!(
            rels.contains(&kind) && !r.is_bidirectional(),
            "undeclared or unsupported relationship {kind}"
        );
        let from = model.nodes.get(&a).context("unknown source")?;
        let to = model.nodes.get(&b).context("unknown target")?;
        let edges = match kind.as_str() {
            "calls" => {
                ensure!(
                    from.system == to.system,
                    "{a} -> {b}: use remote across systems"
                );
                ensure!(
                    from.lang == to.lang && from.lang != "asset",
                    "{a} -> {b}: use remote for service boundaries"
                );
                ensure!(
                    from.reviewed.is_some() || to.reviewed.is_none(),
                    "generated code cannot assume custom API for {b}"
                );
                &mut model.calls
            }
            "remote" => &mut model.remote,
            _ => bail!("unknown relationship {kind}"),
        };
        ensure!(a != b && edges.insert((a, b)), "self or duplicate edge");
    }
    for (id, node) in &model.nodes {
        if node.arithmetic {
            ensure!(
                model.calls.iter().filter(|(a, _)| a == id).count() <= 64,
                "{id}: too many dependencies for the arithmetic profile"
            );
        }
    }
    // A cycle in the generated pipeline would recurse forever.
    let mut pending: BTreeSet<_> = model
        .nodes
        .iter()
        .filter(|(_, n)| n.reviewed.is_none())
        .map(|(id, _)| id)
        .collect();
    while !pending.is_empty() {
        let blocked: BTreeSet<_> = model
            .calls
            .iter()
            .filter(|(_, b)| pending.contains(b))
            .map(|(a, _)| a)
            .collect();
        let before = pending.len();
        pending.retain(|id| blocked.contains(id));
        ensure!(
            pending.len() < before,
            "cyclic generated pipeline: {pending:?}"
        );
    }
    Ok(model)
}
