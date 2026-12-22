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

The biology of the simulation is in the "Biology model" section below. It is a draft checked against published sources, not a final specification. The user may still provide a more detailed DNA specification. Ask before designing details it might cover, and do not invent biology.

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
- A child shares its parent's deltas read-only (behind an `Arc`) and stores only its own new changes in a small layer of its own. Lookups check the child's layer, then its ancestors, then the catalog.
- When the chain of shared layers passes a set depth, merge them into one. Choose the depth by measuring, and keep it configurable.
- Apply new stochastic changes at division to the child's own layer only.

### Reproducibility
- Each entity gets its own random number generator with a fixed, documented algorithm. Derive its seed from the run's master seed and the entity's lineage ID, never from thread timing.
- Parallel work must give the same results regardless of thread count or scheduling. Combine results in a fixed order.

### File formats
- The runtime format is node-relative. Standard VCF is for import and export only.
- The catalog build also produces a mapping table from Node ID and offset to GRCh38 chromosome, position and strand. Use it to convert in both directions. Because region nodes cover the whole genome, every variant can be mapped.
- VCF cannot hold everything (flags, counters, epigenetic state). Store those in a separate, versioned sidecar file next to the VCF.
- Checkpoints for resuming long runs use their own versioned binary format, separate from VCF.

### Abstractions are recorded tradeoffs
- Abstracting non-coding regions, regulatory logic and telomeres is a deliberate tradeoff against accuracy. Keep a list of every abstraction in the repo, with what it leaves out and how it is checked against published results.
- Do not add a new abstraction without asking the user first.

## Biology model (draft, v1: UV and human skin)

Status: a draft built from literature checks on 2026-12-22. It is expected to change. Numbers are left out on purpose until each one has a cited source, per the rules above.

### Scope
- Cell type in v1: epidermal keratinocytes (basal cells, differentiating layers, dead surface cells) in a small cluster with neighbors. Melanocytes, fibroblasts and immune cells come later. **[unverified: whether this is the right v1 scope, the user decides]**
- Genome: GRCh38, with optional individual variants imported from VCF.

### Cell states
- Resting, cycling (G1, S, G2, M), differentiating, senescent, apoptotic, cornified (terminal).
- Only basal cells divide. Cells that stop dividing move upward as they differentiate. **[search only]** (reviews PMC5797699, PMC3869281)
- Whether one slow-cycling stem population or stem cells plus transit-amplifying progenitors maintain the epidermis is still debated. Do not hard-code one model. Ask the user. **[search only]**

### UV exposure (user inputs: dose, spectrum, timeline, depth)
- UVB (about 290 to 320 nm) damages DNA mainly by forming cyclobutane pyrimidine dimers (CPDs) and 6-4 photoproducts at adjacent pyrimidines. **[checked]** (Pellacani et al. 2024, doi:10.1111/jdv.19677)
- UVA (about 320 to 400 nm) also produces CPDs in whole human skin, by a different mechanism, plus oxidative lesions such as 8-oxoguanine. In that study CPDs were more abundant than 8-oxoguanine, and UVA-made CPDs were removed more slowly than UVB-made ones. Do not model UVA as only indirect damage. **[checked]** (Mouret et al. 2006, doi:10.1073/pnas.0604213103)
- Skin protects well against UVB-induced lesions and only weakly against UVA, so depth attenuation must differ by wavelength. **[checked]** (same paper)
- Exact wavelength boundaries vary between sources. Record the one used.

### DNA damage response and repair
- Humans most likely lack photolyase, so UV lesions are repaired by nucleotide excision repair (NER), in two forms: global genome NER and transcription-coupled NER. **[search only]** (Li, Kim and Sancar 1993; PMC46516)
- 6-4 photoproducts are recognized with higher affinity and repaired faster than CPDs. Heavy damage can saturate repair so that 6-4 photoproducts hold up CPD repair. **[checked]** (Ye et al. 1999, doi:10.1016/s0921-8777(99)00022-1)
- Loss of XPC impairs repair of both lesions. XPA loss gives inefficient, not zero, repair, so xeroderma pigmentosum test cases must not assume repair stops completely. **[search only]**
- Without polymerase eta (POLH, as in XP-V), translesion synthesis across CPDs is error-prone. **[search only]**
- Signaling: damage activates p53, which can arrest the cell cycle (mainly G1/S) or push cells to apoptosis, and ATR responds to UV lesions in both dividing and resting keratinocytes. **[search only]** (PMC1868641, PMC6980238, PMC7651136)
- The role of p21 after UVB is disputed. Some studies report it falling, others rising, and it depends on cell type, p53 status and dose. Make this behavior a parameter with sources, not a fixed rule. **[search only]** (PMC3035101)
- Outcomes: repaired, arrest then repair, senescence, apoptosis, or a mutation fixed at the next division.

