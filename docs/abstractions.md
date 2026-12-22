# Abstractions

This file lists every abstraction in the simulation, what it leaves out, and how it is checked against published results. A new entry needs the project owner's approval first.

No simulation code exists yet, so none of these is implemented.

| Abstraction | What it leaves out | How it is checked | Status |
| --- | --- | --- | --- |
| Non-coding regions are represented as region nodes and are not scanned linearly | A linear scan of non-coding sequence | Not decided yet | Planned |
| Regulatory logic is a sparse rule matrix or lookup graph between nodes | Any regulatory behaviour not expressed as a rule or link between nodes | Not decided yet | Planned |
| Telomere degradation is tracked as numeric counters | Any telomere detail beyond the counter value | Not decided yet | Planned |
