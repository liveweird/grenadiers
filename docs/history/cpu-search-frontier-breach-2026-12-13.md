# Search multi-block frontier breach observation

The preceding [single-block observation](cpu-search-frontier-bridge-2026-12-13.md)
found no direct bridge in its 54 eligible map 11 and map 31 passes. This separate,
archive-only opt-in diagnostic asks whether a route through one or more visible
destructible blocks connects a reachable frontier approach to the rival.

One rival-origin weighted field traverses observed floor and visible soft blocks,
but never solid terrain. It minimizes soft-block count first, walking length
second, with cell-order ties. A bounded scan considers only open approaches
reachable in the already-paid own terrain field and names the adjacent first
barrier. Setup input counts, heap pops, neighbor work and scans are charged as
abstract deterministic work units to a separate audit budget made from the unused
portion of the 65,536-unit decision allowance. The diagnostic never changes the
proposal, continuation, production work accounting or game.

## Focused observation

Both fixed cases found a static route at every eligible pass without exhausting
the audit budget. Controls and diagnostic runs retained exact physical trajectory,
decisions, admissions, controller work, shadow and Replay43.

| Arena | Eligible / offers | First barrier | Open approach | Breaches / full steps | Target relationship | Diagnostic work / skips |
| --- | ---: | --- | --- | ---: | --- | ---: |
| 11 | 6 / 6 | `(13, 9)` | `(13, 10)` | 9 / 22 | same as control | 7,908 / 0 |
| 31 | 48 / 48 | `(1, 4)` | `(1, 3)` | 10 / 22 | different from control `(2, 1)` | 57,588 / 0 |

The full step count includes the edge from the open approach into the first
barrier. Map 31 differed on 45 of 48 eligible targets; map 11 differed on none.
The physical fingerprints stayed `cd538b88e80de304` and `4d24da5592552420`, and
both cases remained timeout draws. This establishes static, visible multiblock
routes in these fixed observations. It does not show that ordinary root evaluation
can produce or safely execute the named demolition sequence.

## Verification and reproduction

Eight focused release tests cover the preceding single-block behavior plus a
two-soft-block route and its first barrier, an impenetrable solid wall, selection
of a feasible breach over a nearer dead-end, bounded work exhaustion, and a
zero-allowance setup refusal. Apply the
[zero-context delta](fixtures/retained-search-frontier-breach.patch) after the
frontier-bridge stage, build with Rust 1.99.1 and `cpu-experiments`, and run ignored
selector `selected_frontier_breach_diagnosis_maps_11_31`. Immutable evidence is
under `target/cpu-frontier-breach-diagnosis/`.

| Evidence | SHA-256 |
| --- | --- |
| Release server libtest | `cd6e29be3336da152ddf45334ae679721c0b2b6bc4c954cc896cfd24ddba86db` |
| Release core libtest | `64ae85c08bbd389e05f80459fa8537eaa6fada18edcdcccc3a5111d471f8bf89` |
| Maps 11/31 stdout | `a8dcaacb5a2b358a420631294421523f26bd113796d6d3ab6efee685c70add23` |
| Server Cargo JSON | `5e72b1dce584c96d7a41942e652ad89ac7abd4bfa09c2a3759da9b0d81358ff3` |
| Core Cargo JSON | `785aede37c3a111621860740de3d43c18762e4d5aa19d7c991421b589a3ebebc` |
| Source proof | `316013f80a89fc0aa41db92aa9fcee26657db150a39afa70e1e35d80abe7b9aa` |
| Frozen delta | `9aa7b8df79920b1f0cf4dd77c21a4601137c6ac8085e6a13ce57f9db83415c55` |
