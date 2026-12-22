# CellCim

Include the "About", "Priorities" and "Rules" sections in every subagent prompt.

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

## graphify

This project has a knowledge graph at graphify-out/ with god nodes, community structure, and cross-file relationships.

Rules:
- When graphify-out/graph.json exists, use the graph before your first grep, search or source-file read for a codebase question, and put this rule in every subagent prompt that explores code. For a precise structural lookup, run a terse `file:line` command — `graphify def NAME`, `graphify callers NAME` / `graphify callees NAME` (add `--depth 3` for callers of callers), `graphify chain FROM TO`, `graphify importers FILE`, `graphify tests NAME`, or `graphify outline FILE`; `callers` already cross-checks with rg, so do not grep again to confirm. Use `graphify query "<question>"` for a broad question about how a feature spans files. Read raw files only for the lines these commands point to. Use `graphify path "<A>" "<B>"` for relationships and `graphify explain "<concept>"` for focused concepts. When the answer is under a Markdown heading, `graphify section "<heading>"` prints that section's text, so the .md need not be opened. These return a scoped subgraph, usually much smaller than GRAPH_REPORT.md or raw grep output.
- If graphify-out/wiki/index.md exists, use it for broad navigation instead of raw source browsing.
- Read graphify-out/GRAPH_REPORT.md only for broad architecture review or when query/path/explain do not surface enough context.
- After modifying code, run `graphify update .` to keep the graph current (AST-only, no API cost).
- A committed graphify-out/graph.json is rewritten whole on every build, so a large diff to it in a pull request is expected. Do not flag it as churn or suggest skipping the graph rebuild or its hooks.
