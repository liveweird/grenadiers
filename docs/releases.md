# Releases

Planned release scope and work status live in the [backlog](../BACKLOG.md).
The [implementation plan](game/implementation-plan.md) defines the release checklist and future tracks.
A completed milestone is verification evidence; a release exists only after its tested commit
is tagged and its artifacts are published intentionally.

## Release verification policy

For this single-maintainer project, local checks are as authoritative as equivalent remote
checks. Ship the tested source and reuse its verified artifacts. Remote checks are required only
when they add coverage not exercised locally; a tag pointing at an already verified commit does
not require another complete suite.

Record the version, tested commit, applicable checks and outcomes, runtime environment and image
digest in the release notes. Confirm the tag targets the intended commit and check health,
readiness and the served artifact after deployment. Repeat affected checks when inputs change;
do not require separate full push, PR, master and tag runs or elaborate new proof packages for
each feature. Historical release records retain their original evidence and requirements.

The configured image vulnerability gate is zero **fixable** HIGH/CRITICAL findings, matching
`.github/workflows/ci.yml`: pinned Trivy with `--scanners vuln --severity HIGH,CRITICAL
--ignore-unfixed --exit-code 1`. A filtered zero is not a claim that the full scan has no
findings. Record unfiltered findings separately when collected; do not silently change the
gate or introduce advisory exceptions to make a release pass.

## Version ownership

Use Git tags `vMAJOR.MINOR.PATCH` for the combined server/web product. Cargo workspace package
versions track the next product candidate; keep the local
`grenadiers-core` dependency version aligned when changing them. Private npm package versions
remain `0.0.0`: they are build inputs and are not separately published or product release IDs.
The WebSocket `protocolVersion` is an independent compatibility contract, not a release number.

Each shipped feature PR bumps the product version and records its scope in `CHANGELOG.md`.
Use patch releases for bounded engineering increments; historical milestone labels are preserved
in the [plan archive](history/implementation-plan.md). Keep PRs focused on one behavior and its tests. Merge passing,
independently reviewed candidates. Publish stable tags for accepted milestones and label previews
as prereleases.
The repository gate checks that both local Cargo packages and their dependency agree.

### Release preparation helper

Stage the candidate notes under `CHANGELOG.md`'s Unreleased heading. Set `NEXT_VERSION` to the
chosen newer product version and `RELEASE_DATE` to its `YYYY-MM-DD` date, then preview:

```sh
node scripts/prepare-release.mjs --version "$NEXT_VERSION" --date "$RELEASE_DATE"
```

The default is a dry run. Add `--write` only after reviewing the plan; it updates the Cargo
workspace and local-package lock versions, then moves the Unreleased notes into the requested
dated release while retaining an empty Unreleased section. It does not run checks or perform
Git, tag, publish, or network operations. Run the applicable release checks separately.

## Candidate checklist

