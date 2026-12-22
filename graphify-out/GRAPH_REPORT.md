# Graph Report - CellCim  (2026-12-22)

## Corpus Check
- 12 files · ~2,830 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: (none) 3, .toml 1)

## Summary
- 87 nodes · 95 edges · 11 communities (7 shown, 4 thin omitted)
- Extraction: 100% EXTRACTED · 0% INFERRED · 0% AMBIGUOUS
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `914027ef`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- check
- cli.rs
- main.rs
- ci.yml
- CellCim
- Sequence Data & Entity State Architecture
- CellCim
- lib.rs
- .claude/CLAUDE.md
- abstractions.md
- cellcim-cli

## God Nodes (most connected - your core abstractions)
1. `run()` - 8 edges
2. `check` - 6 edges
3. `steps` - 5 edges
4. `assert_usage_error()` - 5 edges
5. `Command` - 4 edges
6. `parse()` - 4 edges
7. `assert_success()` - 4 edges
8. `on` - 3 edges
9. `concurrency` - 3 edges
10. `strategy` - 3 edges

## Surprising Connections (you probably didn't know these)
- `cellcim-cli` --depends_on--> `cellcim-engine`  [EXTRACTED]
  crates/cellcim-cli/Cargo.toml → crates/cellcim-engine/Cargo.toml

## Import Cycles
- 1-file cycle: `crates/cellcim-engine/src/lib.rs -> crates/cellcim-engine/src/lib.rs`

## Communities (11 total, 4 thin omitted)

### Community 0 - "check"
Cohesion: 0.14
Nodes (14): name, runs-on, steps, strategy, timeout-minutes, check, os, name (+6 more)

### Community 1 - "cli.rs"
Cohesion: 0.33
Nodes (9): assert_success(), assert_usage_error(), extra_argument_is_a_usage_error(), help_flags_and_no_arguments_print_help(), non_unicode_argument_is_a_usage_error(), non_utf8_argument_is_a_usage_error(), run(), unknown_argument_is_a_usage_error() (+1 more)

### Community 2 - "main.rs"
Cohesion: 0.19
Nodes (7): Command, Help, Version, HELP, main(), parse(), USAGE_ERROR

### Community 3 - "ci.yml"
Cohesion: 0.17
Nodes (11): concurrency, cancel-in-progress, group, jobs, name, on, pull_request, push (+3 more)

### Community 4 - "CellCim"
Cohesion: 0.22
Nodes (8): About, Biology, CellCim, graphify, Keeping this file current, Priorities, Purpose and safety scope, Rules

### Community 5 - "Sequence Data & Entity State Architecture"
Cohesion: 0.22
Nodes (9): Abstractions are recorded tradeoffs, Division and lineage, File formats, Nodes cover the whole genome, Per-entity state (deltas only), Reproducibility, Sequence Data & Entity State Architecture, Shared master data (read-only) (+1 more)

### Community 6 - "CellCim"
Cohesion: 0.25
Nodes (7): Build and run, CellCim, Checks, Layout, License, Scope, Status

## Knowledge Gaps
- **5 isolated node(s):** `cellcim-cli`, `Help`, `Version`, `cellcim-engine`, `VERSION`
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 56 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **4 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `check` connect `check` to `ci.yml`?**
  _High betweenness centrality (0.058) - this node is a cross-community bridge._
- **What connects `cellcim-cli`, `Help`, `Version` to the rest of the system?**
  _5 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `check` be split into smaller, more focused modules?**
  _Cohesion score 0.14285714285714285 - nodes in this community are weakly interconnected._
- **Why does `jobs` connect `ci.yml` to `check`?**
  _High betweenness centrality (0.042) - this node is a cross-community bridge._