### Mutation signature (main accuracy check)
- UV mutations are mostly C>T at dipyrimidine sites, including CC>TT. In a high-purity dataset, 99.5% of C>T mutations were in dipyrimidine contexts. **[search only]** (COSMIC SBS7a to SBS7d, cancer.sanger.ac.uk/signatures/sbs/sbs7a/; Lindberg et al., PNAS 2019, PMC6789905, confirm the paper)
- Sun-exposed human eyelid skin carries about 2 to 6 somatic mutations per megabase per cell, with UV signatures, and 18 to 32% of normal cells carry a positively selected driver mutation. NOTCH1 and TP53 clones grow into patches. FAT1 selection is reported in a later 35-donor study. **[checked]** (Martincorena et al. 2015, doi:10.1126/science.aaa6806, abstract; later study: search only)
- Other genes proposed as drivers (NOTCH2, CDKN2A, PTCH1, RAS family) are **[unverified]**. Check against the paper's data before using them.

### Pathway priority
1. Tier 1: UV damage and repair, p53 signaling, cell cycle, apoptosis.
2. Tier 2: keratinocyte differentiation (NOTCH signaling and others, **[unverified]**), stem-cell self-renewal.
3. Tier 3: oxidative stress, inflammation, pigmentation, senescence.

### Dynamics
- Hybrid: random events for lesions, repair and mutation, and rate equations for smoother pathway activity. Adaptive time steps across very different timescales. **[unverified: method choice]**

### Tissue behavior
- Transit from the basal layer to the surface takes roughly one to two months depending on method and body site. Common figures are a bit over a month, or about 5 to 6 weeks in total, and it shortens after wounding. Make it adjustable and cite the value used. **[search only]** (PMC5797699, PMC3869281)
- Track lineage so clone sizes and clonal expansion can be reported.

### Telomeres and senescence
- Epidermal basal cells have telomerase activity, unlike dermal fibroblasts. **[search only]** (PNAS 1996, PubMed 8692840)
- Keratinocyte replicative limits can come from a p16INK4a-dependent mechanism that does not depend on telomere length. So a telomere counter alone must not decide senescence for keratinocytes. Model both. **[search only]**

### Outputs
- Lesion counts over time, repair kinetics, survival and death fractions, senescent fraction, mutation spectrum, clone sizes, and VCF export of each cell's changes.

### Validation targets
- Lesion yield per dose, repair rates by lesion type, the UV mutation signature, mutation burden and driver frequency in sun-exposed skin, and sunburn-cell responses.
- Repair-deficient cases (XPA, XPC, POLH) as tests, using the cautions above.

### Data sources and licenses (check again before bundling anything)
- GENCODE (gene models): v48 lists 19,435 protein-coding genes. **[checked]** (gencodegenes.org/human/stats)
- BioModels: CC0. **[search only]**
- Reactome: sources disagree on the exact license (CC BY 3.0 on one page, other licenses on another). Confirm on the current license page. **[search only]**
- SABIO-RK: terms found on an older site require a license for commercial use. Do not bundle its data in an Apache 2.0 release without checking. **[search only]**
- Not yet looked at: Ensembl regulatory build, tissue expression data, melanocyte biology.

### Out of scope for v1
- Hair follicles and glands, immune responses, blood supply, whole-body effects, other radiation types, drugs.

### Open questions for the user
1. Keratinocytes only in v1, or melanocytes too?
2. Flat layer of cells, or stacked layers?
3. How large a cluster (tens, thousands, more)?
4. Should users be able to set repair deficiencies such as XP?
5. Cell cycle length and turnover time fixed from literature, or adjustable?

## graphify

This project has a knowledge graph at graphify-out/ with god nodes, community structure, and cross-file relationships.

Rules:
- When graphify-out/graph.json exists, use the graph before your first grep, search or source-file read for a codebase question, and put this rule in every subagent prompt that explores code. For a precise structural lookup, run a terse `file:line` command — `graphify def NAME`, `graphify callers NAME` / `graphify callees NAME` (add `--depth 3` for callers of callers), `graphify chain FROM TO`, `graphify importers FILE`, `graphify tests NAME`, or `graphify outline FILE`; `callers` already cross-checks with rg, so do not grep again to confirm. Use `graphify query "<question>"` for a broad question about how a feature spans files. Read raw files only for the lines these commands point to. Use `graphify path "<A>" "<B>"` for relationships and `graphify explain "<concept>"` for focused concepts. When the answer is under a Markdown heading, `graphify section "<heading>"` prints that section's text, so the .md need not be opened. These return a scoped subgraph, usually much smaller than GRAPH_REPORT.md or raw grep output.
- If graphify-out/wiki/index.md exists, use it for broad navigation instead of raw source browsing.
- Read graphify-out/GRAPH_REPORT.md only for broad architecture review or when query/path/explain do not surface enough context.
- After modifying code, run `graphify update .` to keep the graph current (AST-only, no API cost).
- A committed graphify-out/graph.json is rewritten whole on every build, so a large diff to it in a pull request is expected. Do not flag it as churn or suggest skipping the graph rebuild or its hooks.
