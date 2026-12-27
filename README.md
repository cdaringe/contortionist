# Contortionist

One local `architecture.c4` drives generation, source checks, and LikeC4 views. The CLI is Rust; the viewer is optional. This is a narrow executable profile, not a general verifier of arbitrary programs.

## [Interactive docs](https://cdaringe.github.io/contortionist/)

[Browser demo](https://cdaringe.github.io/contortionist/#checkout) · [Tutorials](https://cdaringe.github.io/contortionist/guide.html) · [How-to guides](https://cdaringe.github.io/contortionist/how-to/ci.html) · [Reference](https://cdaringe.github.io/contortionist/reference/cli.html) · [Explanation](https://cdaringe.github.io/contortionist/what/)

## Install the CLI

Install once from GitHub with Rust 1.90+ and Cargo:

```sh
cargo install --locked --git https://github.com/cdaringe/contortionist.git contortionist
```

Run `contortionist --help` to check your installation. You can now run the examples from any directory without cloning this repository.

## Where it works in the stack

`contortionist` checks **source files and their dependencies**. A system is an ownership boundary, not necessarily a single process or language. Choose the relationship by how the components communicate:

| Scope | Example | What Contortionist can establish |
| --- | --- | --- |
| Intra-system, in process | `Store/checkout -[calls]-> Store/cart` (Rust → Rust) | Generate the call and verify it against the source contract. Both ends must share a system and language. |
| Intra-system, between services | `Store/Checkout -[remote]-> Store/Orders` (TypeScript → Java) | Show the intended link. Neither the request nor the transport is verified. |
| Inter-system | `Store/Orders -[remote]-> Pricing/quote` (Java → Rust) | Require `remote` even if both ends are written in the same language. A local import is still forbidden. |

Write `quote = rust 'Quote' { metadata { system 'Pricing' } }` to assign ownership. If you use `system`, label every source component; omit it everywhere for one implicit system. System IDs start with an ASCII letter and contain only letters, digits and underscores. `Pricing/quote` is a **report label**: use `quote` in the flat model. IDs and paths remain project-wide. There is no cross-language in-process bridge.

### Run the examples

Each row is a standalone model. The mixed examples use TypeScript, Java, Rust and Bend together. Compare the Rust pair to see what changes when `pricing` moves out of `Store` into `Catalog`.

| Model | Local source dependencies | Service links | `verify` after local generation |
| --- | ---: | ---: | --- |
| [Intra-system · Rust](examples/intra-rust.c4.example) | 2 | 0 | Pass |
| [Intra-system · mixed](examples/intra-mixed.c4.example) | 4 independent pipelines | 0 | Pass |
| [Inter-system · Rust](examples/inter-rust.c4.example) | 1 | 1 | Inconclusive |
| [Inter-system · mixed](examples/inter-mixed.c4.example) | 4 | 2 within systems, 1 across | Inconclusive |

[Download a model](https://cdaringe.github.io/contortionist/examples.html) and save it as `architecture.c4` in a fresh directory. Run these commands there. Write the report **outside** the directory so it doesn't count as an extra file.

```sh
contortionist generate --local-only .
contortionist check .
contortionist view . > ../report.c4
contortionist verify .
```

For `inter-mixed`, `check` reports **8 files and 4 observed dependencies**. For example, `Orders.java` calls `Tax.calculate`, but it does not call the Rust pricing service. The three `remote` links appear in the desired view, are absent from observed evidence, and read `remote: unverified` in the diff. `verify` exits nonzero for those three gaps. These examples generate modules, not running services.

### Enforce an internal API client in Rust

Copy [orders.rs](examples/api-client/orders.rs), [api_client.rs](examples/api-client/api_client.rs) and [the model](examples/api-client/architecture.c4.example) into a new directory. Name the model `architecture.c4` and run `contortionist check .` there. No compilation, HTTP server or network access is needed.

The model requires `orders -[calls]-> api_client`. Only `api_client` declares `allows 'network'`. Calling `crate::api_client::fetch_status(id)` is allowed. Calling `reqwest::blocking::get` directly from `orders.rs` produces `undeclared capability network`, even if you keep the client call. Removing the client call also produces `missing dependency orders -> api_client`.

[Compare both versions](https://cdaringe.github.io/contortionist/how-to/api-client.html). The files are handwritten: `check` also compares their reviewed digests, and `verify` remains inconclusive. These source checks do not sandbox the running application.

## Run on this repository

From a clean checkout, keep build products **outside** the checked tree. Inventory includes ignored files, even `target/` and generated reports.

```sh
contortionist check .
contortionist view . > ../repository-report.c4
contortionist verify .    # intentionally nonzero for handwritten code
```

Use `npx --yes likec4@1.62.0 start .` for the original design. `view` emits a standalone LikeC4 workspace file with **desired**, **observed**, and **diff** diagrams; it is not a pass/fail gate. Red indicates violations, muted means missing, amber means only byte-reviewed, green means a conforming generated boundary. The observed graph is evidence, not a complete call graph. The specification uses the native `likec4-syntax` parser; use `likec4 validate` separately for official editor/view semantics.

## Try generation

Put just this `architecture.c4` into an empty directory:

```likec4
specification {
  element rust
  relationship calls
}
model {
  checkout = rust 'Checkout' { metadata { operation 'total' body 'arithmetic' } }
  cart = rust 'Cart' { metadata { operation 'subtotal' } }
  checkout -[calls]-> cart
}
views { view overview { include * } }
```

Run `contortionist generate .` there. The `operation` metadata names each generated function. The `calls` edge requires `checkout::total` to invoke `cart::subtotal`. Here is the generated `checkout.rs`:

```rust
pub fn total(x: u32) -> u32 {
    crate::cart::subtotal(x)
}
```

`contortionist verify .` checks the call, not just an import. Removing the call fails verification. `generate` creates missing modules and refuses to overwrite changes. Each generated module exposes one integer-in, integer-out function. If `operation` is omitted, the name defaults to `run` for existing models. Dependencies compose in component ID order and cycles are rejected.

The supported kinds are `rust` (sibling crate-root modules), `typescript` (named operations use `.ts` imports), `java` and `bend` (Bend 2). Use language-valid non-reserved identifiers for modules and operations. The generator writes modules, not a build system, entry point, domain implementation, or Bend proofs. Only one flat model is supported, without imports, extensions or deployments.

Declare `relationship remote` and `a -[remote]-> b` for service links. Plain `generate` refuses such a model before writing files. `generate --local-only` generates the local boundaries and lists each skipped binding. It does not create transport adapters, grant network access, or change the verification policy.

## Allow handwritten logic without a file hash

`body 'arithmetic'` on `checkout` lets you change its return expression to `(crate::cart::subtotal(x) + 5)`. Both `verify` and a repeat `generate` accept it; neither overwrites the edit. In the [TypeScript walkthrough](https://cdaringe.github.io/contortionist/guide.html), the equivalent expression is `(Cart.subtotal(x) + 5)`. An import without that call is insufficient. See the [Rust walkthrough](https://cdaringe.github.io/contortionist/tutorials/rust.html) for a complete example including pricing.

The entire surrounding module must still match. The one-line expression allows `x`, decimal literals from 0 to 2147483647 (no leading zeros), calls to the exact generated names, and fully parenthesized `+`, `-`, `*` operations. Each Bend operation requires `: U32`. Use spaces, not tabs; call names must touch `(`. All declared direct calls are required at least once; their order and multiplicity are free. Nesting is limited to 64. Unknown names, extra statements, comments and trailing tokens fail. This checks syntax and authority, **not** the intended formula, compiler acceptance, overflow behavior or cross-language numeric equivalence. It assumes trusted module resolution, numeric inputs and the standard runtime.

## What passes?

- `verify` only succeeds for generated boundaries. It compares every byte against regenerated source except explicitly editable expressions, which it parses completely. It inventories every file under the project root except the specification and root `.git/` directory, rejects links and special files, and checks observed edges. A new implementation cannot pass by escaping the import scanner. This is a source contract, not a guarantee about runtime behavior, external packages, installed compilers, or artifacts outside the root. Compile separately with your trusted toolchains.
- `check` is a **weaker** structural drift gate for existing repositories. It accepts explicitly pinned files but prints coverage gaps. `verify` fails on those same gaps. Neither command updates the specification. Protect `architecture.c4` with independent review; changing the model changes the policy.
- For a reviewed file, use element `metadata { path 'src/example.rs' reviewed '<SHA-256 hex>' functions 'run helper' allows 'filesystem console' }`. Review changes before updating the digest (`shasum -a 256 path`). `asset` pins non-source files, including manifests and lockfiles, without analyzing them. Pinning a lockfile detects changes but does not inspect dependency implementations.
- For reviewed Rust, list all named functions/methods (unique names per file) under `functions`. The `syn` visitor checks signatures, direct `crate::module::...` paths, simple crate imports and selected effect paths, including direct `reqwest` paths and imports. TypeScript, Java and Bend diagnostics use line patterns for imports, Java operation calls, and selected effects. `allows` supports `console`, `filesystem`, `network`, `process`. These probes cannot completely resolve aliases, macros, dynamic calls, FFI, resources or side effects and may misclassify code. A digest never converts incomplete analysis into a verified result.

See [architecture.c4](architecture.c4) for the CLI's own component boundaries and [tests/conformance.rs](tests/conformance.rs) for mutation tests. [REQUIREMENTS.md](REQUIREMENTS.md) describes the broader goal, not a claim of complete coverage.

## Contributor setup

From the repository root with Rust 1.90+, Node.js 24+ and npm:

```sh
export CARGO_TARGET_DIR="$(mktemp -d)"
cargo test --locked
site=$(mktemp -d)
node site/build.mts "$site"
```

Serve the **generated directory** (`$site`), not `docs/`. The [GitHub Pages workflow](.github/workflows/pages.yml) publishes that directory on pushes to `main` when the Pages source is GitHub Actions.

The docs follow [Diátaxis](https://diataxis.fr/). Each article serves one purpose: a guided exercise, a practical task, a factual lookup or a conceptual explanation. Write an HTML fragment with an `h1`, a `p` with class `dek`, and `h2` sections. Register it in [the book catalog](site/docs.mts). The build generates navigation, section links and a local search index, then checks internal links and fragments. Keep existing URLs and fragment IDs when moving material.

The build installs locked dependencies in a temporary workspace. It runs `contortionist verify` and `contortionist view` on both versions of [the walkthrough](docs/guide.html), validates the reports, and generates native React views using `likec4 gen react`. LikeC4 draws the source graph. The browser records calls and returns separately to highlight the active modules on that graph. [The walkthrough test](tests/docsite.rs) checks that the guide matches the demo and that the CLI rejects the shortcut.
