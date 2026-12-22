# Biology model (draft, v1: UV and human skin)

Status: a draft built from literature checks on 2026-12-22. It is expected to change. Numbers are left out on purpose until each one has a cited source, per the rules in `CLAUDE.md`.

## Scope
- Cell type in v1: epidermal keratinocytes (basal cells, differentiating layers, dead surface cells) in a small cluster with neighbors. Melanocytes, fibroblasts and immune cells come later. **[unverified: whether this is the right v1 scope, the user decides]**
- Genome: GRCh38, with optional individual variants imported from VCF.

## Cell states
- Resting, cycling (G1, S, G2, M), differentiating, senescent, apoptotic, cornified (terminal).
- Only basal cells divide. Cells that stop dividing move upward as they differentiate. **[search only]** (reviews PMC5797699, PMC3869281)
- Whether one slow-cycling stem population or stem cells plus transit-amplifying progenitors maintain the epidermis is still debated. Do not hard-code one model. Ask the user. **[search only]**

## UV exposure (user inputs: dose, spectrum, timeline, depth)
- UVB (about 290 to 320 nm) damages DNA mainly by forming cyclobutane pyrimidine dimers (CPDs) and 6-4 photoproducts at adjacent pyrimidines. **[checked]** (Pellacani et al. 2024, doi:10.1111/jdv.19677)
- UVA (about 320 to 400 nm) also produces CPDs in whole human skin, by a different mechanism, plus oxidative lesions such as 8-oxoguanine. In that study CPDs were more abundant than 8-oxoguanine, and UVA-made CPDs were removed more slowly than UVB-made ones. Do not model UVA as only indirect damage. **[checked]** (Mouret et al. 2006, doi:10.1073/pnas.0604213103)
- Skin protects well against UVB-induced lesions and only weakly against UVA, so depth attenuation must differ by wavelength. **[checked]** (same paper)
- Exact wavelength boundaries vary between sources. Record the one used.

## DNA damage response and repair
- Humans most likely lack photolyase, so UV lesions are repaired by nucleotide excision repair (NER), in two forms: global genome NER and transcription-coupled NER. **[search only]** (Li, Kim and Sancar 1993; PMC46516)
- 6-4 photoproducts are recognized with higher affinity and repaired faster than CPDs. Heavy damage can saturate repair so that 6-4 photoproducts hold up CPD repair. **[checked]** (Ye et al. 1999, doi:10.1016/s0921-8777(99)00022-1)
- Loss of XPC impairs repair of both lesions. XPA loss gives inefficient, not zero, repair, so xeroderma pigmentosum test cases must not assume repair stops completely. **[search only]**
- Without polymerase eta (POLH, as in XP-V), translesion synthesis across CPDs is error-prone. **[search only]**
- Signaling: damage activates p53, which can arrest the cell cycle (mainly G1/S) or push cells to apoptosis, and ATR responds to UV lesions in both dividing and resting keratinocytes. **[search only]** (PMC1868641, PMC6980238, PMC7651136)
- The role of p21 after UVB is disputed. Some studies report it falling, others rising, and it depends on cell type, p53 status and dose. Make this behavior a parameter with sources, not a fixed rule. **[search only]** (PMC3035101)
- Outcomes: repaired, arrest then repair, senescence, apoptosis, or a mutation fixed at the next division.

## Mutation signature (main accuracy check)
- UV mutations are mostly C>T at dipyrimidine sites, including CC>TT. In a high-purity dataset, 99.5% of C>T mutations were in dipyrimidine contexts. **[search only]** (COSMIC SBS7a to SBS7d, cancer.sanger.ac.uk/signatures/sbs/sbs7a/; Lindberg et al., PNAS 2019, PMC6789905, confirm the paper)
- Sun-exposed human eyelid skin carries about 2 to 6 somatic mutations per megabase per cell, with UV signatures, and 18 to 32% of normal cells carry a positively selected driver mutation. NOTCH1 and TP53 clones grow into patches. FAT1 selection is reported in a later 35-donor study. **[checked]** (Martincorena et al. 2015, doi:10.1126/science.aaa6806, abstract; later study: search only)
- Other genes proposed as drivers (NOTCH2, CDKN2A, PTCH1, RAS family) are **[unverified]**. Check against the paper's data before using them.

## Pathway priority
1. Tier 1: UV damage and repair, p53 signaling, cell cycle, apoptosis.
2. Tier 2: keratinocyte differentiation (NOTCH signaling and others, **[unverified]**), stem-cell self-renewal.
3. Tier 3: oxidative stress, inflammation, pigmentation, senescence.

## Dynamics
- Hybrid: random events for lesions, repair and mutation, and rate equations for smoother pathway activity. Adaptive time steps across very different timescales. **[unverified: method choice]**

## Tissue behavior
- Transit from the basal layer to the surface takes roughly one to two months depending on method and body site. Common figures are a bit over a month, or about 5 to 6 weeks in total, and it shortens after wounding. Make it adjustable and cite the value used. **[search only]** (PMC5797699, PMC3869281)
- Track lineage so clone sizes and clonal expansion can be reported.

## Telomeres and senescence
- Epidermal basal cells have telomerase activity, unlike dermal fibroblasts. **[search only]** (PNAS 1996, PubMed 8692840)
- Keratinocyte replicative limits can come from a p16INK4a-dependent mechanism that does not depend on telomere length. So a telomere counter alone must not decide senescence for keratinocytes. Model both. **[search only]**

## Outputs
- Lesion counts over time, repair kinetics, survival and death fractions, senescent fraction, mutation spectrum, clone sizes, and VCF export of each cell's changes.

## Validation targets
- Lesion yield per dose, repair rates by lesion type, the UV mutation signature, mutation burden and driver frequency in sun-exposed skin, and sunburn-cell responses.
- Repair-deficient cases (XPA, XPC, POLH) as tests, using the cautions above.

## Data sources and licenses (check again before bundling anything)
- GENCODE (gene models): v48 lists 19,435 protein-coding genes. **[checked]** (gencodegenes.org/human/stats)
- BioModels: CC0. **[search only]**
- Reactome: sources disagree on the exact license (CC BY 3.0 on one page, other licenses on another). Confirm on the current license page. **[search only]**
- SABIO-RK: terms found on an older site require a license for commercial use. Do not bundle its data in an Apache 2.0 release without checking. **[search only]**
- Not yet looked at: Ensembl regulatory build, tissue expression data, melanocyte biology.

## Out of scope for v1
- Hair follicles and glands, immune responses, blood supply, whole-body effects, other radiation types, drugs.

## Open questions for the user
1. Keratinocytes only in v1, or melanocytes too?
2. Flat layer of cells, or stacked layers?
3. How large a cluster (tens, thousands, more)?
4. Should users be able to set repair deficiencies such as XP?
5. Cell cycle length and turnover time fixed from literature, or adjustable?
