# Graph Report - CellCim  (2026-12-22)

## Corpus Check
- 17 files · ~6,571 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 5 file(s) not represented in the graph (top: (none) 3, .toml 2)

## Summary
- 214 nodes · 347 edges · 12 communities (9 shown, 3 thin omitted)
- Extraction: 100% EXTRACTED · 0% INFERRED · 0% AMBIGUOUS · INFERRED: 1 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `dc12b87c`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- check
- cli.rs
- main.rs
- RunSettings
- CellCim
- rng.rs
- CellCim
- settings.rs
- .claude/CLAUDE.md
- abstractions.md
- cellcim-cli
- save_and_resume.rs

## God Nodes (most connected - your core abstractions)
1. `RunSettings` - 25 edges
2. `CheckpointError` - 17 edges
3. `run()` - 11 edges
4. `EntityRng` - 11 edges
5. `Run<M>` - 9 edges
6. `SettingsError` - 9 edges
7. `LineageId` - 8 edges
8. `InvalidSettings` - 8 edges
9. `parse()` - 7 edges
10. `Model` - 7 edges

## Surprising Connections (you probably didn't know these)
- `check()` --references--> `SettingsError`  [EXTRACTED]
  crates/cellcim-cli/src/main.rs → crates/cellcim-engine/src/settings.rs
- `Header` --references--> `RunSettings`  [EXTRACTED]
  crates/cellcim-engine/src/checkpoint.rs → crates/cellcim-engine/src/settings.rs
- `Counter` --references--> `EntityRng`  [EXTRACTED]
  crates/cellcim-engine/tests/save_and_resume.rs → crates/cellcim-engine/src/rng.rs
- `Counters` --implements--> `Model`  [EXTRACTED]
  crates/cellcim-engine/tests/save_and_resume.rs → crates/cellcim-engine/src/run.rs
- `Run` --references--> `RunSettings`  [EXTRACTED]
  crates/cellcim-engine/src/run.rs → crates/cellcim-engine/src/settings.rs

## Import Cycles
- 1-file cycle: `crates/cellcim-engine/src/lib.rs -> crates/cellcim-engine/src/lib.rs`

## Communities (12 total, 3 thin omitted)

### Community 0 - "check"
Cohesion: 0.08
Nodes (25): name, runs-on, steps, strategy, timeout-minutes, concurrency, cancel-in-progress, group (+17 more)

### Community 1 - "cli.rs"
Cohesion: 0.28
Nodes (12): assert_success(), assert_usage_error(), check_describes_the_example_settings(), check_reports_unusable_settings(), check_without_a_file_is_a_usage_error(), extra_argument_is_a_usage_error(), help_flags_and_no_arguments_print_help(), non_unicode_argument_is_a_usage_error() (+4 more)

### Community 2 - "main.rs"
Cohesion: 0.12
Nodes (12): check(), Command, Check, Help, Version, HELP, main(), parse() (+4 more)

### Community 3 - "RunSettings"
Cohesion: 0.07
Nodes (23): checked_body(), CheckpointError, Damaged, Encoding, EngineMismatch, Io, ModelMismatch, NotACheckpoint (+15 more)

### Community 4 - "CellCim"
Cohesion: 0.11
Nodes (17): About, Abstractions are recorded tradeoffs, Biology, CellCim, Division and lineage, File formats, graphify, Keeping this file current (+9 more)

### Community 5 - "rng.rs"
Cohesion: 0.14
Nodes (8): derivation_matches_fixed_values(), EntityRng, every_seed_and_lineage_has_its_own_stream(), keystream_matches_rfc_8439(), next_f64_is_uniform_in_range(), SavedRng, saving_keeps_the_exact_position(), STREAM_WORDS

### Community 6 - "CellCim"
Cohesion: 0.22
Nodes (8): Build and run, CellCim, Checks, Layout, License, Run settings, Scope, Status

### Community 7 - "settings.rs"
Cohesion: 0.11
Nodes (20): VERSION, error(), every_field_is_required(), FORMAT_VERSION, InvalidSettings, PartialTick, SeedTooLarge, UnsupportedVersion (+12 more)

### Community 11 - "save_and_resume.rs"
Cohesion: 0.20
Nodes (13): LineageId, checkpoint_of_another_model_is_rejected(), Counter, Counters, .NAME, damaged_checkpoints_are_rejected(), finished_run_does_not_advance(), interrupted_save_keeps_the_previous_checkpoint() (+5 more)

## Knowledge Gaps
- **17 isolated node(s):** `Help`, `Version`, `MissingFile`, `cellcim-engine`, `Io` (+12 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 93 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **3 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `RunSettings` connect `RunSettings` to `settings.rs`, `save_and_resume.rs`?**
  _High betweenness centrality (0.117) - this node is a cross-community bridge._
- **What connects `Help`, `Version`, `MissingFile` to the rest of the system?**
  _17 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `check` be split into smaller, more focused modules?**
  _Cohesion score 0.07692307692307693 - nodes in this community are weakly interconnected._
- **Why does `CheckpointError` connect `RunSettings` to `save_and_resume.rs`?**
  _High betweenness centrality (0.066) - this node is a cross-community bridge._
- **Should `main.rs` be split into smaller, more focused modules?**
  _Cohesion score 0.12121212121212122 - nodes in this community are weakly interconnected._
- **Why does `SettingsError` connect `settings.rs` to `main.rs`?**
  _High betweenness centrality (0.037) - this node is a cross-community bridge._
- **Should `RunSettings` be split into smaller, more focused modules?**
  _Cohesion score 0.07342995169082125 - nodes in this community are weakly interconnected._