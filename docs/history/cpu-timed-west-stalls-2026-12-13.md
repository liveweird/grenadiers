# Stationary movement after the map 17 timed West exit

The [timed West trial](cpu-retained-contact-timed-west-2026-12-13.md) left the
original tile nine updates earlier. Both matches timed out at 10,800 updates
with the same opponent and starting board. This capture reconciles their
full-match movement and inspects the longest later stall in the timed West run.

A stationary update counts when the actor begins alive and unfrozen, has
an admitted directional input, and keeps the same position. The reconstruction
uses the native input drain at the end of one update and applies it on the next.

| Stationary movement | Control | Timed West |
| --- | ---: | ---: |
| Through update 1998 | 54 | 54 |
| From update 1999 | 28 | 45 |
| Full match | 82 | 99 |
| Full-match spans | 27 | 32 |

The 54 early updates match exactly by update, position and direction. The
later trajectories have no matching stationary updates by that measure. The
extra 17 updates are a net difference over the whole trajectory. For example,
the timed West run has eight South updates at position `(1536,4800)` where
the control has zero, and skips the control's nine East updates at
`(11968,3584)`.

## The South stall at updates 2714–2721

The actor moves South at update 2713 and reaches `(1536,4800)` in tile
`(1,4)`. Its footprint extends 320 units ahead, exactly to the north edge
of tile `(1,5)` at 5120. That tile remains a soft block without a bomb or
rival on it. The rival stays at `(9,10)` and the capture shows no active
flames during the stall.

Ordinary Search selects a South plant and escape at update 2662. Bomb 21
is placed at `(1,1)` and is due at 2842. All six modeled branches for the
selected program already score at `(1536,4800)`, the eventual contact
position. Search then accepts the same South escape at 2713, 2716 and 2719
without evaluating fresh roots. The scheduled Stop tail starts at 2722.
The timed West override ended at the original corridor exit at 2010. The
South renewal is a separate contact on the trajectory after that exit.

This gives a specific state for testing whether a retained escape can take
another safe route once its movement is exhausted. A useful replay probe
would require physical progress and safety through the original retirement
at 2884. This capture evaluates the executed route. Keep the existing control
for development comparisons.

## Reproduction

Apply the [stall audit delta](fixtures/retained-search-timed-west-stall-audit.patch)
after the [timed West stage](cpu-retained-contact-timed-west-2026-12-13.md#reproduction).
The delta changes two test files and preserves 2,863 files. Build the server
library tests with Rust 1.99.1 and `cpu-experiments`. Run
`selected_timed_west --ignored --nocapture`. The three tests verify ordinary
input admission, exact shadow and Replay43, and the original physical
fingerprints `feb05f019e19248b` and `99dfb367a5118507`. The focused test
emits the plant, modeled endpoints, renewals and observed contact for inspection.

Local evidence is under `target/cpu-timed-west-stall-audit/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-timed-west-stall-audit-canonical` | `27dec4e00485b91341558df6afb50027921cc327e5daa9ef4cbb873a0ed3399a` |
| `source-proof.json` | `213fe3c2cfb4dda33766ef0cad7a50e2158dd3686da4d8bf2efedb28e17aa552` |
| `build-origin.jsonl` | `1cfccf820a2d5af34fd64c38399d4389cec514a20868d20a2caa2884f9b967f8` |
| `canonical.stdout` | `f3aed2f811c3136c3a078bdd60c044cf42312244605c447c0cc0ccd6e81e87d7` |
