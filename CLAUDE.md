# CellCim

Include the "About", "Priorities", "Rules" and "Sequence Data & Entity State Architecture" sections in every subagent prompt.

## About

CellCim is an open-source desktop app (Apache 2.0) for running cell simulations based on simulated versions of real DNA sequences. It is written in Rust.

Guiding example: the user sets up a simulated cluster of skin cells, chooses an outside factor such as UV radiation, sets the amount and timeline, and runs the simulation.

The detailed specification for how DNA is modelled has not been provided yet. Ask for it before designing that part, and do not invent it.

## Priorities

1. Accuracy and realism. A run that takes 3 days and is very accurate is better than a 12-minute run that is less accurate. Do not trade accuracy for speed without asking.
2. Accessibility: simulations must be able to run on an ordinary personal computer, such as a Mac.

## Rules

- Base biological behaviour and constants on published sources, and cite the source next to the code. Say so when something is an assumption or a simplification.
- A run can last days, so it must save its progress and be able to resume.
- The same inputs and random seed should reproduce the same results.
- New code needs tests. For simulation code, compare against known biological results where they exist.
- Before committing Rust changes, run `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test`.

## Sequence Data & Entity State Architecture

Shared reference plus per-entity deltas. Follow these rules for the Rust simulation engine.

**Shared master data (read-only)**
- Never copy the master reference dataset or raw base-sequence buffers into entity structs.
- Load one immutable master dataset (GRCh38) once at startup, wrapped in an `Arc`, so all entities and worker threads read it without cloning.
- At startup, compile it into a shared, read-only catalog of about 20,000 baseline node and pathway structs. Each holds default rate constants, reaction kinetics and state-transition rules, so the tick loop never parses raw sequence strings.

**Per-entity state (deltas only)**
- An entity stores only a sparse collection of local deltas relative to the master catalog: single-point substitutions, insertions and deletions, copy-count multipliers, structural index shifts, and active/inactive flags.
- Each delta tracks paired allele state explicitly (`0|0`, `0|1`, `1|0`, `1|1`).
- Anchor deltas to Node IDs and local offsets within the node, never to global sequence indices, so variable-length insertions and deletions do not invalidate later indexing.
- Support standard VCF parsing to serialize and deserialize entity delta states.

**Tick-time access**
- Fast path: look up the node ID in the entity's delta map, and if there is no entry, use the shared baseline catalog.
- Query the raw master sequence only to compute context-dependent stochastic state flips (for example, environmental noise at specific base pairs) or to resolve an unmapped single-point substitution into a functional state on the fly.
- On division, clone only the compact delta collection and append any new stochastic changes.

**Abstraction**
- Do not scan non-coding regions linearly. Represent regulatory logic as a sparse rule matrix or lookup graph.
- Track end-cap (telomere) degradation as simple numeric counters.

**Open points to settle before building**
- Rate constants and kinetics are not in GRCh38. Decide which published sources supply them.
- Non-coding abstraction is a deliberate accuracy tradeoff. Anything it cannot represent, such as UV lesions in intergenic DNA, needs an anchor (for example, region nodes).
- Deltas must iterate in a fixed order (sorted `Vec` or `BTreeMap`, or a hasher with a fixed seed). Rust's default `HashMap` order is random and would break reproducible runs.
- Cloning deltas on every division may get costly over days. Consider sharing the parent's deltas and storing only new ones per child.
- VCF is for import and export. Converting node-relative deltas to genome coordinates needs a defined mapping.

## graphify

This project has a knowledge graph at graphify-out/ with god nodes, community structure, and cross-file relationships.

Rules:
- When graphify-out/graph.json exists, use the graph before your first grep, search or source-file read for a codebase question, and put this rule in every subagent prompt that explores code. For a precise structural lookup, run a terse `file:line` command — `graphify def NAME`, `graphify callers NAME` / `graphify callees NAME` (add `--depth 3` for callers of callers), `graphify chain FROM TO`, `graphify importers FILE`, `graphify tests NAME`, or `graphify outline FILE`; `callers` already cross-checks with rg, so do not grep again to confirm. Use `graphify query "<question>"` for a broad question about how a feature spans files. Read raw files only for the lines these commands point to. Use `graphify path "<A>" "<B>"` for relationships and `graphify explain "<concept>"` for focused concepts. When the answer is under a Markdown heading, `graphify section "<heading>"` prints that section's text, so the .md need not be opened. These return a scoped subgraph, usually much smaller than GRAPH_REPORT.md or raw grep output.
- If graphify-out/wiki/index.md exists, use it for broad navigation instead of raw source browsing.
- Read graphify-out/GRAPH_REPORT.md only for broad architecture review or when query/path/explain do not surface enough context.
- After modifying code, run `graphify update .` to keep the graph current (AST-only, no API cost).
- A committed graphify-out/graph.json is rewritten whole on every build, so a large diff to it in a pull request is expected. Do not flag it as churn or suggest skipping the graph rebuild or its hooks.
