# CellCim

Include the "About", "Purpose and safety scope", "Priorities", "Rules" and "Sequence Data & Entity State Architecture" sections in every subagent prompt.

## Keeping this file current

This file is a living document. Many rules, especially the biology, are expected to change as features and development are added.

- Tell the user, at the start of your reply, whenever you think something here may be wrong, out of date, in conflict with the code, or in need of change. Say which rule and why.
- Do this when new features, new literature, a failed validation against published results, or a design decision makes a rule doubtful.
- Do not change a science or architecture rule silently. Propose the edit and wait for approval.
- Biology items are marked with how well they were checked: **[checked]** against a paper or database, **[search only]** from a search summary, not the full source, or **[unverified]** from general knowledge. Upgrade or correct the marker when you verify something.

## About

CellCim is an open-source desktop app (Apache 2.0) for running cell simulations based on simulated versions of real DNA sequences. It is written in Rust.

Guiding example: the user sets up a simulated cluster of skin cells, chooses an outside factor such as UV radiation, sets the amount and timeline, and runs the simulation.

A summary of the simulation biology is in the "Biology model" section below. It is a draft checked against published sources, not a final specification. The user may still provide a more detailed DNA specification. Ask before designing details it might cover, and do not invent biology.

## Purpose and safety scope

CellCim is intended solely for beneficial cancer research: understanding how environmental damage such as UV leads to mutations in human skin cells, and how cells repair it or fail to. It is simulation software. It does not design biological material or direct laboratory work.

In scope:
- Simulating DNA damage, repair, mutation, cell fate and clonal growth in human cells, and comparing the results with published data.
- Reading published reference data, and reporting simulation results.

Out of scope. Do not build, stub out or suggest:
- Modelling, designing or modifying pathogens (viruses, bacteria, fungi, prions) or toxins.
- Designing or optimizing real biological sequences or agents for synthesis, delivery or release.
- Laboratory protocols, or export formats meant for synthesis or gene-editing equipment.
- Searching for or optimizing exposures, agents or genetic changes to cause harm to people. Simulating a known exposure to study its effects is in scope.
- Identifying people from genetic data, or uploading a user's imported variants anywhere. Imported VCF data stays on the user's computer.

Working rules:
- If a request or a design choice falls out of scope, or could reasonably be read that way, stop and ask the user before writing code. Explain the concern and offer an in-scope alternative.
- Adding a new organism, exposure type or export format needs the user's approval first.
- This section limits what gets built. It does not override a model's own safety rules. If a safeguard stops a response, tell the user plainly, and do not reword the request to get around it.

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

Summary: one shared, read-only reference and catalog, plus a small set of local changes (deltas) per entity. Follow these rules for the Rust simulation engine.

### Shared master data (read-only)
- Never copy the master reference dataset or raw base-sequence buffers into entity structs.
- Load one immutable master dataset (GRCh38) once at startup, wrapped in an `Arc`. Pack the sequence compactly (2 bits per base, with a mask for N and other ambiguous bases) and prefer memory mapping, so it fits comfortably on a personal computer. Do not commit the genome to the repo: download it, verify its checksum, and record its version.
- At startup, compile it into a shared, read-only catalog of baseline node and pathway structs (about 19,500 to 20,000 gene and pathway nodes, plus region nodes, see below; GENCODE v48 lists 19,435 protein-coding genes). Each holds default rate constants, reaction kinetics and state-transition rules, so the tick loop never parses raw sequence strings.
- GRCh38 contains sequence only. Gene models, kinetics and rate constants come from other published sources (for example gene annotation, curated pathway and kinetics databases, and tissue expression data). Pick sources per pathway, check their licenses, and record each one.
- Every constant in the catalog carries a provenance record (source, version, value, units). If a value is missing, mark it explicitly as unparameterized and surface it in the output. Never fill in a silent default.

### Nodes cover the whole genome
- Every position in the genome belongs to exactly one node. Gene and pathway nodes cover the roughly 19,500 to 20,000 modelled genes. Region nodes tile everything else (introns, intergenic DNA, regulatory elements) so that damage and variants outside genes always have an anchor.
- Do not scan non-coding regions linearly. Represent regulatory logic as a sparse rule matrix or lookup graph between nodes.
- Track end-cap (telomere) degradation as simple numeric counters.

### Per-entity state (deltas only)
- An entity stores only a sparse collection of local deltas relative to the master catalog: single-point substitutions, insertions and deletions, copy-count multipliers, structural index shifts, active/inactive flags, and epigenetic state (for example methylation level and chromatin accessibility per node). Epigenetic state may be unused in early versions, but keep its place in the data model.
- Each delta tracks paired allele state explicitly (`0|0`, `0|1`, `1|0`, `1|1`).
- Anchor deltas to a Node ID and a local offset within that node, never to global sequence indices, so variable-length insertions and deletions do not invalidate later indexing.
- Keep deltas in a fixed order: a sorted `Vec` or a `BTreeMap` keyed by (Node ID, offset). Never iterate Rust's default `HashMap` in simulation code, because its order is random.

