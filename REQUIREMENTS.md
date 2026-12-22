# Architecture-driven development

## Required implementation languages

- JavaScript / TypeScript
- Java
- Rust
- Bend (bend-lang)

Every required language must support both generation and conformance checking. For each language, demonstrate that the tool can generate a component boundary from an architecture specification, verify a conforming implementation, and report a forbidden dependency with its source location. Report unsupported checks explicitly.

## Closed-world verification

The specification is an allowlist. Verification must check both that required implementations are present and that **no undeclared code or capability is present**.

- Inventory the system independently of declared component paths. Include unreferenced source files, generated code, dependencies, and shipped artifacts.
- Account for every implementation under an explicit declaration or scoped allowance. Reject undeclared alternatives and duplicates, even inside an approved component.
- Check capabilities separately from component ownership. An approved component does not implicitly have permission to expose another endpoint, access a resource, or perform an undeclared side effect.
- Report violations with the evidence and location. If the verifier cannot establish coverage or rule out an undeclared capability, report the result as inconclusive and block a passing verdict.

For each required language, test that adding an orphan file, a second unauthorized implementation, or an undeclared capability inside an approved component independently causes verification to fail.

## Architecture model

- Author the architecture independently of the implementation languages.
- Use the same model for generation, conformance checking, and visualization.
- Support systems that combine multiple required languages. Distinguish in-process dependencies from communication across services.
- Show the intended architecture, observed architecture, and differences between them.
