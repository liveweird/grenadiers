# Canonical training-fixture support — 2026-12-06

## Distinct hypothesis

The [accepted full-footprint control](cpu-clearance-control-2026-12-06.md) establishes the
unchanged lifecycle task on fixed development fixtures. This separately adopted, architect-reviewed
preflight asks whether it is supported on canonical `trainingMaps[0] == 80`. It selects the first
member before observing the result and permits no search for a convenient map.

The earlier cohort proposal conditioned on v1.3.74's failed two-move control stays cancelled.
This new `owned-bomb-training-support-v1` manifest uses the accepted clearance controller,
objective, geometry, prefix, reward and ABI. The [bridge contract](../game/cpu-learning-bridge.md#first-training-fixture-support-preflight)
owns its invariants; [BACKLOG.md](../../BACKLOG.md#single-player) owns work status.

The canonical cohort SHA-256 is
`bc231d1f0dcde53fd775a7157af3ef28a4ee4bb827793e6f15767f109607b525`.
The accepted prerequisite is source `00f8eea95c85033ff932f3d03aa3afbaaa938fa3`, report SHA-256
`02ea65ecf92699f3c1791bbc0d8e670ecfe583932deef16e9e3a914a46f2eed0`, and independent audit
SHA-256 `9b10f88474796ad48ec46b8aab43047e13cd7d24c40168092723ea8cd6dcb32a`.

The fixed map-80 matrix reuses the four positive/idle-negative patterns under new training-support
case IDs, with simulation 101/opponent 31 and the same 360/480/120 bounds. It changes no live
AI or learned model. No optimizer, new allowance, held-out map or map-11 rerun is included;
support on one training fixture cannot establish cohort-wide validity or playing strength.

## Verification

Verified source: `e69e544869af7fe7d73359f7f2430d35cdb42bdc`.
All 137 optional Python tests pass on Python 3.12.14 in 1.842 seconds; repository, line-limit
and diff gates pass. Independent source review is clear. Review removed test dependence on
ignored local evidence and added a fake execution of the actual shared runner, checking
effective reset seed, base environment arena tuple and emitted row for defaults 11 and 80.
The accepted controller, observer, task wrapper, program executor and ABI remain unchanged.

## Single native invocation

All four fixed map-80 cases pass with the accepted native binary and clean shadow/Replay43
finalization. Positive east/south each consume 252 running updates and 84 primitive exchanges;
both witness zero count from 219 and succeed with raw reward 1 and returned reward 0.985074875.
The east controller selects two escapes; the south selects three. Both negatives idle, lose at
217 after 73 exchanges, receive reward -1, and retain no clearance/lifecycle credit.

Totals are **938 running updates, 314 exchanges/reservations and 56 policy steps**. Both
positive/control pairs have equal retained public prefixes. All sessions close nonbroken with
return code 0; the parent exits 0 after 0.2659249590069521 seconds without timeout or remaining
group kill. No map-11 rerun, additional training map, retry or optimizer follows.

Independent review verifies worker/progress/report agreement, all twenty-two Python hashes,
the native binary, canonical cohort bytes/first member/disjointness and prerequisite report/audit
bytes. The task contract and behavioral-source hashes match accepted v1.3.75. A separate
stdlib-only audit binds current Python/cohort bytes to Git and reconstructs every controller
decision, geometry margin, observer transition and task reward from bounded public records.
Raw actor planes are not retained; emitted cells rely on the frozen decoder as documented
in the prior control record. Actual reset routing is source-verified and covered by the fake
transport regression; this artifact is not a full raw-transport archive.

Artifacts are under `target/cpu-training-support76/measurement/`; report SHA-256 is
`c1b8bf833a0558194b99e69ad310e86a2a10237fba1aef4c95944c48e9b56022`.
Worker/progress/audit hashes are retained alongside it. This establishes support on the selected
first training fixture only; no learned cue use, generalization, match strength or remaining
historical training allowance is established.

## Runtime acceptance

Accepted Linux arm64 image:
`sha256:9f0180cd56d94426ca4f60030cd16048c8ee3c42d18f13323bf339fffaf33488`.
Server SHA-256: `82060732f691f948540686f086fb53133254eb391081d300910cf2572d3a549b`.
The fresh production build and hardened non-root preview pass health/readiness and all eleven
asset comparisons with v1.3.75. Normative pinned Trivy has zero fixable HIGH/CRITICAL;
the full scan retains sixteen HIGH and one CRITICAL unfixed vulnerabilities and zero secrets.

Compose on localhost:8085 uses this exact image with diagnostics enabled. Deployed image,
server bytes, health/readiness and all eleven served assets match acceptance; v1.3.75 remains
available for rollback. Owned preview, source archive and extraction containers are removed.
Evidence remains under `target/cpu-training-support76-runtime/` and deployed proof
`target/cpu-training-support76-deployed.json`.

Unchanged Rust/Linux, dependency, frontend/browser and Kubernetes evidence is reused from
v1.3.75. Optional Python checks use the supported macOS environment; no Linux Gymnasium/PyTorch
validation or policy optimizer work is claimed. Live Hard70 and legacy trainers remain unchanged.
