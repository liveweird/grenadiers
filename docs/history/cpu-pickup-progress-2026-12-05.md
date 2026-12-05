# Committed pickup progress — 2026-12-05

## Native diagnosis and change

Source `827d2cfdd6073984cfc2176aace22482e989b782` adds a Pickup-only boolean preference for
strictly positive worst-branch progress during the three updates actually committed. It follows
both winning keys and precedes demolition/later upgrade credit. Mixed, zero/negative and
non-Pickup comparisons retain the previous ordering. Enumeration, charged work, survival checks
and admitted escapes are unchanged. See [ADR 0041](../decisions/0041-pickup-commitment-progress.md).

The first alcove fixture also favored a plant with modeled winning branches; it did not establish
a demolition-ranking defect. The corrected fixture moves the rival off that combat line and
explicitly ties terminal/winning scores at zero. With the old ordering, the public selector
plants East, physically places a bomb, and regresses pickup terrain cost 1,024→1,177 over three
native updates. The corrected selector instead physically collects the upgrade within 30 updates,
stays alive and reaches capacity two. A separately forced completed bent plant proves truthful
placement/history activation still produces RetainedEscape. This State harness does not claim
ordinary mailbox admission coverage.

Seven new core tests cover native collection, retained escape, all-branch progress, mixed branches,
fallback ranking, non-Pickup neutrality and winning preference. The causal RED log is
`target/cpu-goal58-investigation/native-causal-red.log` (SHA-256
`5380d3d26a29f07306c325cdbe62435a4818e76fe62fb4d7f5ff310bd7bb7dd4`). Its temporary old-order source
was not archived or hashed. To reproduce that ordering witness, move the new boolean field after
the existing raw-progress field, then defer the native test's score/projected-move assertions until
after applying its first held-three decision. The unchanged rival-(11,10) fixture must tie both win
keys at zero. Restore the accepted ordering afterward; the captured log is not a frozen RED binary.

## Public trace

Opt-in traces now expose recipient-visible pickup cells/kinds and actual evaluator collection
seat/cell/kind. A real Collector/native State test guards population. These fields never enter
controller observations or ordinary reports.

The instrumented pre-policy map-17 seat-two probe produces 45 bounded prefix windows, each with
exact shadow/replay, and reproduces the recorded timeout/physical-subset fingerprint. It shows a
range target, required escapes, two later hazard-free decisions that move farther by Manhattan
distance, another plant, and the opponent collecting that target. Search later collects a capacity
target. This does not prove a superior safe alternative existed or attribute the timeout to one
missed pickup. The private binary, source-diff identity and analysis are retained in
`target/cpu-goal58-investigation/`. This diagnostic build used the root Cargo target accidentally;
formal candidate checks and measurement use the required absolute shared cache.

## Frozen development comparison

Report `target/cpu-league-goal58-development.json`: 614,524,186 bytes, SHA-256
`aedb334f935b0f55278f75773ae67bff6def83c9299dcd62fb7c7726a6aba290`.
Frozen executable SHA-256: `d4c96e3a86de7f38e7d104f604c5d6e78f176a4c3aa1590aea7d3efcc575cd02`.
The unchanged wrapper uses the explicit Apple Python 3.9.6 interpreter for measurement and strict
recomputation. All 1,603 Rust files, nine inputs and actual executable bytes verify against Git.
The isolated release run took 156.578 seconds; Docker work started after completion.

All 192 reports validate; the complete summary recomputes from raw reports. All 96 reference-only
reports match retained best v1.3.55 outside four typed timing fields. Forty Search fingerprints
change, forming twenty pairs across simulation labels; these fingerprints do not prove tape identity.

| Opponent | Best v1.3.55 W/D/L | v1.3.58 W/D/L |
| --- | ---: | ---: |
| Hard70 | 2/28/2 | 0/32/0 |
| Standard62 | 4/28/0 | 6/26/0 |
| Reactive v2 | 4/28/0 | 0/28/4 |
| Combined | 10/84/2 | 6/86/4 |

