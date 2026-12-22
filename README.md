# arch — LikeC4 conformance prototype

One local `architecture.c4` drives generation, source checks, and LikeC4 views. The CLI is Rust; the viewer is optional. This is a narrow executable profile, not a general verifier of arbitrary programs.

## [Interactive docs](https://cdaringe.github.io/contortionist/)

[Try checkout](https://cdaringe.github.io/contortionist/#checkout) · [Examples](https://cdaringe.github.io/contortionist/examples.html) · [Guide](https://cdaringe.github.io/contortionist/guide.html)

[GitHub Pages](.github/workflows/pages.yml) builds and deploys the site on pushes to `main`. Set the repository's **Settings → Pages → Source** to **GitHub Actions**.

Build from the repository root with Rust 1.90+, Node.js 22.12+ and npm. Serve the **generated directory**, not `docs/`:

```sh
site=$(mktemp -d)
node site/build.mjs "$site"
python3 -m http.server 8175 --bind 127.0.0.1 --directory "$site"
```

Open [localhost:8175](http://localhost:8175/). Publish the contents of `$site` to a static host. The build installs locked dependencies in a temporary workspace. It runs `arch verify` and `arch view` on both versions of [the walkthrough](docs/guide.html), validates the resulting models, and generates native React views using `likec4 gen react`. Each downloadable `.c4` report includes the site's presentation rules.

**Source vs runtime:** LikeC4 draws the build-time source graph. The browser wraps each synchronous `run` export in the playback bundle to record calls and returns, then highlights the corresponding nodes via LikeC4's diagram API. No positions or edges are calculated in the UI. `cargo test --test docsite` checks that the guide's code matches the modules and that the CLI accepts the intended graph and rejects the shortcut.

## Where it works in the stack

`arch` checks **source files and their dependencies**. A system is an ownership boundary, not necessarily a single process or language. Choose the relationship by how the components communicate:

| Scope | Example | What `arch` can establish |
| --- | --- | --- |
| Intra-system, in process | `Store/checkout -[calls]-> Store/quote` (Rust → Rust) | Generate the call and verify it against the source contract. Both ends must share a system and language. |
| Intra-system, between services | `Store/Checkout -[remote]-> Store/Orders` (TypeScript → Java) | Show the intended link. Neither the request nor the transport is verified. |
| Inter-system | `Store/Orders -[remote]-> Pricing/quote` (Java → Rust) | Require `remote` even if both ends are written in the same language. A local import is still forbidden. |

Write `quote = rust 'Quote' { metadata { system 'Pricing' } }` to assign ownership. If you use `system`, label every source component; omit it everywhere for one implicit system. System IDs start with an ASCII letter and contain only letters, digits and underscores. `Pricing/quote` is a **report label**: use `quote` in the flat model. IDs and paths remain project-wide. There is no cross-language in-process bridge.

### Run the examples

Each row is a standalone model. The mixed examples use JavaScript, TypeScript, Java, Rust and Bend together. Compare the Rust pair to see what changes when `quote` moves out of `Store` into `Pricing`.

| Model | Local source dependencies | Service links | `verify` after local generation |
| --- | ---: | ---: | --- |
| [Intra-system · Rust](examples/intra-rust.c4.example) | 2 | 0 | Pass |
| [Intra-system · mixed](examples/intra-mixed.c4.example) | 5 independent pipelines | 0 | Pass |
| [Inter-system · Rust](examples/inter-rust.c4.example) | 1 | 1 | Inconclusive |
| [Inter-system · mixed](examples/inter-mixed.c4.example) | 5 | 3 within systems, 1 across | Inconclusive |

From the repository root with Rust 1.90+, copy a template into a **fresh** directory for each run. The `.example` suffix keeps the models separate from this repository's LikeC4 workspace.

```sh
export CARGO_TARGET_DIR="$(mktemp -d)"
example=inter-mixed  # or intra-rust, intra-mixed, inter-rust
project=$(mktemp -d)
views=$(mktemp -d)
cp "examples/$example.c4.example" "$project/architecture.c4"
cargo run --locked -- generate --local-only "$project"
cargo run --locked -- check "$project"
cargo run --locked -- view "$project" > "$views/report.c4"
cargo run --locked -- verify "$project"
# Optional: npx --yes likec4@1.62.0 start "$views"
```

For `inter-mixed`, `check` reports **10 files and 5 observed dependencies**. For example, `Orders.java` calls `Tax.run`, but it does not call the Rust pricing service. The four `remote` links appear in the desired view, are absent from observed evidence, and read `remote: unverified` in the diff. `verify` exits nonzero for those four gaps. These examples generate modules, not running services.

## Run on this repository

Use Rust 1.90+ and keep build products **outside** the checked tree. Inventory includes ignored files, even `target/` and generated reports. Start from a clean tree. If you already have build products inside it, move them out before checking.

```sh
export CARGO_TARGET_DIR="$(mktemp -d)"
cargo test --locked
cargo run --locked -- check .
cargo run --locked -- verify .    # intentionally nonzero for handwritten code
views=$(mktemp -d)
cargo run --locked -- view . > "$views/report.c4"
npx --yes likec4@1.62.0 start "$views"
```

Use `npx --yes likec4@1.62.0 start .` for the original design. `view` emits a standalone LikeC4 workspace file with **desired**, **observed**, and **diff** diagrams; it is not a pass/fail gate. Red indicates violations, muted means missing, amber means only byte-reviewed, green means a conforming generated boundary. The observed graph is evidence, not a complete call graph. The specification uses the native `likec4-syntax` parser; use `likec4 validate` separately for official editor/view semantics.

## Try generation

Put just this `architecture.c4` into an empty directory:

```likec4
specification {
  element bend
  relationship calls
}
model {
  Entry = bend 'Entry'
  Leaf = bend 'Leaf'
  Entry -[calls]-> Leaf
}
views { view overview { include * } }
```

Run `cargo run -- generate /path/to/directory`, then `cargo run -- verify /path/to/directory`. Add a file, change `Leaf.bend`, or add an import, and verify again. `generate` creates missing boundaries and refuses to overwrite changes. The five supported kinds are `bend` (Bend 2), `java`, `javascript` (ESM), `typescript` (ESM with .js imports), and `rust` (sibling crate-root modules). Use language-valid non-reserved identifiers as filenames and module names. The generator writes modules, not a build system, entry point, domain implementation, or Bend proofs.

`calls` is a required local source dependency. The generated contract is a pure `run` integer identity pipeline; dependencies compose in ID order and cycles are rejected. Only one flat model is supported, without imports, extensions or deployments.

Declare `relationship remote` and `a -[remote]-> b` for service links. Plain `generate` refuses such a model before writing files. `generate --local-only` generates the local boundaries and lists each skipped binding. It does not create transport adapters, grant network access, or change the verification policy.

## Allow handwritten logic without a file hash

Opt an individual component into a checked expression grammar in the model **before generating**:

```likec4
Entry = bend 'Entry' {
  metadata { body 'arithmetic' }
}
```

With the `Entry -[calls]-> Leaf` edge above, edit the generated `Entry.bend` return expression to `((Leaf.run(x) * 3 : U32) + 1 : U32)`. Both `verify` and a repeat `generate` accept it; neither overwrites the edit. Equivalent expressions for Java, Rust, and JS/TS are `((Leaf.run(x) * 3) + 1)`, `((crate::Leaf::run(x) * 3) + 1)`, and `((run_Leaf(x) * 3) + 1)`.

The entire surrounding module must still match. The one-line expression allows `x`, decimal literals from 0 to 2147483647 (no leading zeros), calls to the exact generated names, and fully parenthesized `+`, `-`, `*` operations. Each Bend operation requires `: U32`. Use spaces, not tabs; call names must touch `(`. All declared direct calls are required at least once; their order and multiplicity are free. Nesting is limited to 64. Unknown names, extra statements, comments and trailing tokens fail. This checks syntax and authority, **not** the intended formula, compiler acceptance, overflow behavior or cross-language numeric equivalence. It assumes trusted module resolution, numeric inputs and the standard runtime.

## What passes?

- `verify` only succeeds for generated boundaries. It compares every byte against regenerated source except explicitly editable expressions, which it parses completely. It inventories every file under the project root except the specification and root `.git/` directory, rejects links and special files, and checks observed edges. A new implementation cannot pass by escaping the import scanner. This is a source contract, not a guarantee about runtime behavior, external packages, installed compilers, or artifacts outside the root. Compile separately with your trusted toolchains.
- `check` is a **weaker** structural drift gate for existing repositories. It accepts explicitly pinned files but prints coverage gaps. `verify` fails on those same gaps. Neither command updates the specification. Protect `architecture.c4` with independent review; changing the model changes the policy.
- For a reviewed file, use element `metadata { path 'src/example.rs' reviewed '<SHA-256 hex>' functions 'run helper' allows 'filesystem console' }`. Review changes before updating the digest (`shasum -a 256 path`). `asset` pins non-source files, including manifests and lockfiles, without analyzing them. Pinning a lockfile detects changes but does not inspect dependency implementations.
- For reviewed Rust, list all named functions/methods (unique names per file) under `functions`. The `syn` visitor checks signatures, direct `crate::module::...` paths, simple crate imports and selected effect paths. JS/TS, Java and Bend diagnostics use line patterns for imports, Java `.run` calls, and selected effects. `allows` supports `console`, `filesystem`, `network`, `process`. These probes cannot completely resolve aliases, macros, dynamic calls, FFI, resources or side effects and may misclassify code. A digest never converts incomplete analysis into a verified result.

See [architecture.c4](architecture.c4) for the CLI's own component boundaries and [tests/conformance.rs](tests/conformance.rs) for mutation tests. [REQUIREMENTS.md](REQUIREMENTS.md) describes the broader goal, not a claim of complete coverage.
