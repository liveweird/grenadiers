# Isolated map-23 rival-stop resource sample

The exact [rival-stop development executable](cpu-map41-rival-stop-2026-12-12.md#verification-and-reproduction)
ran the same 12 map-23 Search cases with the displacement guard alone and
with the additional rival-stop check. All 12 paired physical fingerprints,
outcomes and update counts match. Each partition has 129,188 running updates
and 43,064 Search decisions. Reports match their saved counterparts after
excluding only the four elapsed-time fields.

## Isolated process runs

Each row is a fresh Rust test process spawned by the existing
[fresh launcher](../../scripts/cpu_memory_isolation.py) on Darwin arm64.
The processes ran serially with one test thread and no concurrent Cargo build.
Peak RSS covers the whole child, including the test runner, both players,
match state, replay checks and report serialization.

| Order | Mode | Wall seconds | Peak RSS bytes |
| ---: | --- | ---: | ---: |
| 1 | Displacement | 17.716 | 25,198,592 |
| 2 | Combined | 18.453 | 25,247,744 |
| 3 | Combined | 11.853 | 25,542,656 |
| 4 | Displacement | 12.146 | 25,886,720 |

Search charges 1,597,143,474 work units with the displacement guard and
1,597,339,194 with both guards, a difference of 0.0123%. The within-mode
wall time ranges exceed the difference between medians. These runs give a
matched sample for the incremental check on map 23. Resource acceptance
still needs a qualifying subject, approved coverage and thresholds. See the
[resource contract](../game/cpu-resource-assessment.md).

## Reproduction

Use the executable with SHA-256
`34fa01ea2e6dfe7dfa4ac6b16a138171ccf61d91e00d890b4a6a8f1b3558fc99`.
Under `game::rooms::roster_owner::cpu_challenger::league::move_progress_development_tests::`,
run `selected_move_progress_development_map_23` for displacement and
`selected_rival_stop_development_map_23` for combined with
`--exact --ignored --nocapture --test-threads=1`. Use separate launcher
children and the order in the table. The Python 3.9.6 launcher uses `wait4`
for the child's peak RSS. An output-formatting error after the fourth sample
was recovered by reading the four successful launcher records and repeating
report validation. The recovered artifact contains the measured child wall
times and RSS, with start timestamps absent.

Local evidence is in `target/cpu-resource-rival-stop/`. The validated
measurement SHA-256 is
`d1ca9fc061b42a6ca8e141e62dd548dc643c7ea7ddfa8aed1c1a2f8210bfe187`.