Hard70 focal remains 30/56/10. Search collections increase 174→178 and bombs 1,678→1,730, but
non-exempt stationary updates increase 69,908→71,510. Unknown waits are 93,564/1,009,510 controllable
updates (9.268%, prior 8.985%); longest non-exempt span remains 51. The combined score difference
versus Hard70 is −0.093750, development map-clustered interval [−0.151899, −0.035601]. These are
known-map observations, not promotion evidence or complete resource/stall coverage. Preserve
v1.3.55 as best; neither later pickup variant is promoted and held-out seeds remain untouched.
The traced map-17 Hard70 case retains v1.3.57's timeout and physical-subset fingerprint; the
authored fixture improvement does not recover that lost win.

## Verification

Experimental core passes 166 tests in debug/release; final native/score focused checks pass seven
each. Server challenger passes 100 in each profile, nine intentional opt-in ignores. Strict
default and feature/all-target Clippy, rustfmt, executable repository checks and diff checks pass.
Three pre-existing default-build warnings were fixed with matching feature guards; no allowance
or coverage threshold changed. Proofs: `target/cpu-goal58-evidence.json`, `cpu-goal58-metadata.json`,
`cpu-goal58/` and `cpu-goal58-investigation/`.

Fresh release audits then found [GHSA-w3gc-668g-rf8f](https://github.com/advisories/GHSA-w3gc-668g-rf8f)
in both tooling graphs. Commit `2cae4473a4fa972777972e99b5ae2e70dac296aa` updates only the version,
tarball URL and integrity of dev-only cross-spawn 7.1.0→7.1.2 in both npm locks. The parent ranges
already permit it. Web HIGH/CRITICAL drops to zero (three moderate API-lint findings remain), and
E2E has zero vulnerabilities; Cargo deny passes. Fresh installs, the complete web gate (179 files,
7,473 tests; 95.37% line coverage and all configured floors), production build and E2E tooling gate
pass. No Rust/build input used by the frozen CPU measurement changed, so its evidence is reused.

## Accepted runtime artifact

Linux Rust 1.99.1 passes core experimental 166, server challenger 100/nine ignored and finite-wait
witness seven on the measured Rust source. The production image was rebuilt after the npm lock
patch from `2cae4473a4fa972777972e99b5ae2e70dac296aa`; native Linux evidence is reused because all
Rust/Cargo inputs match the measured source. Image ID:
`sha256:5282f8f44035881000ed21d6aeff60083c0a3df4c8f937d73ed423d56f6303e9`.
Config digest: `sha256:09bb0360a4686e3fe9789d3216cd8956b36da0002fb594f37b81de4827683e80`.
Server SHA-256: `9ff0fb7d0ba9979ced21f0957c8b3787773c7a20408eedad0cb56fb54a948c93`.

The final preview returns API health/readiness JSON ok/HTTP 200 and all eleven assets match
v1.3.57. Independent actual image, executable, saved config digest and scan RootFS checks match.
Pinned Trivy 0.74.0 passes the configured zero-fixable-HIGH/CRITICAL gate. An additional unfiltered
scan reports 16 HIGH and one CRITICAL finding, all without fixed versions, and zero secrets;
its exit-one report is retained separately. The initial interpretation of this extra scan as a
release-gate failure was corrected against the unchanged CI configuration. No exception was added.
Debian's [zlib vendor record](https://security-tracker.debian.org/tracker/CVE-2023-45853) marks the
bookworm MiniZip source finding ignored because that vulnerable component is not built.

Browser/Kubernetes coverage is reused from v1.3.56 for unchanged client/default-policy/transport
and deployment behavior; these are not newly run v1.3.58 browser/Kubernetes tests. Temporary
previews and the independent image export were removed. Final proofs:
`target/cpu-goal58-acceptance.json`, `cpu-goal58-identity.json` and `cpu-goal58-runtime/`.

Current priorities belong only in the [backlog](../../BACKLOG.md#single-player).
