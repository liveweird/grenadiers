# Full-footprint reference control — 2026-12-06

## Separate experimental decision

The [v1.3.74 control](cpu-owned-bomb-skill-2026-12-06.md) remains failed and stopped at its
frozen source. Its first positive entered a target tile but retained approximately 76 units
of footprint overlap with the old row. No later v1.3.74 cases or conditional training-map
preflight are executed.

Architectural review accepts a distinct successor hypothesis: an observation-conditioned
reference control can witness the unchanged task after measuring full-footprint clearance.
New labels alone would not satisfy the prior stop rule. The new contract changes the control
algorithm, keeps the old failure, and explicitly reuses idle negative patterns under its own
manifest. It permits one new, independently reviewed and source-frozen invocation.

`owned-bomb-clearance-control-v1` reads actual public positions under the fixed
`m1-public-footprint-v1` geometry. It checks unique integer decoding, actor-plane agreement,
body/corridor bounds and the exact tangency threshold. Before clearance it requests the
declared perpendicular program, up to three times; afterward it idles and rechecks clearance.
The [bridge contract](../game/cpu-learning-bridge.md#full-footprint-reference-control) owns
the details; [BACKLOG.md](../../BACKLOG.md#single-player) owns work status.

Task reward, observer, native prefix, 3177/25 ABI, legacy trainers and live Hard70 are unchanged.
No policy, optimizer step, model checkpoint, new training allowance or held-out use is included.
Geometric clearance certifies separation from spawn cell `(1,1)` only; the native lifecycle
witness must still be measured separately. No killing-source or playing-strength claim follows.

## Verification

Verified source: `00f8eea95c85033ff932f3d03aa3afbaaa938fa3`.
All 131 optional Python tests pass on Python 3.12.14 in 1.912 seconds; the focused successor
suite has fourteen tests. Repository, line-limit and diff gates pass. Independent source
review is clear. Review corrected report acceptance of internally consistent out-of-corridor
evidence and added a regression distinguishing current from previous history frames.
Exhaustive integer-coordinate round trips cover both board axes. Shared orchestration preserves
the prior CLI defaults, observer, reward and ABI without duplicating the native collection loop.

## Single native invocation

All four fixed cases pass on development map 11, simulation 101/opponent 31, using the same
native source `402bf31131093332566cf51907a2d88553e83e78` and binary SHA-256
`e4be65bd709faa81056e868b1368e5979c2a3c5c7ebf3bf5febef970dfb0d4fa`.

| Case | Running updates | Primitive exchanges | Task outcome | Returned reward | Native outcome |
| --- | ---: | ---: | --- | ---: | --- |
| East positive | 252 | 84 | Success | 0.985074875 | Unresolved |
| East idle negative | 217 | 73 | Native loss | -1 | Loss |
| South positive | 252 | 84 | Success | 0.985074875 | Unresolved |
| South idle negative | 217 | 73 | Native loss | -1 | Loss |

Both positives select three escape programs. At native update 108, their measured centers
are `(1536,2752)` and `(2752,1536)`, with clearance margin 384 and orthogonal margins 192.
They remain clear while idling. Own count first reaches zero at 219; the completed boundary
at 252 provides 33 zero-count updates and raw task reward 1, discounted at offset three.
Both negatives retain no clearance/lifecycle credit; their final one-update primitive produces
the correct offset-zero loss penalty. Native-ending vectors remain stale and are not used to
establish survival. The positive/control pairs have equal retained public prelude records.

Totals are **938 running updates, 314 primitive exchanges/reservations and 56 policy steps**.
All four native sessions finalize exact shadow/Replay43 with empty queues and return code 0.
The parent exits 0 after 0.26707108397386037 seconds, without timeout or remaining group kill.
The 360-update case cap and 480-exchange/120-second overall bounds remain unchanged.

Independent review verifies worker/progress/report agreement, all nineteen executed Python
hashes and the native bytes. A separate stdlib-only audit compares Python bytes to the named
Git commit and reconstructs decisions, integer coordinates, footprint margins, observer state
and exact rewards. Raw actor-plane arrays are not retained: the audit compares emitted
plane-derived cells with coordinates and frozen decoder identity, rather than replaying raw
plane extraction. This is the bounded diagnostic contract, not raw-feature archival.

Artifacts are under `target/cpu-clearance-control75/measurement/`; report SHA-256 is
`02ea65ecf92699f3c1791bbc0d8e670ecfe583932deef16e9e3a914a46f2eed0`.
The worker/progress/audit hashes are retained alongside it. No retry or additional native
measurement follows this invocation. This establishes reference-control/task conformance on
these fixtures, not training-cohort support, learned cue use, general safety or match strength.

## Runtime acceptance

Accepted Linux arm64 image:
`sha256:4591fd1cfe637e6faf69b89ba50e3f60c8f219aefb8b29420cc5ef7e056526a0`.
Server SHA-256: `df38ec7d1848993f635d3cdfd2a62091d5a3793f1b5b2290a936fbf461867eaf`.
The fresh production build and hardened non-root preview pass health/readiness and all eleven
asset comparisons with v1.3.74. Pinned normative Trivy reports zero fixable HIGH/CRITICAL;
the full scan retains sixteen HIGH and one CRITICAL unfixed vulnerabilities and zero secrets.

Compose on localhost:8085 uses the exact image with diagnostics enabled. Deployed image,
server bytes, health/readiness and all eleven assets match acceptance; v1.3.74 remains available
for rollback. The owned preview, source archive and extraction containers are removed.
Logs/exported assets remain under `target/cpu-clearance-control75-runtime/`; deployed proof
is `target/cpu-clearance-control75-deployed.json`.

Unchanged Rust/Linux, dependency, frontend/browser and Kubernetes evidence is reused from
v1.3.74. The supported macOS Python environment verifies optional tooling; no Linux
Gymnasium/PyTorch validation, optimizer run, training allowance or live AI improvement is claimed.
