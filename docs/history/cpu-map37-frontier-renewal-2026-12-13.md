# Same-direction frontier renewal increases downstream stalls

The [checkpoint diagnosis](cpu-map37-frontier-checkpoints-2026-12-13.md)
showed that the first quiet-frontier pulse remained renewable, but the
experimental selector excluded its committed direction. The opt-in rule now
selects a perpendicular root initially and checks that same direction at
each renewal. Each renewal uses the existing score, endpoint, exposure,
work, fair-observation, receipt, progress, safety and four-pulse limits.

## Four accepted pulses reach the adjacent cell

The frozen map-37 Search seat-Two match selects East at execution 1969 and
renews East at 1972, 1975 and 1978. Every decision attempts all eight roots,
keeps the first four tactical score fields at least equal to the ordinary
winner and satisfies the existing endpoint and exposure checks. The
observation at tick 1980 places the actor in `(9,11)`. The decision for
execution 1981 closes the attempt as `originExited` and scores a modeled
demolition opportunity.

## The full match regresses

The correction changes the physical fingerprint from inactive
`339a128376c058e0` to `90a1b183166d1285`. Both arms remain timeout draws with
10,800 running updates, exact shadow and Replay43, empty pending queues and no
outstanding controllers. The corrected arm increases non-exempt
stationary updates from 70 to 127 (81.4%), reduces known-directional updates
from 9,386 to 6,008 and increases witnessed `searchRetainedTail` updates from
825 to 4,449. The same binary's inactive root-ranking selector passes.

The early exit clears the focused continuation check. The full match fails
the material stall criterion, so evaluation ended at the focused pair.

## Reproduction

Apply the [renewal patch](fixtures/retained-search-quiet-frontier-renewal.patch)
to `target/cpu-map37-checkpoint-diagnosis/source`. The delta changes three
files and preserves 2,856 files byte for byte. Build the server
library tests in release mode with Rust 1.99.1 and `cpu-experiments`, then run
the ignored exact selector ending in
`map37_checkpoint_diagnosis::selected_map37_checkpoint_diagnosis`. Run the
same immutable binary's exact inactive `map37_frontier_ranking` selector as
the control.

| Evidence | SHA-256 |
| --- | --- |
| Archive patch | `6853314a7a752235ba581ce51cc1943c66435d83022464fb4fc30afce5f68371` |
| Source proof | `7435b7f3d58cc2fd39bc22c499d0bda3030d45aa31231f0c977aaedbc899401c` |
| Source manifest | `8e663f479161f96cc839835bd98c44af9d057b8ae76771af1cbf1ebfbf688d90` |
| Release build record | `11308e10ea2e6d0e5265d155c584e7876cfc7d088441bbf6f3a0b0c9a82abc4e` |
| Immutable server executable | `a1c7e606e8e007326da9dcc84a347c23a7462cebebb0813cfdc0a27141984d59` |
| Focused release log | `269a55c6f0e4d6ac0e19558235f0b194edc09eb2cf2fe9fa04467adf85dfd8dd` |
| Inactive release log | `f66232cc0d543f6e415aa92cee4c6771028adc28ba5e984fd7f807992d2d297f` |
| Compact evidence | `8e7d23e3f3063616051ee40c2071178f1141d550391f1dced886f0167eb6f255` |