### Tick-time access
- Fast path: look up the node ID in the entity's deltas. If there is no entry, use the shared baseline catalog.
- Query the raw master sequence only to compute context-dependent stochastic state flips (for example UV lesions at adjacent pyrimidine pairs, or environmental noise at specific base pairs) or to resolve an unmapped single-point substitution into a functional state on the fly.

### Division and lineage
- A child shares its parent's deltas read-only (behind an `Arc`) and stores only its own new changes in a small layer. Lookups check the child's layer, then its ancestors, then the catalog. Merge layers past a configurable depth, chosen by measuring.

### Reproducibility
- Each entity gets its own random number generator with a fixed, documented algorithm. Derive its seed from the run's master seed and the entity's lineage ID, never from thread timing.
- Parallel work must give the same results regardless of thread count or scheduling. Combine results in a fixed order.

### File formats
- The runtime format is node-relative. VCF is for import and export only, converted through a mapping table from Node ID and offset to GRCh38 position. State that VCF cannot hold (flags, counters, epigenetic state) goes in a versioned sidecar file. Checkpoints for resuming runs use their own versioned binary format.

### Abstractions are recorded tradeoffs
- Abstracting non-coding regions, regulatory logic and telomeres is a deliberate tradeoff against accuracy. Keep a list of every abstraction in the repo, with what it leaves out and how it is checked against published results.
- Do not add a new abstraction without asking the user first.

## Biology model

Summary (a draft that is expected to change; most points were checked only through search summaries, so treat them as provisional):
- **Scope:** epidermal keratinocytes in a small cluster with neighbors, on GRCh38, with optional individual variants from VCF. Melanocytes, fibroblasts and immune cells come later.
- **Cell states:** resting, cycling, differentiating, senescent, apoptotic, cornified. Only basal cells divide. Do not hard-code one stem-cell model, because the hierarchy is debated. Ask the user.
- **UV damage:** UVB and UVA both form cyclobutane pyrimidine dimers (CPDs) and 6-4 photoproducts at adjacent pyrimidines, and UVA also causes oxidative lesions. Skin shields against UVB much better than UVA.
- **Repair:** nucleotide excision repair (global genome and transcription-coupled), not photolyase. 6-4 photoproducts are repaired faster than CPDs. Repair-deficient cases (XPA, XPC) keep some repair.
- **Response:** p53 signaling can arrest the cycle or trigger apoptosis. The role of p21 after UVB is disputed, so make it a sourced parameter.
- **Main accuracy check:** the UV mutation signature, mostly C>T at dipyrimidine sites including CC>TT.
- **Telomeres:** keratinocyte senescence can come from a p16-dependent route independent of telomere length, so never use a telomere counter alone.
- **Tissue:** transit from basal layer to surface takes weeks. Make it adjustable and cite the value used. Track lineage for clone sizes.
- **Data sources:** check every license before bundling. Do not bundle SABIO-RK data in an Apache 2.0 release without checking its terms.
- **Out of scope for v1:** hair follicles and glands, immune responses, blood supply, whole-body effects, other radiation types, drugs.

The full draft with citations and evidence markers is kept outside the repo for now. Ask the user for it before designing, changing or reviewing simulation behaviour, constants, validation or data sources, and do not invent biology. Once it is added to the repo, link it here. The rules in "Keeping this file current" apply to it too, including asking before changing a science rule.

## graphify

This project has a knowledge graph at graphify-out/ with god nodes, community structure, and cross-file relationships.

Rules:
- When graphify-out/graph.json exists, use the graph before your first grep, search or source-file read for a codebase question, and put this rule in every subagent prompt that explores code. For a precise structural lookup, run a terse `file:line` command — `graphify def NAME`, `graphify callers NAME` / `graphify callees NAME` (add `--depth 3` for callers of callers), `graphify chain FROM TO`, `graphify importers FILE`, `graphify tests NAME`, or `graphify outline FILE`; `callers` already cross-checks with rg, so do not grep again to confirm. Use `graphify query "<question>"` for a broad question about how a feature spans files. Read raw files only for the lines these commands point to. Use `graphify path "<A>" "<B>"` for relationships and `graphify explain "<concept>"` for focused concepts. When the answer is under a Markdown heading, `graphify section "<heading>"` prints that section's text, so the .md need not be opened. These return a scoped subgraph, usually much smaller than GRAPH_REPORT.md or raw grep output.
- If graphify-out/wiki/index.md exists, use it for broad navigation instead of raw source browsing.
- Read graphify-out/GRAPH_REPORT.md only for broad architecture review or when query/path/explain do not surface enough context.
- After modifying code, run `graphify update .` to keep the graph current (AST-only, no API cost).
- A committed graphify-out/graph.json is rewritten whole on every build, so a large diff to it in a pull request is expected. Do not flag it as churn or suggest skipping the graph rebuild or its hooks.