1. Update package metadata, lockfiles, contracts, and affected documentation intentionally.
2. Run the complete [release checklist](game/implementation-plan.md#release-checklist), including
   coverage, dependency audits, the image scan, real browser scenarios, and Compose/Kubernetes
   runtime checks. Record commands, results, image identity, and limitations in
   [verification.md](verification.md).
3. Obtain independent review of substantive changes. Commit a focused candidate and rerun
   affected checks if the reviewed source changes.
4. When publishing is authorized, tag that tested commit and promote the exact tested image;
   avoid rebuilding an unverified replacement under the release tag. Include supported rules,
   preview limits, and upgrade notes in the release notes.

## Current release distribution

Current releases publish source tags and GitHub release notes. Version 1.0.0 is the first stable
game milestone. Accepted image IDs identify locally tested artifacts; no production registry
or hosted service has been configured. A stable source release does not claim a hosted deployment.

Evidence may name a clean candidate commit from before rebase or squash. Before merging,
compare its Docker build inputs with the final PR head, require the applicable local-first checks to pass,
and verify that the merged tree equals that head. Use the corresponding release tag for the
published source. Retain the accepted image when exact artifact reuse is required; a later
rebuild can receive different operating-system security updates and needs its own acceptance.

## Upgrade and rollback

The initial deployment uses one replica and `Recreate`. In-memory matches cannot survive
restart or rollback. Plan upgrades around active matches; a graceful stop publishes the final
interrupted state but cannot preserve process-local matches or credentials.
Keep the previous immutable image reference for rollback; database migration compatibility
must be designed when durable application data is introduced.

### Runtime operating-system refresh

Perform a controlled runtime refresh weekly and when a relevant Debian or runtime advisory
requires it. Keep the reviewed base digest and rebuild only the runtime stage without its cached
layer, following Buildx's
[`--no-cache-filter` contract](https://docs.docker.com/reference/cli/docker/buildx/build/#no-cache-filter):

```sh
docker buildx build --no-cache-filter runtime --load --tag grenadiers:candidate-os-refresh .
```

Record the resulting exact image ID, scan that ID with the pinned release vulnerability scanner,
and run the applicable runtime acceptance against that same ID. Promote only the accepted ID and
retain the previous immutable image reference for rollback. The runtime stage intentionally runs
rolling Debian package updates, so a later build may resolve newer packages and is not expected to
be byte-identical; treat it as a new candidate with new evidence rather than reusing acceptance.

## v1.3.87 — 2026-12-18

Hard CPU opponents can prefer another reachable farming position when a scheduled
lair birth threatens the current approach. Existing movement and bomb certificates
govern every input. [Development comparison](history/cpu-hard75-prebirth-farm-2026-12-18.md) ·
[Release verification](history/cpu-hard75-prebirth-farm-2026-12-18.md#release-verification)

## v1.3.86 — 2026-12-15

Hard CPU opponents can choose a junction that keeps them clear of a nearby mob's
sightline while they are being pursued. Each move still needs a fresh safety proof.
[Development comparison](history/cpu-hard74-junction-sightline-2026-12-15.md) ·
[Release verification](history/cpu-hard74-junction-sightline-2026-12-15.md#release-verification)

## v1.3.85 — 2026-12-15

After a confirmed Stop, Hard CPU opponents can recheck an escape waypoint when the arena changes.
The next movement requires a fresh proof and may use a shorter duration.
[Development comparison](history/cpu-hard73-retained-pursuit-2026-12-15.md) ·
[Release verification](history/cpu-hard73-retained-pursuit-2026-12-15.md#release-verification)

## v1.3.84 — 2026-12-15

Hard CPU opponents can escape a stopped corridor when a visible mob approaches from one
turn behind. The normal movement and hazard checks still apply to every lease.
[Development comparison](history/cpu-hard72-corridor-2026-12-15.md) ·
[Release verification](history/cpu-hard72-corridor-2026-12-15.md#release-verification)

## v1.3.83 — 2026-12-14

Hard CPU opponents can take a certified alternate corridor out of a mob pursuit.
Easy and Standard keep their existing profiles.
[Pursuit record](history/cpu-hard71-pursuit-2026-12-14.md) ·
[Release verification](history/cpu-hard71-pursuit-2026-12-14.md#release-verification)

## v1.3.82 — 2026-12-12

Add the inactive bounded Program12 pilot runner with direct evaluation, verified rollout and
optimizer accounting, an absolute deadline and hash-bound checkpoint verification. The
[runner record](history/cpu-program12-runner-2026-12-12.md) documents fixture and runtime checks.

## v1.3.81 — 2026-12-12

Verify the inactive native CPU task scheduler with two scripted completions and the extra
automatic reset. The [precheck record](history/cpu-native-integration-2026-12-12.md) documents
the frozen run, primitive accounting, clean replay and Linux runtime verification.

## v1.3.80 — 2026-12-12

Refresh the Rust 1.100.1 builder image for production and measurement builds. The
[builder refresh record](history/rust-builder-refresh-2026-12-12.md) documents the new image,
focused verification, and checks reused from v1.3.79.

## v1.3.79 — 2026-12-12

Refresh web, browser test, backend and Debian dependencies, including the patched Serde packages.
The [dated record](history/dependency-refresh-2026-12-12.md) documents the Node and Rust toolchain
updates, generated validators, Playwright diagnostics, security scans and runtime checks.

## v1.3.78 — 2026-12-06

Add the inactive native-task assembly factory, with deferred process creation, shared budget
and clean-finalization gate. The [dated record](history/cpu-native-task-factory-2026-12-06.md)
retains source, cancellation-safe cleanup regressions and runtime acceptance.

- Verified source `e0c7c27ece4e4274b112ee2ebe7d46dc4c4492e8`; follow-up documentation only.
- All 152 optional Python tests, repository gates and independent source review pass.
- Actual wrapper assembly is tested with fake engines; no native factory reset/integration,
  model or policy optimizer run is claimed.
- Fresh image/Compose/security checks pass, with eleven unchanged assets and zero fixable
  HIGH/CRITICAL; the full scan retains seventeen unfixed HIGH/CRITICAL findings.
- Unchanged checks are explicitly reused. Live Hard70 and existing trainers remain unchanged.

## v1.3.77 — 2026-12-06

Add the inactive alternating-task scheduler, with explicit child ownership and maintained
vector-autoreset coverage. The [dated record](history/cpu-alternating-task-2026-12-06.md)
retains source, review fixes, fake-test accounting and runtime acceptance.

- Verified source `a4b5351dc89a63033a1641c7d29d4bb481c52a07`; follow-up documentation only.
- All 145 optional Python tests, repository gates and independent source review pass.
- Fake children verify close-before-create, identity/clocks, extra automatic-reset prefixes
  and failure without a returned sample. No new native scheduler integration is claimed.
- Fresh image/Compose/security checks pass, with eleven unchanged assets and zero fixable
  HIGH/CRITICAL; the full scan retains seventeen unfixed HIGH/CRITICAL findings.
- Unchanged checks are explicitly reused. No complete pilot, optimizer run or live AI change.

## v1.3.76 — 2026-12-06

Add the first-canonical-training-fixture support preflight for the accepted clearance task.
The [dated record](history/cpu-training-support-2026-12-06.md) retains cohort/prerequisite
identities, all four results, independent audit and runtime acceptance.

- Verified source `e69e544869af7fe7d73359f7f2430d35cdb42bdc`; follow-up documentation only.
- All 137 optional Python tests, repository gates and independent source/data reviews pass.
- All four fixed map-80 cases pass; east/south positives use two/three escapes. The unchanged
  task is supported on this single training fixture, without an optimizer or generalization claim.
- Fresh image/Compose/security checks pass, with eleven unchanged assets and zero fixable
  HIGH/CRITICAL; the full scan retains seventeen unfixed HIGH/CRITICAL findings.
- Unchanged checks are explicitly reused; no policy optimizer run or live AI change is claimed.

## v1.3.75 — 2026-12-06

Add the separately identified full-footprint reference controller for the unchanged inactive
bomb-survival task. The [dated record](history/cpu-clearance-control-2026-12-06.md) preserves
the distinct hypothesis, exact four-case results, public-trace audit and runtime evidence.

- Verified source `00f8eea95c85033ff932f3d03aa3afbaaa938fa3`; follow-up documentation only.
- All 131 optional Python tests, repository gates and independent source/data reviews pass.
- All four fixed development controls pass: both positives witness clearance and lifecycle
  survival; both idle negatives lose without task credit. The v1.3.74 failure stays frozen.
- Fresh image/Compose/security checks pass, with eleven unchanged assets and zero fixable
  HIGH/CRITICAL findings; the full scan retains seventeen unfixed HIGH/CRITICAL findings.
- Unchanged checks are explicitly reused. No training-map support, optimizer allowance,
  learned strength, held-out evaluation or live AI improvement is claimed.

## v1.3.74 — 2026-12-06

Add an inactive public bomb-lifecycle observer, charged-prefix task and fail-closed native
checker. The [dated record](history/cpu-owned-bomb-skill-2026-12-06.md) preserves the failed
first positive control, independent public-trace audit and runtime acceptance.

- Verified source `60b8b021b2d213798f1c73abfd5f4a46ff1f5a94`; follow-up documentation only.
- All 117 optional Python tests, repository gates and independent source/data reviews pass.
- Native task conformance is **incomplete**: only the first of four planned cases ran; it lost
  despite entering its target tile. Collection stopped without a retry or training signal.
- Fresh image/Compose/security checks pass; all eleven assets remain unchanged. The required
  scan has zero fixable HIGH/CRITICAL; the full scan retains seventeen unfixed HIGH/CRITICAL.
- Unchanged checks are explicitly reused. Live Hard70, legacy trainers and loaders remain
  unchanged; no policy optimizer run, held-out evaluation or promotion is claimed.

## v1.3.73 — 2026-12-06

Add the inactive aligned-cap Gym interface and fresh Program12 PPO factory, without training or
live AI changes. The [dated record](history/cpu-program12-learning-interface-2026-12-06.md)
documents temporal rewards, bootstrap/history checks, checkpoint fixes and runtime acceptance.

- Verified source `deacfacc0c81efc4c06636b066df55193a9506b5`; follow-up documentation only.
- All 92 optional Python tests, repository gates and independent source review pass. New tests
  use fake environments/untrained policies; unchanged evidence is explicitly reused.
- Fresh image/Compose/security checks pass, with eleven unchanged assets and zero fixable
  HIGH/CRITICAL findings. The full scan retains seventeen unfixed HIGH/CRITICAL findings.
- Existing trainer, worker, checkpoint loader and live Hard70 remain unchanged. No policy
  optimizer run, training extension, held-out use or strength/resource acceptance is claimed.

## v1.3.72 — 2026-12-06

Add the inactive Program12 vocabulary, primitive-accounted adapter and one fixed exploration
screen. The [dated record](history/cpu-program12-exploration-2026-12-06.md) retains source/native
identities, review fixes, exact sixteen-case results and runtime acceptance.

- Verified source `69a33e1f75bf860d7a26f65b58c70cb9300adfbd`; follow-up documentation only.
- All 75 optional Python tests and repository gates pass. Independent code/data reviews pass;
  both sampling arms lose all eight cases, so no strength or training-extension claim is made.
- Fresh production image/Compose/security checks pass; all eleven assets remain unchanged.
  Required vulnerability gate passes; the full scan retains seventeen unfixed HIGH/CRITICAL.
- Unchanged Rust/Linux, dependency, frontend/browser and Kubernetes evidence is reused.
  Existing trainers, checkpoints and live Hard70 remain unchanged.

## v1.3.71 — 2026-12-06

Add inactive bounded command programs for learning tools, preserving bridge v1, existing
checkpoints and live Hard70. The [dated record](history/cpu-learning-commands-2026-12-06.md)
documents shared Python/native cases, early stopping, replay and runtime acceptance.

- Verified source `402bf31131093332566cf51907a2d88553e83e78`; follow-up documentation only.
- Python 53 tests, native session debug/release/Linux nine each, and Linux compiler eight pass.
  Strict lint/format/repository and independent reviews pass; unchanged checks are reused.
- Exact Compose image/health/readiness and all eleven unchanged served assets pass. Required image
  vulnerability gate passes; the full scan retains seventeen unfixed HIGH/CRITICAL findings.
- No learning activation, training or playing-strength claim.

## v1.3.70 — 2026-12-06

Correct native CPU fixture direction replacement while retaining motion and manual ordering.
The [dated record](history/cpu-native-intent-fixtures-2026-12-06.md) binds the regression, tests,
actual image/config/server bytes, scans and Compose deployment.

- Verified source `5b8728014f5a6932da9b3f1d30260c8d617a1aa1`; follow-up documentation only.
- Experimental Core debug/release/Linux: 167 passed each; strict lint/format/repository checks
  and independent review pass. No live policy or frontend change.
- Exact accepted image is deployed on localhost:8085 with diagnostics enabled and eleven
  unchanged served assets. Required vulnerability gate passes; the full scan records seventeen
  unfixed HIGH/CRITICAL findings and zero secrets. Unchanged coverage is explicitly reused.

## v1.3.69 — 2026-12-06

Verify cumulative Search history work across top-level decisions, including failure plus re-anchor.
Four test methods exercise bootstrap/world reset, normal ingestion, stale reset, authored chronology
recovery and maximum checked collections. The [dated record](history/cpu-history-work-2026-12-06.md)
separates the source-derived upper bound, executed examples, physical-state limits and actual checks.

- Verified source: `23d70a8c09a7ae9eb0ea1425e9df555654b49233`; final changes are documentation only.
- Independent source/test review accepts the conservative 5,696 charged-unit bound below 8,192.
  The authored recovery demonstrates 1,088 total versus a 1,056 invocation maximum.
- Focused and affected host debug/release/Linux suites, strict lint/format/repository and accepted
  build/image/security/Compose checks pass. Full scan retains seventeen unfixed HIGH/CRITICAL
  findings and zero secrets; unchanged checks are explicitly reused.
- No policy/limit/counter changes or new profiling/league/training/held-out runs. Complete charging,
  CPU time, memory and numerical resource acceptance remain unclaimed.

## v1.3.68 — 2026-12-05

Add a pure offline assessment of accepted AI resource evidence, separating measured coverage,
existing logical/structural clauses and pending numerical acceptance. Preserve distinct source,
binary and machine identities; no budgets or profiling obligations are invented. The
[dated record](history/cpu-resource-assessment-2026-12-05.md) retains the exact report, input bindings,
checks, image/deployment evidence and limits.

- Assessed source: `17c9d36b39024aa511f35e15621afaa019eb6fad`; final changes are documentation only.
- Valid pending reports exit 2; invalid inputs exit 1 without publication; no acceptance flags/pass path.
- Independent design/source review and real-artifact recomputation pass. Python tests pass on macOS
  and Linux; affected Rust debug/release/Linux, strict Clippy, formatting and repository gates pass.
- Production/preview/Compose checks and required image security gate pass. Full scan retains seventeen
  unfixed HIGH/CRITICAL findings and zero secrets; unchanged checks are explicitly reused.
- Resource acceptance remains pending. Live Hard70 and retained best Search v1.3.55 remain unchanged;
  no new profiling capture, league run, training or held-out evaluation is performed.

## v1.3.67 — 2026-12-05

Add a fixed-case ordinary-run probe, exact-child RSS collector and committed isolated capture
runner. Fresh small helpers prevent the outer runner's baseline/report heap contaminating Linux
child RSS; disclose the clean-helper accounting floor. The [dated record](history/cpu-process-memory-2026-12-05.md)
retains scope, source/binary/image provenance, raw measurements, checks and limits.

- Measured source: `3501b065a02af7ae650401bd4b9119bce4969699`; final changes are documentation only.
- Sixty fresh Rust children preserve v1.3.66 untimed evidence. Independent source/data reviews pass;
  per-case median/min/max describe whole-process peak RSS, with no controller-heap or tail claim.
- Host debug/release and Linux Rust suites pass. Final Python suites pass 21/7/14 on Darwin/Linux,
  including exact-child cleanup, retained/released parent-pressure isolation and strict JSON parity.
- Production inputs remain identical to the accepted pre-isolation image source; reuse its verified
  image/security checks and confirm Compose binary, JSON endpoints and all eleven assets.
- Required security gate passes; full scan retains seventeen unfixed HIGH/CRITICAL findings and zero
  secrets. Unchanged checks are explicitly reused. Live Hard70 and retained best Search are unchanged.
- Controller heap/allocation attribution, complete compute, numerical acceptance and promotion remain open.

## v1.3.66 — 2026-12-05

Derive opt-in per-update elapsed/event series from unchanged phase counters, with nearest-rank
p50/p95/p99/max and separate collection overhead. Checked absolute/delta counters, exact sample
lengths and authoritative final totals prevent partial or inconsistent distributions. The
[dated record](history/cpu-update-resource-distributions-2026-12-05.md) retains provenance, results,
standalone checkpoint evidence and explicit limits.

- Measured source: `ac036f933b76ad52b0a031585b4bb25dedf054a5`; final changes are documentation only.
- Affected host debug/release and Linux suites, strict Clippy, formatting and repository gates pass;
  independent source/data reviews accept the frozen 36 laboratory and 24 native episodes.
- Every prior untimed report/physical fingerprint matches v1.3.65. A separate real terminal regression
  covers final-update inclusion and terminal-drain exclusion.
- Production/preview/Compose and the required image security gate pass; the full scan retains
  seventeen unfixed HIGH/CRITICAL findings and zero secrets. Unchanged checks are explicitly reused.
- Live Hard70 and retained best Search v1.3.55 remain unchanged; CPU time, memory, numerical resource
  acceptance and promotion remain unclaimed.

## v1.3.65 — 2026-12-05

Add opt-in physical-seat/policy accounting for laboratory decision application and lease checks,
separating native actions/publications and diagnostic witness registration. Reuse existing decision
timers without copying or retiming them. The [dated record](history/cpu-laboratory-control-cost-2026-12-05.md)
retains boundaries, source/executable/image identities, frozen results and limits.

- Measured source: `5f71a78da8747a9f3656310da5dd8f66b58b6fb9`; final changes are documentation only.
- Affected debug/release suites, strict Clippy, repository and Linux checks pass; independent source
  and data reviews accept boundary/error/cadence/parity coverage and the frozen results.
- All 36 prior laboratory untimed reports and 24 native parity episodes match v1.3.64.
- Production/preview/Compose and required image security gate pass; the full scan retains seventeen
  unfixed HIGH/CRITICAL findings and zero secrets. Unchanged checks are explicitly reused.
- Live Hard70 and retained best Search v1.3.55 remain unchanged; full resource acceptance is unclaimed.

## v1.3.64 — 2026-12-05

Add opt-in physical-seat/policy recipient-projection accounting for Search/Reactive, excluding
evaluation-only companion views and preserving all prior timing scopes. The
[dated record](history/cpu-laboratory-projection-cost-2026-12-05.md) retains the source/executable
identity, 36 laboratory episodes, 24 native parity episodes, verification and limits.

- Measured source: `51618c587e41cbae111619733b0e36afa6ee7863`; final changes are documentation only.
- Affected debug/release suites, strict Clippy and repository gates pass; independent source
  and data reviews accept exact failure/cadence/physical-attribution coverage and frozen results.
- Linux, production build and deployed Compose checks pass; all eleven asset hashes match.
  Image security gate passes zero fixable HIGH/CRITICAL findings; full scan retains seventeen
  unfixed findings and zero secrets. Exact image/config/server identities are in the dated record.
- Reuse unchanged dependency/default CPU/native/frontend/browser/Kubernetes evidence explicitly.
- Live Hard70 and retained best Search v1.3.55 remain unchanged; full resource acceptance is unclaimed.

## v1.3.63 — 2026-12-05

Add opt-in per-seat command-service accounting, separating diagnostics and complete native output,
input-fence and manual-ID calls. Controller PR 399, Driver PR 400 and the report companion form one
release. The [dated record](history/cpu-service-cost-2026-12-05.md) retains exact boundary/error tests,
all 24 frozen episodes, independent recomputation and accepted image/config/server identities.
Observation scopes stay unchanged; complete resource acceptance and live AI promotion remain outside.

- Measured source: `dd1b1e9a696d57ab7b9508125d92227730d3fb3a`; final changes are documentation only.
- Affected debug/release groups, strict Clippy, repository and Linux checks pass. Both native
  packages pass standalone validation; refreshed archive mtimes prevent stale executable reuse.
- Fresh dependency gates pass. Image scan passes zero fixable HIGH/CRITICAL findings; the separate
  full scan retains 17 unfixed findings and zero secrets. Preview JSON endpoints/all eleven assets pass.
- Reuse unchanged frontend/browser/Kubernetes evidence as named in the dated record.

## v1.3.62 — 2026-12-05

Add opt-in synchronous observation/publication-time renewal accounting, with disjoint diagnostic
and native-admission exclusions. Native PR 397 and its reporting companion form this release.
The [dated record](history/cpu-observation-cost-2026-12-05.md) retains exact hook/omission tests,
all 24 frozen episodes, independent recomputation and the accepted image/config/server identities.
Command service and complete resource acceptance remain outside this slice; no live AI promotion.

- Measured source: `a68e75fda80a34913676c2d49ad71ea47ebb6a3a`; final changes are documentation only.
- Debug/release affected checks, strict Clippy, repository gate and Linux acceptance pass.
- Replace yanked pin-project-lite 0.2.17 with compatible 0.2.19; fresh Cargo deny and npm audits pass.
- Image scan passes zero fixable HIGH/CRITICAL findings; separate full scan retains 17 unfixed
  findings and zero secrets. Preview JSON health/readiness and all eleven asset hashes pass.
- Reuse unchanged frontend/browser/Kubernetes evidence as named in the dated record.

## v1.3.61 — 2026-12-05

Add opt-in queued-worker accounting across setup, running and terminal drain, with actual controller
origins, six outcomes and diagnostic exclusions. The [dated measurement](history/cpu-worker-cost-2026-12-05.md)
retains all 24 compact episodes and independently verified source/binary/recomputation evidence.
The native package and companion report PR form one release; no live AI promotion.

- Tested native package: `0015c63b4eb57b8168e7f20fac1350c173fb3aeb`. Measured combined source:
  `69638f81424390e67db75ff59673ce3a02ca8f1a`; final changes are documentation only.
- Accepted image: `sha256:a34c7eebc0c8d7ce51857490483b9d076c398023247b47492a10f68348ee4c6b`.
  Server SHA-256: `331a23c99fd6bdf6e0498f8f6debadb7f61612dc7ee3e01684eee647b71eb37a`.
- Native CPU feature 124/default 112, challenger 108 and cost 31 pass debug/release; strict lint,
  fmt, repository and independent review pass. Linux runs challenger 108/cost 31/witness 7/default CPU 112.
- All worker lifecycle totals reconcile with queue counts; all origins are known, pending work is
  zero, shadow/replay exact and physical fingerprints/previous phase counters match v1.3.60.
  This compact schedule contains only running deliveries; other paths have unit coverage only.
- API JSON health/readiness, eleven assets and independent binary/config/layer checks pass.
  Fresh Cargo/npm checks and configured Trivy fixable-HIGH/CRITICAL gate pass; the full scan retains
  17 unfixed findings/zero secrets. Reuse unchanged v1.3.58 web/E2E and v1.3.56 browser/Kubernetes checks.

## v1.3.60 — 2026-12-05

Add opt-in authentic recipient-projection costs alongside submission accounting. The
[dated measurement](history/cpu-projection-cost-2026-12-05.md) retains 24 raw episodes, exact
native publication coverage, shadow/replay and independent artifact recomputation. Paired lab
views are excluded; complete resource acceptance and AI promotion remain unclaimed.

- Tested source: `fcc429ec0a1c33d475441a874578db735d88a462`; final changes are documentation only.
- Accepted image: `sha256:b4d7bcfb537ec51a1dbd0a3f2d20dabff3de0b32098f3183befc72970133a812`.
  Server SHA-256: `d7fe366978cd16c48656431dc6d29c19e6976cf79ddb010abf7b16937f9cb32d`.
- Native debug/release: cost 16/one opt-in ignored, challenger 105/ten ignored; refuge seven.
  Linux repeats affected groups plus seven finite-wait witnesses. Strict default/feature Clippy,
  rustfmt, repository gate and independent code/data review pass.
- API JSON health/readiness, eleven assets and independent binary/config/layer checks pass.
  Pinned Trivy's fixable-HIGH/CRITICAL gate passes; the full scan retains 17 unfixed/zero secrets.
- Reuse unchanged dependency-graph v1.3.59 audits, v1.3.58 web/E2E tooling and v1.3.56
  browser/Kubernetes evidence. Live Hard70 and retained best Search v1.3.55 are unchanged.

## v1.3.59 — 2026-12-05

Add opt-in physical-seat planner-submission elapsed costs. The [dated measurement](history/cpu-submission-cost-2026-12-05.md)
retains 24 raw episodes, exact shadow/replay and independent source/binary/recomputation checks.
Submission-only coverage cannot establish total resource cost or AI promotion readiness.

- Tested source: `57ae958620ee777310aff86721d022cfc2a06abf`; subsequent changes are documentation only.
- Accepted image: `sha256:f5cb0fef7945337446c04067fbc50c0fad24c0cc3f50859ff8f1bf323373eaef`.
  Server SHA-256: `949f92ef8708bdf480d683c36ea108147926428babc1c72221d881615c6958c4`.
- Native debug/release: focused 13/one opt-in ignored, challenger 105/ten ignored; existing refuge
  regressions six. Linux release repeats the affected groups and finite-wait witness seven.
  Strict default/feature Clippy, rustfmt, repository gate and independent review pass.
- Fresh Cargo/npm security checks and pinned Trivy's fixable-HIGH/CRITICAL gate pass. The extra
  full image scan retains 17 unfixed findings/zero secrets. API health/readiness, eleven unchanged
  assets, exact binary and independent saved-config/layer checks pass.
- Reuse unchanged v1.3.58 web/E2E tooling and v1.3.56 browser/Kubernetes evidence; these were not
  rerun. Live Hard70 and retained best Search v1.3.55 are unchanged; no held-out evaluation.

## v1.3.58 — 2026-12-05

Record an offline committed-pickup alternative and bounded public collection diagnostics. The
[dated experiment](history/cpu-pickup-progress-2026-12-05.md) proves native follow-through but
records weaker overall development results: 6/86/4 versus retained best v1.3.55's 10/84/2.
Live Hard70 is unchanged; no promotion or held-out evaluation.

- Measured Rust source: `827d2cfdd6073984cfc2176aace22482e989b782`. Artifact source after the
  compatible cross-spawn security patch: `2cae4473a4fa972777972e99b5ae2e70dac296aa`; final edits are docs only.
- Accepted image: `sha256:5282f8f44035881000ed21d6aeff60083c0a3df4c8f937d73ed423d56f6303e9`.
  Server SHA-256: `9ff0fb7d0ba9979ced21f0957c8b3787773c7a20408eedad0cb56fb54a948c93`.
- Native core experimental debug/release 166 each; server challenger 100/nine ignored each.
  Strict default and feature lint, fmt and repository checks pass. Linux runs core 166,
  challenger 100/nine ignored and witness seven; reuse this Linux Rust evidence after the
  npm-only patch. Fresh web gate passes 7,473 tests/95.37% line coverage and all floors;
  E2E tooling, Cargo deny and npm HIGH/CRITICAL gates pass. Three moderate API-lint findings remain.
- Final JSON API preview, eleven unchanged assets and independent image/binary/config/scan
  identity pass. Pinned Trivy passes zero fixable HIGH/CRITICAL; an extra unfiltered scan retains
  17 findings without fixes and zero secrets. No gate was weakened.
- All 192 reports validate and the complete summary recomputes; all 96 reference-only reports
  match retained best outside four typed timing fields. Reuse v1.3.56 browser/Kubernetes evidence
  for unchanged client/default-policy/transport/deployment behavior; those tests were not rerun.

## v1.3.57 — 2026-12-05

Record an offline useful-upgrade goal alternative with shared utility/cap checks, deterministic
target selection and independent reachability diagnostics. Live Hard70 is unchanged. The
[dated experiment](history/cpu-useful-upgrades-2026-12-05.md) records the negative result:
Search 8/86/2 W/D/L versus the retained best's 10/84/2, with pickups 174→172. No promotion.

- Tested source: `644d3a03a9bdf47b894876e98a58173aa34cf34d`; final changes update docs only.
- Image: `sha256:4ec5897d659771180769508ea067042e1e0cc8f441a0266f598e929c548bba28`.
  Server SHA-256: `c03916e74921b645360b1a64371bd6fff7338ffac63b2e3585ff07ba12ef1ab1`.
- Native core experimental debug/release 159 each; server challenger 99/eight ignored each.
  Strict workspace feature lint, default workspace, fmt and repository checks pass. Linux runs
  core 159, challenger 99/eight ignored and witness seven. JSON preview health/readiness,
  eleven unchanged assets, actual image/binary/scan identity and zero fixable HIGH/CRITICAL findings pass.
- Reuse v1.3.56 browser/Kubernetes coverage for unchanged frontend/default policy/transport and
  deployment inputs; those tests were not rerun for v1.3.57.
- All 192 reports validate; all 96 reference-only reports match outside four typed timing fields.
  Full summary recomputation passes with the same Python interpreter used for measurement.
  Held-out maps and live policy remain untouched; complete resource/stall gates remain open.

## v1.3.56 — 2026-12-05

Add an opt-in bounded death-intervention evaluator with exact native control replay, movement-only
alternatives and explicit scope/admission/terminal outcomes. Normal league reports and live Hard70
remain unchanged. See the [dated acceptance](history/cpu-death-interventions-2026-12-05.md).

- Tested source: `606cae9c2edea940b260d541197559b386d262a5`; final edits update docs only.
- Image: `sha256:164eca1582faa33a1aa850eb122ef117b8fde7e8cf8616dfce83127e99d6556b`.
  Server SHA-256: `d16b7f8a16ed7502198bc9726f166ce8bc826fb9db373cb7da63b5829fe1cd20`.
- Native server debug/release and Linux: challenger 99 passed/eight ignored; focused intervention
  23 passed/one ignored. Workspace checks, strict lint/repository checks, two native browser cases,
  JSON API health/readiness, Kubernetes, unchanged assets and zero HIGH/CRITICAL scan findings pass.
- All 192 ordinary reports match v1.3.55 outside four typed timing fields; complete raw-summary
  validation passes. No cross-version input-tape byte equality or playing-strength gain is claimed.
- The selected map-29 control reproduces death at 9007 from checkpoint 8940. Eleven completed
  movement tapes find no rescue. This does not establish inherent unavoidability or bomb causality.

## v1.3.55 — 2026-12-05

Add bounded non-plant approach-and-turn candidates to the offline Search experiment after supported
baseline planning finds no returnable candidate. Preserve the existing work/survival limits and
ordinary three-update admission. See the [dated acceptance](history/cpu-approach-turn-2026-12-05.md).

- Tested source: `3ee70ec053ad0ae6370ea5c6d7c9d00c6239a873`; final edits update docs only.
- Image: `sha256:3fa51cf759e91e356251bc010c89175af429a85f736c23da879992338a7a1976`.
  Server SHA-256: `814d47049074d2a316acab3e31634049cdc8f16a5928a61e17650e0b2f9bf6f1`.
- Native debug/release and Linux: experimental 150 and challenger 76/7 each pass. Default workspace,
  strict lint/repository checks, two native browser cases, JSON API health/readiness, Kubernetes,
  unchanged assets and zero HIGH/CRITICAL scan findings pass.
- All 96 reference-only episodes match outside four typed timing fields. Search changes eight
  trajectory entries and improves 10/82/4→10/84/2 W/D/L; the map-37 result is one physical case
  repeated under two seeds. Complete summary/raw validation passes.
- Search remains behind Hard70 at 30/56/10. Live Hard70 is unchanged; no held-out or promotion claim.

## v1.3.54 — 2026-12-05

Separate admission-associated finite waits, directional stationarity and unknown Stops in the
offline CPU league. Retain conservative eligibility, authority expiry/fencing and explicit
cost exclusions. Live Hard70 is unchanged; unknown coverage and incomplete loop/death/resource
measurement still prevent promotion. See the [dated acceptance](history/cpu-finite-waits-2026-12-05.md).

- Tested source: `016d25dca5ec41123b6715522e6eb0cd1a0cf1fc`; final edits update docs only.
- Image: `sha256:05b63e1b95caac378a06c7d8578328e5eb50bddd8b1d04cdc3fe36e5fcb5ccad`.
  Server SHA-256: `340af5a724266368023f6d92370bdc5458eea5858b7358c1d22c25a4bb8c49ee`.
- Native debug/release and Linux: core 2,253 passed / two ignored each, challenger 76 passed /
  seven ignored each, focused authority/contact/fence tests and strict lint/repository/Python
  checks pass. Both native browser cases, API health/readiness, Kubernetes and unchanged assets
  pass; Trivy reports zero HIGH/CRITICAL findings.
- All 192 frozen reports match v1.3.53 after projecting only the new finite-wait fields and
  normalizing two existing timing values. Existing Search diagnostics remain comparison inputs.
  This is report equivalence, not cross-version input-tape byte equality or playing-strength gain.
- Earlier map-37 instrumentation establishes one physically representable escape, with its
  [limitations recorded separately](history/cpu-map37-escape-2026-12-05.md).

## v1.3.53 — 2026-12-05

Expose selected Search programs, partial bomb facts, expected timing and renewal/command-phase
diagnostics. Add bounded detailed records, Search-only counters and schema 3 validation. Model
metadata remains separate from physical outcomes; live Hard70 is unchanged. See the
[dated diagnostics acceptance](history/cpu-search-diagnostics-2026-12-05.md).

- Tested source: `bd909146523c182684be851e2051518ad99c0c04`; final edits update docs only.
- Image: `sha256:e5c1352675cb21b48356a26171ac42b33aa0fe29673892d5d80765091a64f72b`.
  Server SHA-256: `aef7fa347ef5d22f18059e33daaddc4fd3e2e43c266398f3fd7db5814414fb3d`.
- Native debug/release and Linux: core experimental 132 passed each, server 64 passed with
  7 opt-in ignored each. Strict workspace feature lint, formatting, repository/source-size,
  Python contracts and independent review pass. Native multiplayer 2/2, isolated Kubernetes,
  eleven unchanged assets and pinned scan with zero HIGH/CRITICAL findings pass.
- All 192 reports match frozen v1.3.52 after projecting only the new Search counters and two
  wall-clock fields. Work, RNG, action counts, schedules and physics fingerprints match;
  this is report equivalence, not cross-version input-tape byte equality or promotion.

## v1.3.52 — 2026-12-05

Fix the optional reactive reference's cramped-spawn refusal under a distinct frozen v2 identity.
Separate frontier progress from safe escape refuges, recover from rejected public observations,
and record truthful refusal reasons. Live Hard70 is unchanged. See the
[dated resilience acceptance](history/cpu-reactive-resilience-2026-12-05.md).

- Tested source: `cde54568877df184f3b8590614b42bf2f8f6f4d6`; subsequent edits update docs only.
- Image: `sha256:99df1e678c0d742b15bd82b8600a044a6bc72d9320b8b5ac869e5c35de05def5`.
  Server SHA-256: `c0deb4018d4e00b2765bf12f20a1dc0ff45009578717ddf57c8c47a40a24ea46`.
- Native server feature debug/release and Linux: 59 passed, 7 opt-in ignored each. Strict
  feature lint, formatting, repository/source-size, Python regressions and independent review
  pass. Native multiplayer 2/2, isolated Kubernetes, eleven unchanged assets and pinned scan
  with zero HIGH/CRITICAL findings pass. Reuse unchanged core/frontend/external-dependency evidence.
- All 192 episodes pass exact replay, shadow, privacy and schedule checks; original-128 recorded
  fields match v1.3.50 except wall-clock values. Reactive references place 716 bombs versus
  v1's 44; overall refusals fall from 99.168% to 52.176%, with substantial strategic refusal
  still present against Search. Development results do not authorize promotion.

## v1.3.51 — 2026-12-05

Add shared ordinary input admission, a frozen third laboratory opponent and per-reference
measurement. The reactive v1 artifact is preserved as negative evidence because its excessive
refusals do not establish useful aggressive coverage. Live Hard70 is unchanged. See the
[dated expanded-league acceptance](history/cpu-reactive-league-2026-12-05.md).

- Tested source: `f75219ae84d55417634d080161080f3b20dfadbc`; subsequent edits update docs only.
- Image: `sha256:9950a756de7bd9e0fcf164d0ddf1b9cc6ff9fcc62a98df7a7be8eee39d2895e3`.
  Server SHA-256: `1e51a9677699c582cb944371b0182affba2b5fb2eb20bdc992efde98f8d941e9`.
- Native server feature debug/release and Linux: 55 passed, 7 opt-in ignored each. Strict
  feature lint, formatting, repository/source-size, Python regressions and independent review
  pass. Core/frontend/dependency/default-policy source is unchanged; reuse applicable v1.3.50
  evidence. Native multiplayer 2/2, isolated Kubernetes, eleven served assets and pinned scan
  with zero HIGH/CRITICAL findings pass on the accepted image.
- All 192 episodes pass exact replay, shadow, privacy and schedule checks; the original 128
  recorded action counts, schedules and physical fingerprints match, excluding wall-clock timing. Search scores
  14/78/4 versus Hard70's 26/62/8 overall; no promotion is claimed.

## v1.3.50 — 2026-12-05

Add a bounded longer planting escape and retain explicit early-chain timing through fresh
observations. Canonical requested fuses and live Hard70 are unchanged. See the
[dated chain-escape acceptance](history/cpu-chain-escapes-2026-12-05.md).

- Tested source: `4e27982b366bb6308f0290eda54c03e3ce0b423c`; subsequent merges/edits update docs only.
- Image: `sha256:6e3a6c99daf9cb1229d33f5fcbc87703269b6f7c8ab35ec6655cd3cdc7987dc6`.
  Server SHA-256: `8e042dc783f82a0f2a71f859bdc638825e8b49fa783ce766aeadc30549b573b6`.
- Native core debug/release 2,243 each, server 37 each; Linux full core 2,243/server 37;
  strict lint/repository checks, independent integration/evidence review and exact 128-match
  replay pass. Native multiplayer 2/2, isolated Kubernetes and pinned zero-fixable-HIGH/CRITICAL
  scan pass on the accepted image. Ten assets equal v1.3.49.
- Search scores 6/54/4, tying the frozen reference's aggregate score. The full-game map-37 case
  remains a loss; the authored oracle proves a tactic, not universal survival or promotion.

## v1.3.49 — 2026-12-05

Extend the optional challenger with origin-aware own-bomb hazards and fresh counter-bomb renewal.
Preserve pending assisted turns using public heading, and validate observed recovery through every
admitted hazard's retirement. Live Hard70 is unchanged; the development result does not qualify
for promotion. See the [dated corrections and comparisons](history/cpu-own-contexts-2026-12-05.md).

- Tested source: `cb6e77bb0531ec2fa4ec5958009ba49df2518c9b`; final edits update evidence only.
- Image: `sha256:078f89027e489f17048d23d99e1e1119c056bba30b6bb1bb4440fe59c7c365e4`.
  Server SHA-256: `6f880d2aa6e0b1c17a622e0bcf2cee124fd55ef098dedce397864b02736f7069`.
- Native core debug/release 2,231 each, server 37 each; Linux full core 2,231/server 37;
  strict lint/repository checks, independent integration/evidence review and exact 128-match
  replay pass. Search scores 6/52/6 against the frozen reference's 10/46/8.
- The rebuilt Linux/arm64 manifest is byte-identical to the accepted runtime. Reuse its native
  multiplayer 2/2, isolated Kubernetes, ten unchanged assets and pinned scan with zero fixable
  HIGH/CRITICAL findings. Frontend, dependency and default-policy evidence remains unchanged.

## v1.3.48 — 2026-12-05

Complete the optional occupied-board model and recovery milestone: joint foreign hazards,
phase-correct placement, full own-bomb safety beyond predicted wins, consistent recovery models
and bounded alignment turns. Live Hard70 is unchanged; the development result does not authorize
promotion. See the [dated recovery and acceptance record](history/cpu-supported-recovery-2026-12-05.md).

- Tested source: `1ce3aa531406acd68a4f2da8c7eb2d6d0c00696d`; final edits update evidence only.
- Image: `sha256:52d0ab004759eb2467c2e672485d9b81907a6f032724903fc3ecfc843d5e03a6`.
  Server SHA-256: `0cac3541ecea3264df5df36a376514e225b189298cf9d567059469a7279fd89d`.
- Native core debug/release 2,210 each, server 37 each; Linux 99 model/10 forecast/37 server;
  strict lint/repository checks, independent source/result review, exact 128-match replay,
  native multiplayer 2/2, isolated Kubernetes and pinned image scan pass.
- Ten web assets equal v1.3.47. Reuse unchanged frontend, dependency and default-policy evidence.
  Counter-bomb shielding, stronger difficulty and production-worker promotion remain separate work.

## v1.3.47 — 2026-12-04

Add the opt-in equal-delivery comparison lab, reproducible measurement wrappers and bounded
policy/physical diagnostics. Preserve ordinary inputs and authentic frozen reference controllers.
The first positive development signal remains below promotion gates; live Hard70 is unchanged.
See the [dated comparisons and acceptance](history/cpu-search-development-2026-12-04.md).

- Candidate: `fbf0f88f98c72918c899610b8fac16cdea7d3410`; final edits update evidence only.
- Image: `sha256:4686a95cc5a61370768660b3641c1c5ceaa2862ca44b5d3d2d28b552987456ba`.
  Server SHA-256: `4f19d22a1e4ac7b52c322a1672c5775d48e7a175fdbf794aad27d1e5bb414b66`.
- Independent source/evidence review, native debug/release and distinct Linux 37/37, strict lint,
  repository/source-size and parser gates, exact 128-episode replay, native multiplayer 2/2,
  isolated Kubernetes and pinned scan pass. Identical core Linux 75/75 evidence is reused.
- Ten web assets equal v1.3.46; reuse unchanged frontend/browser/default-policy/dependency evidence.

## v1.3.46 — 2026-12-04

Retain and revalidate optional multi-leg escapes for new plants and already observed hazards.
Keep accepted-input, program-clock, work and hazard boundaries explicit; live Hard70 is unchanged.
See the [dated escape-program record](history/cpu-escape-programs-2026-12-04.md).

- Candidate: `4b174eafe5cf50e20bb1e5dee0d3f3c03c63aa9e`; final edits update evidence only.
- Image: `sha256:5047f2b05abd0bf05a0ceea164b4ae214705b40d0ded5c427db936f64ef53434`.
  Server SHA-256: `cd8debad768228fde180303a0aa33e7d3efa5fce9b2aeb9af6988754cd31540d`.
- Independent review, feature debug/release and Linux 75/75, strict lint, source-size/repository
  gate, native multiplayer 2/2, isolated Kubernetes and pinned scan pass.
- Ten web assets equal v1.3.45; reuse unchanged frontend/browser/default-policy/dependency evidence.
  Playing-strength comparison and promotion remain separate experimental capabilities.

## v1.3.45 — 2026-12-04

Add the optional joint full-bomb-cycle tactical model, reachable farming goals and committed
three-update progress ranking. Production Hard70, gameplay and Replay43 remain unchanged.
See the [dated joint-model record](history/cpu-joint-model-2026-12-04.md).

- Candidate: `59047aa28480a273c57a4cf902353735eae9e1e1`; final edits update documentation only.
- Image: `sha256:fb1e324ae809c8ccb35475810fcbfc3cb8a383b213f7d878b86b879bc7910313`.
  Server SHA-256: `7648fabb2d3bebdd007911a6f86c2e48c73e59cc0c7a7b47417851c23206bf15`.
- Independent review, exact core-source match, feature debug/release and Linux 57/57, strict lint,
  repository/400-line gate, native multiplayer 2/2, isolated Kubernetes and pinned scan pass.
- Ten web assets equal v1.3.44; reuse unchanged frontend/browser/default-policy/dependency evidence.
  This model release makes no playing-strength or production-promotion claim.

## v1.3.44 — 2026-12-04

Add the default-disabled authentic-controller output sink for ordinary human-action laboratory
comparisons. Production controller authorization, gameplay and live Hard70 remain unchanged.
See the [dated output-boundary record](history/cpu-reference-output-2026-12-04.md).

- Candidate: `6ed25c197917e9ec5ccb71d54029ff97ebe5a231`; final edits update evidence only.
- Image: `sha256:776cc918e0c6290c55869cf67d613156f8a7b8edbc71ea40ff9fd965f29a71bd`.
  Server SHA-256: `b390e7465bbe3f6a42da4fd33b94d8da54bd48488faf2ddecca02cfae802ffbb`.
- Independent review, repository/400-line gate, normal/feature strict lint, default Driver 3/3,
  feature debug/release and Linux 4/4, native multiplayer 2/2, isolated Kubernetes and pinned scan pass.
- Ten web assets equal v1.3.43. Reuse unchanged frontend/browser/gameplay/dependency acceptance.

## v1.3.43 — 2026-12-04

Add the nondefault fair tactical-model foundation with confirmed own history, swept fixed-point
motion, priority reservations and guarded candidates. Live Hard70 is unchanged. See the
[dated kernel record](history/cpu-tactical-kernel-2026-12-04.md).

- Candidate: `7b535925277783d0c574d13b791843c1868eeecf`; final edits update evidence only.
- Image: `sha256:c83235f0e5a54314a26a0cfbe1f42db61c33fe7193d94459ecc45fc2d8246603`.
  Server SHA-256: `1c4b1fc7af4e6329206b457cb01697430bd49a6ca9fca1c304943401133e1eb3`.
- Independent review, feature debug/release 25/25, strict lint/repository, identical-module
  runtime coverage 94.33%, Linux core25/bridge22, native multiplayer 2/2, isolated Kubernetes and
  pinned image scan pass. Ten web assets and default behavior match v1.3.42.
- This precursor is not full-cycle search or a winning challenger; no live promotion is claimed.

## v1.3.42 — 2026-12-04

Add optional hash-locked local PPO tools, hard process/training limits and independently checked
frozen-checkpoint development measurement. The initial pilot learned survival through idling,
with no wins; its larger raw extension is stopped and live Hard70 is unchanged. See the
[dated pilot record](history/cpu-learning-pilot-2026-12-04.md).

- Candidate: `2b8250c631c4b1e7493b22840f4bcaf48fcdce16`; final edits update evidence only.
- Image: `sha256:d81c523a45e6659b95b263ff453e216231525f6b07adfa2877d6a41945715728`.
  Server SHA-256: `f9409313675d6e3f7463b516d20e5316e45a9cbe2553e2becaf3b5e9f5e6bad8`.
- Independent review, Python 45/45, real-engine checkpoint integration, repository, optional
  dependency audit, native multiplayer 2/2, isolated Kubernetes and pinned image scan pass.
- Ten web assets equal v1.3.41. Reuse its unchanged Rust/bridge/Linux/frontend/browser acceptance.

## v1.3.41 — 2026-12-04

Add the opt-in fair stepped Rust learning bridge with bounded requests, exact capped observations
and ordinary accepted-input replay. Live Hard70 is unchanged. See the
[dated bridge record](history/cpu-learning-bridge-2026-12-04.md).

- Candidate: `f5b12d6c9919e4a7efc992a9efbaff43cd9384e6`; final edits update documentation only.
- Image: `sha256:05c25fa5268c1a6ed5de5c40f47b974f07b65c433a08726d773b61507b2f4a08`.
  Server SHA-256: `de6902c192d711b29cb500dffef1f1a389756270764bb938ea9d9c3f875f1eeb`.
- Independent review, feature debug/release 22/22, strict lint, repository, distinct Linux feature
  acceptance, native multiplayer 2/2, isolated Kubernetes and pinned image scan pass.
- Web assets and default game behavior match v1.3.40; reuse its referenced unchanged acceptance.

## v1.3.40 — 2026-12-04

Add an opt-in CPU challenger reference harness with fair observations, ordinary bounded action
leases, a real queued Hard70 opponent and exact Replay43 checks. Retain source/binary identity
and eight parsed seed reports. Raw stationary and immediate detonation metrics make no strength
or full-flame-survival claim. Live difficulty is unchanged. See the
[dated reference record](history/cpu-challenger-reference-2026-12-04.md).

- Candidate: `99efb7a850db8b96658e91a609a9521ccc149330`; final changes are documentation.
- Image: `sha256:cac13d3218e2154b965eaf306241d4a1b43e1577868d327d65d69c0288ec953c`.
  Server SHA-256: `efcdc7814a706d2263cec9f7d403c7f8d7e67df6ff85dd3990d4f42e7be243c8`.
- Independent review, clean-source feature debug/release 8/8, strict lint, report/wrapper and
  repository checks pass. Distinct Linux feature 8/8, image/native multiplayer 2/2 and Kubernetes
  probes/binary/assets pass; pinned image scan reports zero fixable HIGH/CRITICAL findings.
- Web assets equal v1.3.39 exactly. Reuse its frontend/browser acceptance and unchanged default
  Rust, archived and dependency evidence. Unfinished tactical-model and learning work is excluded.

## v1.3.39 — 2026-12-04

Expose Play again/Main menu in the arena outcome row and confirmed Restart/Exit during play.
Restart preserves custom rules through acknowledged ordinary commands and waits unready in a
fresh room with zero scores. Polish dictionaries use bounded validated asset loading with
immediate English fallback. Compact accessible mobile controls preserve usable arena space.
See the [dated match-controls record](history/match-controls-2026-12-04.md).

- Application candidate: `074b348b854a46ee76c11ef160ad7e5442e75e65`; final edits update tests/evidence.
- Accepted image: `sha256:b02d2731df66f8d149fe8e5ab119a1049fc6e4ade5feafeb8390abc01fef0aba`.
  Server SHA-256: `55c7bfefc443c8b352104353c075a927776bb9727f186b098c1f149514b26df9`.
- Independent review, full frontend coverage and static/contract/bundle gates, complete-match
  browsers 3/3, viewport browsers 2/2 and both enabled/disabled lair cases pass. Native multiplayer
  2/2 and exact-image Kubernetes probes/binary/assets pass; fixable image HIGH/CRITICAL is zero.
- Rust behavior and dependency inputs equal v1.3.38 apart from local product versions. Reuse its
  workspace/coverage/48-case replay and unique Linux acceptance; the new server is freshly built.
  Public gameplay21 and private Replay43/nav7/reward1 remain unchanged. No hosted deployment is claimed.

## v1.3.38 — 2026-12-03

Fix a mob freezing when a newly planted bomb interrupts sight pursuit between tile centers.
Navigation7 evaluates both reachable centers with swept-footprint deadlines and a complete
escape check. Private Replay43 selects this behavior; Replay42/navigation6, reward1,
gameplay21/rules10, generator7/pits2 and CPU68/62/70 remain unchanged.
See the [dated off-center escape record](history/mob-off-center-escape-2026-12-03.md).

- Candidate: `6f0efe0009e9e80540c3d2db043cb62efad406cd`; later evidence changes are docs only.
- Image: `sha256:77246291e3fbf13bbfef0db7629c773fb1464b25a20af22c73f349d7f1c6848e`.
  Server SHA-256: `87093efcb24a112b8e9081f9fe01352c376230591e94d5ecf65f6bdba13afeb4`.
- Independent review, strict workspace lint, ordinary debug/release/coverage (2,101 core + 892
  server cases), 93.17% line coverage, physical position/deadline regressions and all 48 exact
  live reference cases pass. The original 8,192 mob-work cap and other guardrails are retained.
- Clean-export image scan, native multiplayer 2/2, lair browsers 2/2 and Kubernetes native
  multiplayer 2/2 pass. All nine web artifacts equal v1.3.37; unchanged frontend, dependency
  audit and archived heavy-case acceptance is reused. This record accepts the isolated local
  Compose/Kubernetes image; it does not claim a hosted deployment.

## v1.3.37 — 2026-12-03

Mobs now follow their approved bomb-escape legs instead of reversing inside the same future
blast corridor. New obstacles and earlier destination danger force replanning; uncertain
Remote/Contact timing uses bounded best effort. Sight-only pursuit and deterministic patrol
remain unchanged. Every actual mob death creates one capacity/range/speed reward, protected
through the killing flame and deferred when no legal drop cell exists. Private Replay42 binds
navigation6/rewards1; public gameplay21, CPU68/62/70 and all archived replay profiles are retained.
See the [dated mob escape/rewards record](history/mob-escape-rewards-2026-12-03.md).

- Source candidate: `b0047825118bf18f950e38e9e2be0875ec8ec56a`; final evidence edits are docs only.
- Accepted image: `sha256:0276d761ae0d0e14ac7bcecb73a68eaba87d0e1e85d7d7231bf06e04851f418b`.
  Server SHA-256: `23213bb13b6c9fb01347052b8a382a1cd897f1cff004174c36c6239b15102d49`.
- Independent core/runtime review, strict lint, debug/release/instrumented ordinary suites
  (2,095 core + 888 server), 93.17% line coverage, targeted physical/binding tests and all
  48 live reference cases pass. CPU work limits and coverage floors remain unchanged.
- Rust/npm audits and pinned image scan pass; npm vulnerabilities and fixable image
  HIGH/CRITICAL findings are zero. Unchanged frontend acceptance is reused, and all nine
  built web files match accepted v1.3.35 byte-for-byte.
- New-image native multiplayer (2/2), seeded lair browsers (2/2) and isolated Kubernetes native
  multiplayer (2/2) pass. Compose localhost:8085 runs this exact accepted image without fixture
  mounts; health/readiness, server binary and served bundles agree. v1.3.35 remains available
  for rollback. Distribution remains source/release notes and locally accepted images.

## v1.3.36 — 2026-12-03

Update ESLint to 10.16.0, TypeScript ESLint to 8.74.0 and SonarJS to 4.2.3 in both npm projects.
Native npm audits now report zero vulnerabilities at every severity, resolving the tracked
moderate matcher advisories through supported upstream ranges. Exact pins, install-script
blocking during verification, lockfile/signature review and existing check thresholds are retained.
See the [dated dependency record](history/dependency-maintenance-2026-12-03.md).

- Source candidate: `066dce7bd096d979e88fbe65d2a305956675669d`; later edits are documentation.
- Both clean installs, all registry signatures, available attestations, independent review and
  the committed-candidate Rust/npm security gate pass.
- All 7,448 frontend cases, coverage floors, API/validator/contract checks, lint, unused-code,
  e2e types/scenarios, repository checks and production build/budgets pass.
- All nine rebuilt web files are byte-identical to accepted v1.3.35. Runtime dependencies,
  Rust sources and deployment inputs are unchanged, so their existing runtime acceptance is reused.

This is a source/tooling-only release. No v1.3.36 runtime image is published or relabeled;
localhost:8085 retains the accepted v1.3.35 image so ongoing playtesting is uninterrupted.

## v1.3.35 — 2026-12-02

Mobs pursue only living, uncloaked players visible along an unobstructed cardinal line. Without
such a target they patrol forward, left, right and finally reverse, while bomb and spike escape
retain priority. Navigation5 is selected for new matches through private Replay41; Replay1–40,
gameplay21, rules10 and Easy68/Standard62/Hard70 remain reproducible and unchanged. See the
[dated sight-patrol record](history/mob-sight-2026-12-02.md) for the physical controls and fixed
reference matrix.

- Candidate source `c44368ef545423170683817d50282fd46b1a121e` produced image
  `sha256:a8abb51ff834444a908d67f6eacfaa914a1b43167ecd890f73abb3f73c015804`;
  its server binary SHA-256 is
  `0141cb8d17e0cdbf7388c44e084ca08656b7f7bbff577468edded28907da7d3c`.
  Pinned Trivy reports zero fixable HIGH/CRITICAL findings.
- The accepted core/server evidence includes debug, release and instrumented coverage, strict
  lint, Replay41 checks, isolated native CPU timing tests and the complete 48-case live reference
  matrix. No coverage floor, exclusion, policy, protocol or archived replay was weakened.
- The unchanged frontend suite passes all 7,448 cases with its existing coverage floors.
  Compressed output remains within budget at 399,832/400,000 JavaScript bytes and
  17,524/20,000 CSS bytes.
- The refreshed generator7 complete-match fixture passes its browser scenario 1/1 in 68.188s
  (68.531s report time), retaining the mutual draw, first-to-three match, rematch and HUD geometry
  without overlapping players. The archived generator1 fixture remains unchanged.
- The final isolated Kubernetes pod passes probes, served assets and exact server-binary identity.
  Two earlier native WebSocket checks are reused because the final image has the same server
  binary and runtime configuration. This is local exact-image acceptance, not a hosted rollout.

The four-player viewport scenario passes, including a visually inspected Polish 320×568 capture
at 200% root text. The test waits for repaint after responsive canvas resizing rather than
capturing a cleared backing store. Both lair-browser cases pass, including movement, one mob per
lair, reconnect and rematch. Local Compose port8085 runs this same immutable image without a
fixture mount; health/readiness, both bundles, binary identity and two native WebSocket scenarios
pass. The previous accepted
v1.3.33 image remains available for rollback. No hosted service or image registry is claimed.

## v1.3.34 — 2026-12-02

Starting a match expands the complete arena across the available viewport. Own inventory,
effect timers and outcomes remain visible; Match opens roster/settings/rematch/leave actions.
Mobile scores reserve their own row, and transient panels close on recovery without recreating
the renderer. See the [dated match-view record](history/match-view-2026-12-02.md) for screenshots,
check groups and fixture corrections.

- Application source: `7c1a55cf1a38c9201698e346e18d12afafb47387`; later changes are E2E fixtures,
  acceptance documentation and screenshots. Production server rules/CPU policies remain unchanged.
- 7,448 frontend cases, unchanged coverage floors, all 28 default browser scenarios across
  accepted groups, static/contract/repository guards and Kubernetes schemas pass.
- Exact image `sha256:bd00228a0f4344733eb24724207c724d3b65ec969e73d22e4ce629fdf4e1baf1`
  passes the pinned vulnerability gate and isolated Docker Compose/OrbStack runtime acceptance,
  including UI/assets, probes, non-root security and real gameplay WebSockets. The runtime binary
  hash agrees between image and both deployments. Deployment manifests retain their existing limits.
- Bundle budgets remain 399,834/400,000 compressed JS bytes and 17,522/20,000 CSS bytes.

## v1.3.33 — 2026-12-01

The courtyard interface uses a consistent slate-and-brass frame with separate quick-play,
solo and join paths, compact scores, binding-derived key hints and a horizontally bounded
inventory. The arena fits both available dimensions; settings preserve drafts and keyboard
focus, and compact screens retain access to the full room roster. See the
[dated presentation review](history/ui-redesign-2026-12-01.md) for screenshots and design details.

Release audits also required compatible lock updates for `url`/`form_urlencoded`, `cross-spawn`
and `ws`, and a fresh Debian runtime layer. Direct manifests, dependency edges, game rules,
CPU policies, protocol21 and sprite artwork remain unchanged. No overrides or advisory ignores
were added. Moderate lint-tool advisories remain tracked in the backlog; HIGH/CRITICAL gates pass.

### Verification

- Reviewed runtime source: `ef36431b45b26b9f1f6cc9374e5fa99f96316412`. The UI and dependency
  changes received separate independent review. Type checks, lint, unused-code checks, generated
  contracts, scenario mappings and repository guards pass with unchanged limits.
- All 7,441 frontend cases pass in two explicit groups: 7,434 under shuffled coverage (173 files,
  303.53s) and seven generator cases in isolation (8.92s). Coverage is 95.52% lines, 92.54%
  statements, 91.79% functions and 88.88% branches. An earlier concurrent image build caused a
  generator timeout; partitioning retained every case and every existing threshold.
- Ordinary server regression tests pass in debug and release: 881 cases per profile, including
  real sockets and database configuration. The unchanged exhaustive item-mask sweep and five
  isolated CPU timing workloads retain their earlier acceptance; no game-policy changes require
  repeating them for the UI or SQLx URL dependency fix.
- The production bundle stays within existing compressed budgets: JavaScript 399,368/400,000
  bytes and CSS 16,962/20,000 bytes. Native Cargo and npm audits pass their configured gates.
- Accepted image `sha256:2d055f038643fe5b5789dd8fdd136626e0feb5c89b41161906cc3697f3923650`
  carries version 1.3.33 and the reviewed source label. Pinned Trivy 0.74.0 reports zero fixable
  HIGH/CRITICAL findings after refreshing cached Debian packages. Local Compose health/readiness
  and exact image identity pass. Kubernetes manifests are unchanged; no duplicate platform
  rollout or remote CI run is required for this presentation change.
- All nine deployed Chromium scenarios pass: four UI/accessibility/text-resizing cases (6.1s)
  and five live duel, solo/reconnect/rematch, Polish and viewport cases (49.2s). The complete
  four-player HUD and expanded inventory stay contained at every supported size. All nine served
  files match the built bytes, with CSP, `nosniff` and immutable asset caching preserved.

## v1.3.32 — 2026-11-05

Monsters already in their target cell now stop ordinary pursuit instead of treating an
unreachable neighbor as a valid zero-distance route. This prevents off-center wall deadlocks,
while retaining timed bomb/spike escape precedence and stationary contact damage. Navigation4
is bound through private Replay40 with unchanged Easy68/Standard62/Hard70; Replay39/navigation3
and earlier algorithms remain reproducible. Public protocol21, construction, item settings,
CPU scoring and movement speeds stay unchanged.

The real Standard seed3 regression clears a dependent CPU stall without changing its policy:
Seat Four's longest stay in one cell falls from 5,276 to 183 updates, remains alive and wins the
scripted round at update 2,851. A death-only reduction does not pass. The
[diagnosis and physical controls](history/mob-reached-target-2026-11-05.md) distinguish this
bounded result from a general difficulty ranking. Current documentation is updated to navigation4
and Replay40, with historical identities retained.

### Verification

- Clean code source `b16f9beaf14b4a037b8ed624f87fb648d04d1dae` passes the 48-case reference
  runner (12.66s) and 192-case seed sweep (48.74s): all natural results, exact owner/shadow/input
  replay and complete bounded queue/work accounting. All 48 reference reports and 188/192 seed
  reports match navigation3; four Standard/arena3 reports change. Repeated zero-RNG CPU seed
  streams are not independent strength trials.
- Full local debug/release/coverage passes in 1,102.48s: 2,052 core cases, two doctests,
  881 ordinary server cases and five serial native worker cases per profile. Every profile
  completes all 4,194,304 masks in 32 partitions, four workers and no retries. Official coverage
  is 85,362/91,564 lines (93.23%), with 40 raw profiles and the unchanged 90% floor. Formatting,
  strict lint, source caps, core contact/retarget/escape controls and independent review pass.
- Unique Linux run `42082935915` passes that source. Accepted image
  `sha256:74a44fac29bbb1f0e08f4cd618fd10740ce9daeb99b8c77ba5a91757207e0d79`
  carries version 1.3.32 and the tested source label; pinned Trivy 0.74.0 reports no fixable
  HIGH/CRITICAL vulnerabilities.
- Exact-image Compose Standard and restricted OrbStack Kubernetes Hard acceptance pass with
  three moving/bombing CPUs, two moving mobs, pits, protocol21 and an error-free canvas. Nine
  served assets match the accepted baseline with CSP/cache/security policies intact. Temporary
  resources are removed. Unchanged web/API/art/dependency checks and v1.3.31 browser reconnect
  evidence are reused; real socket tests run again in the full native gate.

## v1.3.31 — 2026-11-05

Personal admission encoding derives its recipient from the prepared authoritative seat in both
current and legacy room paths. Removing the redundant argument closes an internal mismatch
opportunity; existing production callers already supplied matching seats, and no externally
reachable exploit was observed. Asymmetric Cloak/Invisible Bombs cases exercise the real encoder.
The Remote Bomb regression now loses its transport after arming, waits beyond the ordinary fuse,
restores the same bomb and action high-water without historical events, then detonates and replays
exactly. Gameplay, physics, CPU policies, API contracts and static assets stay unchanged.

The separate test-only [PR #352](https://github.com/liveweird/grenadiers/pull/352) adds
`scripts/measure-game.sh --cpu-live-soak`. Clean source
`19aea8d665d2152bf798c7130f64457872765274` completes 192 natural full-round episodes in 48.21s
with exact owner/shadow/accepted-input replay and bounded complete queue accounting. Its eight
arena seeds, two simulation roots, two CPU sets, both scripts and all difficulties broaden the
fixed comparison workload. Repeated zero-RNG CPU seed streams are not independent strength samples.
Long stationary spans trigger diagnosis; neither a timeout nor a no-cell-transition span alone
proves a planning defect. Raw accepted evidence is retained under ignored
`target/quality-review/soak-accepted-measurements/`.

### Verification

- Clean candidate `997254f789934313b29943d39c5bc24cbdcea50a` passes the complete local
  debug/release/coverage gate in 1,162.11s: 2,048 core cases, two doctests, 876 ordinary
  server cases and five serial native worker cases per profile. Every profile completes all
  4,194,304 masks in 32 partitions with four workers and no retries. Official coverage is
  85,011/91,218 lines (93.20%), with 40 raw profiles and the unchanged 90% floor.
- Unique Linux run `42075154907` passes that same source. Independent review found no issues;
  formatting, strict lint, repository pins and source caps pass. Unchanged web/API/art/dependency
  checks are reused under the local-first policy.
- Accepted image `sha256:aea33c5687ed24e1a31194677a152f414597a5b18901cd80724483b10b0a9100`
  carries version 1.3.31 and the tested source label. Pinned Trivy 0.74.0 reports no fixable
  HIGH/CRITICAL vulnerabilities. Isolated Compose Hard and restricted OrbStack Kubernetes Easy
  checks pass with three moving/bombing CPUs, two moving mobs, pits, protocol21 and an error-free
  canvas. All nine served assets match the accepted baseline, including CSP/cache/security checks.
- All three classic browser reconnect scenarios pass against that exact candidate in 48.2s.
  The first setup attempt used an invalid repository-qualified image ID; correcting the local
  recipe required no product change. Temporary projects, namespace and port-forward are removed.
  The preceding v1.3.30 baseline also passed all three scenarios.

## v1.3.30 — 2026-11-05

Hard70 can choose a substantially nearer visible Farm before a distant fresh opponent pursuit.
The bounded stage preserves the original total order, vetoes promotion whenever an eligible
Collect exists, keeps ties/immediate attacks and retains normal commitments and target deferral.
It adds no planting authority, forecast or RNG draw; complete physical escape/contact proofs
and the 65,536-work ceiling remain intact. Easy68/Standard62 stay current. Private Replay39
closes the selected family; Replay38/37 remain unchanged.

In the paired generated seed53 scene, Seat Four accepts its productive bomb at running update
25 instead of 199: 174 updates (2.9 seconds) earlier. Its actual bomb uniquely contributes to a
named block's destruction under simultaneous detonations, survives the full flame window and
moves afterward. In the fixed 48-case comparison, Hard places 140 bombs versus 74 and records
10 pickup events versus zero; Easy/Standard's 32 complete results remain identical. These are
scoped workloads, not a general strength ranking. See the
[decision and physical evidence](history/cpu-farming-opportunity-2026-11-05.md).

### Verification

- Clean source `3be8925587ace310d68a8be58d99d5eeec06e246` passes the actual 48-case release
  runner in 10.55 seconds: all natural outcomes, exact owner/shadow/input replay, bounded complete
  queue/work accounting. Independent review findings are resolved; fixture attribution includes
  every detonation view and nonzero work, with valid deterministic zero-RNG receipts.
- Full local debug/release/coverage passes: 2,048 core cases and two doctests, 876 ordinary server
  cases and five serial native timing cases per profile. Each profile completes all 4,194,304
  masks with 32 partitions, four workers and no retries. Official coverage is 85,016/91,220 lines
  (93.20%) with 40 raw profiles, above the unchanged 90% floor. Wall time is 1,087.05 seconds.
- Focused selector/pickup/pressure/commitment/pit/budget controls, actual owner progress,
  canonical profiles, current/archived workers, lifecycle/replay and inherited combination
  proofs pass. Strict Clippy, formatting and the actual repository/source-cap gate pass.
- [Linux debug/release checks](https://github.com/liveweird/grenadiers/actions/runs/41964004986)
  pass on the same source. Unchanged web/API/artwork/E2E/deployment and third-party dependency
  inputs reuse their unaffected v1.3.29 acceptance.
- Exact-image Compose/Hard and restricted local OrbStack Kubernetes/Easy pass with three moving,
  bombing CPUs, moving mobs, configured spikes, protocol21, rendered canvas and no browser errors.
  Nine served assets, security/cache/CSP headers, readiness and probes pass. Pinned Trivy reports
  zero fixable high/critical findings. Temporary projects, namespace and forwarder are removed.

The accepted image is `sha256:df6523aa3411587b489e2aa70e17feac087f5b2b1a93330bacf922afc78dd305`, labelled v1.3.30 and source
`3be8925587ace310d68a8be58d99d5eeec06e246`. Later release-document changes preserve the verified
code. Promote this exact image and retain v1.3.29 for rollback.

## v1.3.29 — 2026-11-05

Hard69 requires actual actor displacement before the existing strategic-progress test may
renew a deadline. A moving rival or recomputed approach alone cannot keep a stationary CPU's
goal alive. Cell/subcell progress, failed-target deferral and older policy semantics are retained.
Easy68/Standard62 stay current; private Replay38 closes the new Hard family while Replay37
remains unchanged. The same canonical Hard67/69 controllers share the existing physical
owned-bomb combination proof.

The targeted selector regression establishes this fix. All 48 live reference cases remain
identical to v1.3.28 after omitting the Hard profile label and replay exactly. A separate ordered
seed53 comparison identifies distant opponent pursuit as the opening-bomb delay; this release
does not claim to correct that tradeoff. See the
[accounting and physical evidence](history/cpu-actor-progress-2026-11-05.md).

### Verification

- Clean source `81090d38e54de5f86601ae1f188f6a7400bbc997` passes the 48-case release measurement
  runner in 10.83 seconds: all natural results, exact owner/shadow/input replay, bounded complete
  queue/work accounting. Independent review findings and the source-size cleanup are resolved.
- Full local debug/release/coverage passes: 2,035 core cases and two doctests, 866 ordinary server
  cases and five serial native timing cases per profile. Every profile completes all 4,194,304
  masks with 32 partitions, four workers and no retries. Official coverage is 84,289/90,477 lines
  (93.16%) with 40 raw profiles, above the unchanged 90% floor. Wall time is 1,092.97 seconds.
- The actual queued Hard69 combination witness collects capacity, overlaps a useful second bomb,
  attributes extra destruction, survives both flame windows and resumes settled movement.
  Profile/worker parity, handoff negatives, current/archived replay and lifecycle checks pass.
  Strict formatting, Clippy and repository gates pass. The large ordered diagnostic stays opt-in.
- [Linux debug/release checks](https://github.com/liveweird/grenadiers/actions/runs/41959652755)
  pass on the same source. Web/API/artwork/E2E/deployment and third-party dependency inputs are
  unchanged; their unaffected v1.3.28 checks are reused.
- Fresh exact-image Compose/Hard and restricted local OrbStack Kubernetes/Easy checks pass with
  three moving/bombing CPUs, moving mobs, spikes, protocol21, rendered canvas and no browser errors.
  Nine assets, security/cache/CSP headers, probes and readiness pass. The accepted runtime retains
  the Debian security refresh; pinned Trivy reports zero fixable high/critical findings. Temporary
  projects, namespace and forwarder are removed.

The accepted image is `sha256:c2cf1e226560d517dc4751fc3529d30b75b4c356fb73ba3f38f07f8ef89e5b4d`, labelled v1.3.29 and source
`81090d38e54de5f86601ae1f188f6a7400bbc997`. Later release-document changes preserve the verified
code. Promote this exact image and retain v1.3.28 for rollback.

## v1.3.28 — 2026-11-05

Easy68 restores the intended bounded pause after completed certified ordinary navigation and
confirmed physical Stop. The fixed 12-tick deadline cannot be extended by publications, and
fresh danger bypasses it. Distant pits and storm clouds no longer disable stationary pacing.
Standard62/Hard67 planning, physics, generation and archived Easy62 remain unchanged. Private
Replay37 closes the selected family; Replay36 retains its exact evaluation constructor.

The matched live matrix completes all 48 episodes naturally with exact shadow/input replay.
Easy records 340 completed pauses in 14 of 16 cases and 1,380 deferred planning publications.
All 32 complete Standard/Hard results equal v1.3.27 after omitting the new zero cadence field.
This establishes exercised pacing, not a strength ranking. See the
[acceptance record](history/cpu-easy-cadence-2026-11-05.md).

### Verification

- Clean source `dd0130f22229395599d47bd45c738927aeaaca20` passes the actual release measurement
  runner in 10.93 seconds. Independent review, strict Clippy, formatting and repository gates pass.
- Full local debug/release/coverage passes: 2,028 core cases and two doctests, 857 ordinary server
  cases and five isolated native timing cases per profile. Each profile completes all 4,194,304
  item masks with 32 partitions, four workers and no retries. Official LCOV coverage is
  83,875/90,024 lines (93.17%), above the unchanged 90% floor, with 40 raw profiles. Wall time is
  1,114.93 seconds. The native Easy episode proves pause, settled-cell resume, bomb use and bypass.
- [Linux debug/release checks](https://github.com/liveweird/grenadiers/actions/runs/41953856903)
  pass on the same source. Unchanged web/API/artwork/E2E/deployment and third-party dependency
  inputs reuse the preceding release's unaffected checks; local Cargo package versions alone change.
- The first image passed Compose but its fresh pinned scan found fixable high-severity
  CVE-2026-109518 in cached Debian apt/libapt-pkg6.0 2.6.1. A runtime-only cache refresh installs
  2.6.2; its exact replacement image reports zero fixable high/critical findings. The rejected
  image is not promoted. Source tests remain valid; runtime acceptance is repeated on the refresh.
- Refreshed-image Compose and restricted local OrbStack Kubernetes pass authenticated protocol21,
  three moving/bombing CPUs (Easy and Hard), two moving mobs, spikes and rendered canvas without
  browser errors. All nine served assets, CSP/cache/security headers, readiness and probes pass.
  Temporary projects, namespace and forwarding process are removed.

The accepted image is `sha256:16a7c734bfac94aa39c8421436c05ed71fe2f64ce7b28c381d66aad1ef89cbbe`, labelled v1.3.28 and source
`dd0130f22229395599d47bd45c738927aeaaca20`. Later release-document changes preserve the verified
code. Promote this exact image and retain v1.3.27 for rollback.

## v1.3.27 — 2026-11-05

A separate `--cpu-live-rounds` measurement now exercises the actual live four-seat owner with
matched Easy62/Standard62/Hard67 worlds, independent seed axes and live settings. Test-only
operation tracing drives the existing recorder as a shadow; complete owner/shadow/accepted-input
replay inspections must agree. Living mobility, real events, intent snapshots and complete
queue/work metrics replace inference from proposals. Production recording remains disabled.
Archived measurement modes keep their meanings.

All 48 cases terminate naturally and replay exactly. Both CPU seed sets make zero RNG draws,
so there are eight distinct arena/script trajectories per level. Easy and Standard match in
this sample because current cadence gates are unreachable. Hard records fewer bombs and more
work; the sample does not establish general strength. See the
[dated comparison](history/cpu-live-evaluation-2026-11-05.md) and
[measurement guide](game/cpu-evaluation.md#live-roster-difficulty-comparison).

### Verification

- Clean source `b0ccf05e85930a5fbf0bf33fdeb82b9672da2af7` passes the real release runner and
  all 48 cases with actual bot work, movement, full queue accounting and exact replay. The initial
  gameplay run passed before sandboxed BSD timing failed; the authorized resource-capture rerun
  completes in 10.45 seconds. All deterministic results match between those runs.
- Full local debug/release/coverage passes on the same source: 2,022 core tests and two doctests,
  845 ordinary server cases and four isolated timing cases per profile. All 4,194,304 item masks
  pass per profile with 32 partitions, four workers and no retries. Coverage is 83,048/89,145 lines
  (93.16%), above the unchanged 90% floor, with 40 raw profiles; wall time is 1,044.19 seconds.
- Strict lint, formatting, source-size and repository gates pass. Independent review findings
  about runtime identity, nonvacuous progress, overflow/admission tracing, alive-only mobility,
  last-update outcomes and comparison fairness are resolved.
  [Linux debug/release checks](https://github.com/liveweird/grenadiers/actions/runs/41947456847)
  pass on the same source.
- Web/API/assets/E2E/deployment and third-party dependencies are unchanged from v1.3.26; reuse
  its unaffected web/browser/static/audit results. Fresh same-image Compose and restricted
  OrbStack Kubernetes smoke checks pass with three moving/bombing Hard CPUs, two moving mobs,
  spikes, authenticated protocol21 and rendered canvas. Nine served assets, CSP/cache/security,
  probes and readiness pass. Pinned Trivy reports zero fixable high/critical findings. Temporary
  resources are removed.

The accepted image is `sha256:d3b7794c8880f8500a37648ba0debbfb387429204a60e2a4a3dab54a66d5a6fe`, labelled v1.3.27 and source
`b0ccf05e85930a5fbf0bf33fdeb82b9672da2af7`. Later release-document changes preserve the verified
code. Promote this exact image and retain v1.3.26 for rollback.

## v1.3.26 — 2026-11-05

Hard67 can use spare capacity for a useful second bomb from a confirmed refuge while its first
owned timed bomb is live. Complete present/absent proofs preserve both flame horizons, and
admission binds the exact handoff, stop time and Hard67 capability. Decline or rejection retains
the installed route and live memory/RNG. Ordinary planning remains Hard66; Easy/Standard62,
generation7, pit-layout2, gameplay21/rules10 and ContactV2 remain unchanged. Private replay36
closes the combination family.

The paired queued-owner scene collects real capacity, overlaps two distinct bombs, attributes
additional block destruction to the second bomb's sole detonation, survives both flame windows
and makes settled-cell progress. Six generated reference cases retain identical Hard66/67
recorded metrics. This establishes a scoped opportunity, not a general strength claim. See the
[physical evidence](history/cpu-owned-combinations-2026-11-05.md) and
[contract](game/cpu-contracts.md#owned-bomb-combinations).

### Verification

- Frozen source `4a0c9e288ccc2ed163ea78d840d9cda71522b421` passes full local Rust checks:
  2,022 core tests and two doctests, 836 ordinary server cases and four isolated timing cases
  per debug/release/coverage profile. All 4,194,304 item masks pass per profile with 32 partitions,
  four workers and no retries. Coverage is 82,479/88,528 lines (93.17%), above the unchanged
  90% floor, with 40 raw profiles. Wall time is 1,063.10 seconds.
- Isolated native Hard67 pacing passes in 34.62 seconds on the source-equivalent candidate.
  Independent review findings are resolved. Strict formatting/lint, repository and source-size
  checks pass. The initial full command stopped before tests on a test-fixture Clippy expression;
  its equivalent explicit `if/else` correction passes the restarted full gate.
- [Linux debug/release checks](https://github.com/liveweird/grenadiers/actions/runs/41942652293)
  pass on `df3bff9d749f3bf76afbfdddffffeb9a219fc1cc`. The final candidate differs only in that
  equivalent test-fixture expression; the platform run was reused without duplication.
- Web/API/assets/E2E/deployment inputs and third-party dependency resolution are unchanged from
  v1.3.25; reuse its web/static/tooling/schema/dependency-policy, npm-audit and five Chromium
  scenario results. Fresh same-image Compose and restricted OrbStack Kubernetes smoke checks
  pass with three moving/bombing Hard CPUs, two moving mobs, configured spikes and rendered
  canvas. All nine served assets are byte-identical; CSP/cache/security, probes and readiness
  pass. Pinned Trivy reports zero fixable high/critical findings. Temporary resources are removed.

The accepted image is `sha256:504132bd017de9a6f6883c5a35bb02634a66cd588930e823c75efe01c5f3e97b`, labelled v1.3.26 and source
`4a0c9e288ccc2ed163ea78d840d9cda71522b421`. Later release-document changes preserve the verified
code. Promote this exact image and retain v1.3.25 for rollback.

## v1.3.25 — 2026-11-05

Hard66 can prefer a visibly contested capacity/range upgrade over an equally useful, equally
close uncontested alternative when choosing a fresh goal. Existing commitments remain stable.
The comparison uses bounded public-state distances; movement and planting proofs retain their
existing authority. Easy/Standard62, generation7, pit-layout2, gameplay21/rules10 and ContactV2
remain unchanged; private replay35 closes the pickup family.

The paired queued-owner scene proves actual contested collection, an available alternative and
subsequent cell progress. Six generated reference cases record identical Hard65/Hard66 metrics;
the demonstrated improvement is this tie decision, not a general strength claim. See the
[physical evidence](history/cpu-pickup-contention-2026-11-05.md) and
[contract](game/cpu-contracts.md#hard-pickup-contention).

### Verification

- Frozen source `a2b0ea04bc5f96f13082275069e5e89af6cfa8fe` passes full local Rust checks:
  2,017 core tests and two doctests, 826 ordinary server cases and four isolated timing cases
  per debug/release/coverage profile. All 4,194,304 item masks pass per profile with 32 partitions,
  four workers and no retries. Coverage is 81,313/87,318 lines (93.12%), above the unchanged 90%
  floor, using 40 raw profiles. Wall time is 1,044.19 seconds.
- The separate native Hard66 pacing test passes with lairs off/on in 34.64 seconds. Independent
  review findings are resolved; formatting, strict Clippy, repository and source-size checks pass.
  [Linux debug/release checks](https://github.com/liveweird/grenadiers/actions/runs/41936538403)
  pass on the same source.
- Web/API/assets/E2E/build/deployment configuration and third-party dependency resolution are
  unchanged from v1.3.24. Reuse its web/static/tooling/schema/dependency-policy and npm-audit
  results; only the two local Cargo package versions changed in the lockfile. Exact served-file
  equivalence and fresh runtime/image acceptance are recorded below.

- The initial five-scenario Chromium run passed four cases; the duel's three-second result UI
  assertion missed its window despite agreeing authoritative results. An isolated rerun of that
  unchanged scenario passed in 24.1 seconds against the same image. Short-lived browser lifecycle
  assertions now explicitly share the quiet-host rule in contributor guidance.
- The first Kubernetes smoke helper expected diagnostics while its test overlay disabled them.
  Correcting the disposable test overlay enables the existing diagnostic assertions; production
  deployment defaults and application code remain unchanged. Failed-run logs are retained.
- The completed Compose and restricted OrbStack Kubernetes smoke checks pass with three moving/
  bombing Hard CPUs, two moving mobs, rendered canvas and configured spikes. Exact-image asset,
  CSP, cache, readiness, probe and security checks pass. Temporary resources are removed.
  Pinned Trivy 0.74.0 reports zero fixable high/critical findings.

The accepted image is `sha256:06b8a4cf4c7e8e5a51bad445eb12a5ad7a7a209e5fbe22c827b26d73b9cbe302`, labelled v1.3.25 and source
`a2b0ea04bc5f96f13082275069e5e89af6cfa8fe`. Later release-document changes preserve the verified
code. Promote this exact image and retain v1.3.24 for rollback.

## v1.3.24 — 2026-11-04

Hard65 can conditionally plant beside visible stationary rival bombs and clear a forward wall
while retaining its opponent goal. After interruption it can prove a fresh nonmanual OwnEscape
route through its owned bombs' complete flame lifetime. New contradictory publications still
revoke authority. These are visible-state predictions, not guarantees against unseen actions or
loot. Easy/Standard62, generation7, pit-layout2, gameplay21/rules10, navigation3 and ContactV2
remain unchanged; private replay34 closes the new CPU family.

The controlled queued match has two useful surviving plants. An actual safe pose correctly uses
stationary recovery; a separately labelled unsafe-position counterfactual proves a directional
escape. The fixed comparison is mixed, with slightly fewer plants and more stalled-objective
switches despite fewer ever-eliminated seats and more completed-objective switches. It does not
establish a general strength increase. See the [dated evidence](history/reactive-hard-cpu-2026-11-04.md)
and [planning contract](game/cpu-contracts.md#reactive-hard-planning).

### Verification

- Full local Rust verification passes on `a5fced0840c4cce4f505a49fb076faaa862b79a3`:
  2,004 core tests and two doctests, 818 ordinary server cases and four isolated timing cases
  in each debug/release/coverage profile. All 4,194,304 item masks pass per profile with
  32 partitions, four workers and no retries. Coverage is 80,756/86,740 lines (93.10%), above
  the unchanged 90% floor, using 40 raw profiles. Wall time is 1,033.65 seconds.
- The separate native Hard65 production-pacing test passes with lairs off/on in 31.74 seconds.
  Independent review findings are resolved; strict Clippy, formatting, repository and size gates pass.
  [Linux debug/release verification](https://github.com/liveweird/grenadiers/actions/runs/41926894973)
  passes on the same verification source.
- Web coverage passes 172 files/7,435 tests, with 95.51% lines, 92.54% statements, 91.77% functions
  and 88.90% branches. API/type/validator drift, lint, Knip and E2E static checks pass,
  including 122 scenario-documentation matches.
  Compressed JS is 399,060/400,000 bytes; CSS is 16,228/20,000. All nine exact-image web files
  are byte-identical to v1.3.23.
- Five Chromium scenarios pass. Compose and restricted OrbStack Kubernetes verify the same image,
  three moving/bombing Hard CPUs, two spawned/moving mobs, probes and security settings. Temporary
  stacks/namespaces are removed. Rust dependency policies and high-severity npm audits pass;
  existing moderate findings remain 10 web/11 E2E. Pinned Trivy reports zero fixable high/critical findings.

The accepted image is `sha256:724b6f06bf3f37900caea7eae9006a4e7028a31bff7f1a1cb7dd9d51466875b7`,
labelled v1.3.24 and build source `14e5392482af02c3c427a0abb5e71852a94d2acf`. The later verification
commit corrects only two `#[cfg(test)]` fixture modules and a history document. Independent review
confirmed that production compilation excludes those changes; Docker build contexts are not
claimed byte-identical. Image labels retain the actual build source. Later release-document
changes leave the verified code unchanged. Promote this exact image and retain v1.3.23 for rollback.

## v1.3.23 — 2026-11-04

New matches reserve a connected floor ring around each lair and keep spike pits away from its
spawn exits. Weighted generator7 retains the accepted ×1–×10 Bomb Capacity selection setting;
new live rooms still select ×5. Construction consumes no additional randomness, preserves
uncarved contents and spawn reservations, and uses lair-aware pit-layout2 on every board.

CPU62 on Easy/Standard and CPU64 on Hard retain certified escape authority through the full
own-bomb flame horizon and accept crossed route anchors. Hard64 can reuse a complete ineffective
attack proof for useful visible-block demolition at the same certified origin. The work ceiling,
contact/Teleporter guards, collision rules and recipient privacy remain unchanged.

Gameplay21/rules10/navigation3/ContactV2 remain paired. Private replay33 binds the new
construction, accepted settings and CPU family. Published generator6/replay32/CPU60–61 and
archived policies retain their exact semantics. Production replay recording/export stays disabled.
See [generation](game/generation.md), [CPU behavior](game/multiplayer-cpu.md#recovery-and-initial-demolition)
and the [live arena example](screenshots/lair-clearance.png).

### Verification

- Frozen source `5a18d0ebfdd3d70cbfb06151e598662416d418a3` passes the full local Rust gate:
  1,995 core tests and two doctests, 804 ordinary server cases and four isolated native cases
  in each debug/release/coverage profile. All 4,194,304 item masks pass per profile in 32 partitions
  with four workers and no retries. Coverage is 78,525/84,383 lines (93.06%), above the unchanged
  90% floor, from 40 raw profiles. The gate took 952.002 seconds. Formatting, strict Clippy,
  repository and source-size checks pass. Two independent reviews found no actionable defects.
- The actual queued generator7/×5 Hard witness places all three CPU bombs at tick190,
  detonates them at370 and confirms all three owners alive after complete finite-flame clearance
  at400. Five blocks are destroyed and lair mobs spawn/move. The all-board/difficulty/lair-mode
  queued matrix passes. The new native Hard64 test is also run separately with two real workers
  at production pacing, with lairs off/on; its ordinary-suite ignore prevents timing contention.
- Distinct Linux debug/release workspace tests and doctests pass in
  [41900316646](https://github.com/liveweird/grenadiers/actions/runs/41900316646).
- Full web coverage passes 172 files/7,435 tests: lines 95.51%, statements 92.54%, functions
  91.77%, branches 88.90%. API/type/validator drift, lint, Knip and E2E static/scenario checks pass.
  Compressed JS is 399,060/400,000 bytes and CSS 16,228/20,000. The exact image's nine served
  web files, including the atlas and branding, are byte-identical to v1.3.22.
- Five exact-image Chromium cases pass: authentication, keyboard duel/Axe, shared settings,
  responsive lobby and rendered four-player HUD. Compose and restricted Kubernetes both pass
  with three moving, bombing Hard CPUs and two spawned, moving mobs; no browser errors occur.
  Pit/lair separation, image identity, probes and container security assertions pass. Temporary
  stacks/namespaces are removed. Dependency audits pass with 10 web/11 E2E moderate findings
  and no high/critical findings; pinned Trivy reports zero fixable high/critical vulnerabilities.

The accepted image is `sha256:b707492ab49e08e53b9355f23611c1d0591b08b12e2ee57789ab412dfd6065e8`,
labelled v1.3.23 and the frozen source above. Later documentation commits leave its build inputs
unchanged. Retain the accepted v1.3.22 image for rollback. This release makes no claim that every
combat episode is survivable or that conservative unsupported planning cases are solved; those
remain explicit CPU design boundaries and backlog work.

## v1.3.22 — 2026-11-02

Bomb Capacity drop weight is configurable from ×1 to ×10, defaulting to ×5 for new games.
Restore selects 5, Classic selects 1 and All on/off preserve the number. The value changes only
selection weight: concealment stays 30%, item switches and Oil suppression remain unchanged.
With all optional items enabled, the Bomb Capacity share rises from 9.09% to 33.33%; with them
disabled, from 40% to 76.92%. It is not a fivefold absolute probability.

Gameplay21 carries the checked multiplier through settings, revisions, reconnect, rounds,
rematches and CPU observations. Generator6 remains deterministic for complete accepted inputs.
Private replay32 records weighted construction and updates; historical formats reject nonlegacy
multiplier provenance before execution. Rules10, navigation3, ContactV2 and CPU60/61 remain.

### Verification

- Frozen Rust source passes debug/release/coverage: 1,980 Core tests and two doctests, 789 ordinary
  server cases plus four isolated native worker cases per profile. Every one of 4,194,304 item
  masks passes in each profile with 32 partitions/four workers and no retries. Coverage is
  75,716/81,360 lines (93.06%), above the unchanged 90% floor; 40 raw profiles feed the report.
  The full gate took 1,021.693 seconds. Current CPU opening helpers assert gameplay21/generator6/
  weight 5 before driving the existing seeded progress cases. Formatting, strict Clippy and
  source-size checks pass; independent domain, contract, server and web reviews are clear.
- Distinct Linux debug/release workspace units and doctests pass in run
  [41392820007](https://github.com/liveweird/grenadiers/actions/runs/41392820007).
- Fresh shuffled web coverage passes 172 files/7,435 tests: lines 95.51%, statements 92.54%,
  functions 91.77%, branches 88.90%, above unchanged floors. Focused regressions pass 173 cases.
  API/contracts, lint, Knip, validator parity, E2E static checks and 122 scenario mappings pass.
  Compressed JS is 399,060/400,000 bytes; CSS 16,228/20,000. Compact v21 validator output omits
  unused error prose while retaining all constraints, all-errors collection, paths and keywords.
- Five exact-image Chromium scenarios pass: authentication, native keyboard duel/Axe, shared
  settings, lobby containment and painted four-player play/dense HUD across supported sizes.
  The settings flow verifies ×5 defaults, ×1 Classic, bulk retention, a shared ×10 update,
  readiness reset, reconnect persistence and locking. English and Polish 320px controls are
  visually checked: [English](screenshots/bomb-drop-weight-en.png),
  [Polish 320px](screenshots/bomb-drop-weight-pl-320.png).
- Compose and restricted Kubernetes pass with three moving, bomb-using CPUs and no browser errors.
  Dependency policies and high-severity audits pass; existing moderate findings remain 20 web/12
  E2E. Pinned Trivy reports zero fixable high/critical findings. Temporary stacks/namespaces are
  removed. All five arena/branding images retain their accepted bytes.

### Artifact, upgrade and rollback

Rust verification source: `7a011e7be68257426df0f59e014d9fef5b3daa2f`.
Accepted application/image source: `06d4a5a91123fdedf53d29a18d027ed37e5d8279`.
The difference is limited to reviewed browser fixture isolation and accessible inventory naming;
Rust and API inputs are unchanged; the full web and exact-image checks cover those browser changes.
Accepted image: `sha256:edb4dcbc5aec8da0764a5bad1ff2bcb5b151cfe13545e5cb2b7b00f7a73930d8`.

The exact image runs on localhost:8085. Labels, restricted container settings, health/readiness,
headers/CSP/cache and all nine served files pass, plus fresh three-Hard-CPU play at weight 5.
Reload browser tabs after deploying the paired server/web image: older wire versions are rejected
before credential claim. The v1.3.21 immutable image/override remain for rollback. In-memory
matches do not survive restart. No hosted service or production registry is configured.

<a id="v1321--2026-11-02"></a>
The [v1.3.21 record](history/releases.md#v1321--2026-11-02) is preserved in release history.

<a id="v1320--2026-11-02"></a>
The [v1.3.20 record](history/releases.md#v1320--2026-11-02) is preserved in release history.

<a id="v1319--2026-11-02"></a>
The [v1.3.19 record](history/releases.md#v1319--2026-11-02) is preserved in release history.

<a id="v1318--2026-11-02"></a>
The [v1.3.18 record](history/releases.md#v1318--2026-11-02) is preserved in release history.

<a id="v1317--2026-11-02"></a>
The [v1.3.17 record](history/releases.md#v1317--2026-11-02) is preserved in release history.

<a id="v1316--2026-11-02"></a>
The [v1.3.16 record](history/releases.md#v1316--2026-11-02) is preserved in release history.

<a id="v1315--2026-11-01"></a>
The [v1.3.15 record](history/releases.md#v1315--2026-11-01) is preserved in release history.

<a id="v1314--2026-11-01"></a>
The [v1.3.14 record](history/releases.md#v1314--2026-11-01) is preserved in release history.

<a id="v1313--2026-11-01"></a>
The [v1.3.13 record](history/releases.md#v1313--2026-11-01) is preserved in release history.

<a id="v1312--2026-11-01"></a>
The [v1.3.12 record](history/releases.md#v1312--2026-11-01) is preserved in release history.

<a id="v1311--2026-11-01"></a>
The [v1.3.11 record](history/releases.md#v1311--2026-11-01) is preserved in release history.

<a id="v1310--2026-11-01"></a>
The [v1.3.10 record](history/releases.md#v1310--2026-11-01) is preserved in release history.

<a id="v139--2026-11-01"></a>
The [v1.3.9 record](history/releases.md#v139--2026-11-01) is preserved in release history.

<a id="v138--2026-11-01"></a>
The [v1.3.8 record](history/releases.md#v138--2026-11-01) is preserved in release history.

<a id="v137--2026-11-01"></a>
The [v1.3.7 record](history/releases.md#v137--2026-11-01) is preserved in release history.

<a id="v136--2026-11-01"></a>
The [v1.3.6 record](history/releases.md#v136--2026-11-01) is preserved in release history.

<a id="v135--2026-11-01"></a>
The [v1.3.5 record](history/releases.md#v135--2026-11-01) is preserved in release history.

<a id="v134--2026-11-01"></a>
The [v1.3.4 record](history/releases.md#v134--2026-11-01) is preserved in release history.

<a id="v133--2026-11-01"></a>
The [v1.3.3 record](history/releases.md#v133--2026-11-01) is preserved in release history.

<a id="v132--2026-11-01"></a>
The [v1.3.2 record](history/releases.md#v132--2026-11-01) is preserved in release history.

<a id="v131--2026-11-01"></a>
The [v1.3.1 record](history/releases.md#v131--2026-11-01) is preserved in release history.

<a id="v130--2026-11-01"></a>
The [v1.3.0 record](history/releases.md#v130--2026-11-01) is preserved in release history.

<a id="v125--2026-11-01"></a>
The [v1.2.5 record](history/releases.md#v125--2026-11-01) is preserved in release history.

<a id="v124--2026-11-01"></a>
The [v1.2.4 record](history/releases.md#v124--2026-11-01) is preserved in release history.

<a id="v123--2026-11-01"></a>
The [v1.2.3 record](history/releases.md#v123--2026-11-01) is preserved in release history.

<a id="v122--2026-10-31"></a>
The [v1.2.2 record](history/releases.md#v122--2026-10-31) is preserved in release history.

<a id="v121--2026-10-31"></a>
The [v1.2.1 record](history/releases.md#v121--2026-10-31) is preserved in release history.

<a id="v120--2026-10-31"></a>
The [v1.2.0 record](history/releases.md#v120--2026-10-31) is preserved in release history.

<a id="v118--2026-10-31"></a>
The [v1.1.8 record](history/releases.md#v118--2026-10-31) is preserved in release history.

<a id="v117--2026-10-31"></a>
The [v1.1.7 record](history/releases.md#v117--2026-10-31) is preserved in release history.

<a id="v116--2026-10-31"></a>
The [v1.1.6 record](history/releases.md#v116--2026-10-31) is preserved in release history.

<a id="v115--2026-10-31"></a>
The [v1.1.5 record](history/releases.md#v115--2026-10-31) is preserved in release history.

<a id="v114--2026-10-31"></a>
The [v1.1.4 record](history/releases.md#v114--2026-10-31) is preserved in release history.

<a id="v113--2026-10-31"></a>
The [v1.1.3 record](history/releases.md#v113--2026-10-31) is preserved in release history.

<a id="v112--2026-10-31"></a>
The [v1.1.2 record](history/releases.md#v112--2026-10-31) is preserved in release history.

<a id="v111--2026-10-31"></a>
The [v1.1.1 record](history/releases.md#v111--2026-10-31) is preserved in release history.

<a id="v110--2026-10-31"></a>
The [v1.1.0 record](history/releases.md#v110--2026-10-31) is preserved in release history.

<a id="v106--2026-10-31"></a>
The [v1.0.6 record](history/releases.md#v106--2026-10-31) is preserved in release history.

<a id="v105--2026-10-31"></a>
The [v1.0.5 record](history/releases.md#v105--2026-10-31) is preserved in release history.

<a id="v104--2026-10-31"></a>
The [v1.0.4 record](history/releases.md#v104--2026-10-31) is preserved in release history.

<a id="v103--2026-10-31"></a>
The [v1.0.3 record](history/releases.md#v103--2026-10-31) is preserved in release history.

<a id="v102--2026-10-31"></a>
The [v1.0.2 record](history/releases.md#v102--2026-10-31) is preserved in release history.

<a id="v101--2026-10-30"></a>
The [v1.0.1 record](history/releases.md#v101--2026-10-30) is preserved in release history.

<a id="v100--2026-10-30"></a>
The [v1.0.0 record](history/releases.md#v100--2026-10-30) is preserved in release history.

<a id="v03118--2026-10-29"></a>
The [v0.3.118 record](history/releases.md#v03118--2026-10-29) is preserved in release history.

<a id="v03117--2026-10-29"></a>
The [v0.3.117 record](history/releases.md#v03117--2026-10-29) is preserved in release history.

<a id="v03116--2026-10-29"></a>
The [v0.3.116 record](history/releases.md#v03116--2026-10-29) is preserved in release history.

<a id="v03115--2026-10-29"></a>
The [v0.3.115 record](history/releases.md#v03115--2026-10-29) is preserved in release history.

<a id="v03114--2026-10-29"></a>
The [v0.3.114 record](history/releases.md#v03114--2026-10-29) is preserved in release history.

<a id="v03113--2026-10-29"></a>
The [v0.3.113 record](history/releases.md#v03113--2026-10-29) is preserved in release history.

<a id="v03112--2026-10-29"></a>
The [v0.3.112 record](history/releases.md#v03112--2026-10-29) is preserved in release history.

<a id="v03111--2026-10-28"></a>
The [v0.3.111 record](history/releases.md#v03111--2026-10-28) is preserved in release history.

<a id="v03110--2026-10-28"></a>
The [v0.3.110 record](history/releases.md#v03110--2026-10-28) is preserved in release history.

<a id="v03109--2026-10-28"></a>
The [v0.3.109 record](history/releases.md#v03109--2026-10-28) is preserved in release history.

<a id="v03108--2026-10-28"></a>
The [v0.3.108 record](history/releases.md#v03108--2026-10-28) is preserved in release history.

<a id="v03107--2026-10-28"></a>
The [v0.3.107 record](history/releases.md#v03107--2026-10-28) is preserved in release history.

<a id="v03106--2026-10-28"></a>
The [v0.3.106 record](history/releases.md#v03106--2026-10-28) is preserved in release history.

<a id="v03105--2026-10-28"></a>
The [v0.3.105 record](history/releases.md#v03105--2026-10-28) is preserved in release history.

<a id="v03104--2026-10-28"></a>
The [v0.3.104 record](history/releases.md#v03104--2026-10-28) is preserved in release history.

<a id="v03103--2026-10-28"></a>
The [v0.3.103 record](history/releases.md#v03103--2026-10-28) is preserved in release history.

<a id="v03102--2026-10-28"></a>
The [v0.3.102 record](history/releases.md#v03102--2026-10-28) is preserved in release history.

<a id="v03101--2026-10-28"></a>
The [v0.3.101 record](history/releases.md#v03101--2026-10-28) is preserved in release history.

<a id="v03100--2026-10-28"></a>
The [v0.3.100 record](history/releases.md#v03100--2026-10-28) is preserved in release history.

<a id="v0399--2026-10-28"></a>
The [v0.3.99 record](history/releases.md#v0399--2026-10-28) is preserved in release history.

<a id="v0398--2026-10-27"></a>
The [v0.3.98 record](history/releases.md#v0398--2026-10-27) is preserved in release history.

<a id="v0397--2026-10-27"></a>
The [v0.3.97 record](history/releases.md#v0397--2026-10-27) is preserved in release history.

<a id="v0396--2026-10-27"></a>
The [v0.3.96 record](history/releases.md#v0396--2026-10-27) is preserved in release history.

<a id="v0395--2026-10-27"></a>
The [v0.3.95 record](history/releases.md#v0395--2026-10-27) is preserved in release history.

<a id="v0394--2026-10-27"></a>
The [v0.3.94 record](history/releases.md#v0394--2026-10-27) is preserved in release history.

<a id="v0393--2026-10-27"></a>
The [v0.3.93 record](history/releases.md#v0393--2026-10-27) is preserved in release history.

<a id="v0392--2026-10-27"></a>
The [v0.3.92 record](history/releases.md#v0392--2026-10-27) is preserved in release history.

<a id="v0391--2026-10-27"></a>
The [v0.3.91 record](history/releases.md#v0391--2026-10-27) is preserved in release history.

<a id="v0390--2026-10-27"></a>
The [v0.3.90 record](history/releases.md#v0390--2026-10-27) is preserved in release history.

<a id="v0389--2026-10-27"></a>
The [v0.3.89 record](history/releases.md#v0389--2026-10-27) is preserved in release history.

<a id="v0388--2026-10-27"></a>
The [v0.3.88 record](history/releases.md#v0388--2026-10-27) is preserved in release history.

<a id="v0387--2026-10-27"></a>
The [v0.3.87 record](history/releases.md#v0387--2026-10-27) is preserved in release history.

<a id="v0386--2026-10-27"></a>
The [v0.3.86 record](history/releases.md#v0386--2026-10-27) is preserved in release history.

<a id="v0385--2026-10-27"></a>
The [v0.3.85 record](history/releases.md#v0385--2026-10-27) is preserved in release history.

<a id="v0384--2026-10-27"></a>
The [v0.3.84 record](history/releases.md#v0384--2026-10-27) is preserved in release history.

<a id="v0383--2026-10-27"></a>
The [v0.3.83 record](history/releases.md#v0383--2026-10-27) is preserved in release history.

<a id="v0382--2026-10-26"></a>
The [v0.3.82 record](history/releases.md#v0382--2026-10-26) is preserved in release history.

<a id="v0381--2026-10-26"></a>
The [v0.3.81 record](history/releases.md#v0381--2026-10-26) is preserved in release history.

<a id="v0380--2026-10-26"></a>
The [v0.3.80 record](history/releases.md#v0380--2026-10-26) is preserved in release history.

<a id="v0379--2026-10-26"></a>
The [v0.3.79 record](history/releases.md#v0379--2026-10-26) is preserved in release history.

<a id="v0378--2026-10-26"></a>
The [v0.3.78 record](history/releases.md#v0378--2026-10-26) is preserved in release history.

<a id="v0377--2026-10-26"></a>
The [v0.3.77 record](history/releases.md#v0377--2026-10-26) is preserved in release history.

<a id="v0376--2026-10-26"></a>
The [v0.3.76 record](history/releases.md#v0376--2026-10-26) is preserved in release history.

<a id="v0375--2026-10-26"></a>
The [v0.3.75 record](history/releases.md#v0375--2026-10-26) is preserved in release history.

<a id="v0374--2026-10-26"></a>
The [v0.3.74 record](history/releases.md#v0374--2026-10-26) is preserved in release history.

<a id="v0373--2026-10-26"></a>
The [v0.3.73 record](history/releases.md#v0373--2026-10-26) is preserved in release history.

<a id="v0372--2026-10-26"></a>
The [v0.3.72 record](history/releases.md#v0372--2026-10-26) is preserved in release history.

<a id="v0371--2026-10-26"></a>
The [v0.3.71 record](history/releases.md#v0371--2026-10-26) is preserved in release history.

<a id="v0370--2026-10-26"></a>
The [v0.3.70 record](history/releases.md#v0370--2026-10-26) is preserved in release history.

<a id="v0369--2026-10-26"></a>
The [v0.3.69 record](history/releases.md#v0369--2026-10-26) is preserved in release history.

<a id="v0368--2026-10-26"></a>
The [v0.3.68 record](history/releases.md#v0368--2026-10-26) is preserved in release history.

<a id="v0367--2026-10-26"></a>
The [v0.3.67 record](history/releases.md#v0367--2026-10-26) is preserved in release history.

<a id="v0366--2026-10-26"></a>
The [v0.3.66 record](history/releases.md#v0366--2026-10-26) is preserved in release history.

<a id="v0365--2026-10-26"></a>
The [v0.3.65 record](history/releases.md#v0365--2026-10-26) is preserved in release history.

<a id="v0364--2026-10-26"></a>
The [v0.3.64 record](history/releases.md#v0364--2026-10-26) is preserved in release history.

<a id="v0363--2026-10-25"></a>
The [v0.3.63 record](history/releases.md#v0363--2026-10-25) is preserved in release history.

<a id="v0362--2026-10-25"></a>
The [v0.3.62 record](history/releases.md#v0362--2026-10-25) is preserved in release history.

<a id="v0361--2026-10-25"></a>
The [v0.3.61 record](history/releases.md#v0361--2026-10-25) is preserved in release history.

<a id="v0360--2026-10-25"></a>
The [v0.3.60 record](history/releases.md#v0360--2026-10-25) is preserved in release history.

<a id="v0359--2026-10-25"></a>
The [v0.3.59 record](history/releases.md#v0359--2026-10-25) is preserved in release history.

<a id="v0358--2026-10-25"></a>
The [v0.3.58 record](history/releases.md#v0358--2026-10-25) is preserved in release history.

<a id="v0357--2026-10-25"></a>
The [v0.3.57 record](history/releases.md#v0357--2026-10-25) is preserved in release history.

<a id="v0356--2026-10-25"></a>
The [v0.3.56 record](history/releases.md#v0356--2026-10-25) is preserved in release history.

<a id="v0355--2026-10-25"></a>
The [v0.3.55 record](history/releases.md#v0355--2026-10-25) is preserved in release history.

<a id="v0354--2026-10-25"></a>
The [v0.3.54 record](history/releases.md#v0354--2026-10-25) is preserved in release history.

<a id="v0353--2026-10-25"></a>
The [v0.3.53 record](history/releases.md#v0353--2026-10-25) is preserved in release history.

<a id="v0352--2026-10-25"></a>
The [v0.3.52 record](history/releases.md#v0352--2026-10-25) is preserved in release history.

<a id="v0351--2026-10-25"></a>
The [v0.3.51 record](history/releases.md#v0351--2026-10-25), including corrected Docker/Compose
runtime attribution, is preserved in release history.

<a id="v0350--2026-10-25"></a>
The [v0.3.50 record](history/releases.md#v0350--2026-10-25) is preserved in release history.

<a id="v0349-published-prerelease--2026-10-25"></a>
[v0.3.49 published prerelease](history/releases.md#v0349-published-prerelease--2026-10-25)
is preserved in the release history.

<a id="v0342-published-prerelease--2026-10-23"></a>
Older release records, including [v0.3.42 published prerelease — 2026-10-23](history/releases.md#v0342-published-prerelease--2026-10-23),
are preserved in the [release history](history/releases.md).
