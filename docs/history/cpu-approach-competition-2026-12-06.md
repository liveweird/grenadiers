# Approach competition experiment — 2026-12-06

## Change and native witness

The [exact candidate inspection](cpu-candidate-coverage-2026-12-06.md) finds a higher-scoring
existing South approach omitted after an ordinary move completes. This candidate lets existing
approaches compete with completed fresh non-plant moves, using the same remaining WorkBudget,
caches, goal and unchanged Score ordering. Occupied scenes, active continuations, exhausted
searches and completed plant choices retain their existing paths. A worse approach or an error
never discards the completed ordinary candidate. No programs, weights or limits change.

The [historical patch](fixtures/retained-search-approach-competition.patch) applies to
`606cae9c2edea940b260d541197559b386d262a5`, preserving the
v1.3.55-equivalent basis. Its authored native corridor earns actual 2/3 and 7/4 capacity/range
through pickup steps, primes real motion to residual 48, and derives observations directly from
that State. It is not a saved full-game checkpoint. Direction replacement presses new then
releases old, preserving State carry; a fresh State or observation-only inventory edits are not
accepted evidence.

Removing the policy hunk makes the final fixture select West instead of required South;
restoration passes. The real held-three prefix ends at `(7680, 2677)`: 154 movement units include
37 spent centering. With only 35,355 work units, the ordinary West candidate remains available.
Twelve publications yield 850 units of net progress toward the declared target. The same
trajectory survives 360 updates through tick 9138, with the rival explicitly stopped. It places
zero bombs, so it adds no detonation/flame coverage. Only `UnconfirmedStop` maps to the ordinary
Stop response; other planning errors remain explicit.

Three focused tests pass debug/release. Existing search eleven and continuation seven regressions
pass both profiles, separately covering plants, observed-bomb recovery, detonation survival and
active escapes. Strict core Clippy, rustfmt and repository checks pass. The server manifest test
passes debug/release. Independent source review finds no implementation defect.

## Predeclared development comparison

Run the four `(map, focal seat)` pairs `(17, one)`, `(29, one)`, `(37, two)`, `(43, two)` against
Hard70 and Aggressive Reactive, simulation 101 and existing seeds 47/31. Reuse the eight exact
retained-v55 reports; do not rerun the baseline. Their complete 614,313,986-byte source report hash
is verified during one-report-at-a-time extraction. Source/binary identities remain distinct.

| Case | Retained best | Candidate |
| --- | --- | --- |
| Map 17, both references | Draw / draw | Draw / draw |
| Map 29, Hard70 | Loss | Draw |
| Map 29, Reactive | Win | Draw |
| Map 37, both references | Draw / draw | Draw / draw |
| Map 43, both references | Draw / draw | Draw / draw |

All eight candidate reports are terminal, uncensored and exact under shadow/Replay43, with
ordinary-input provenance and drained queues. Aggregate focal score stays 4.0/8, while the
explicitly protected map-29 Reactive win becomes a timeout draw. That fails the retention
criterion. More bombs or a successful authored movement fixture does not establish stronger play.

Charged controller work rises in every case. Four cases retain the exact physical fingerprint
while spending more work; map-43 Reactive rises from 113,069,483 to 155,555,300 units. In equal
timeout episodes, map-37 Hard70 refusals rise 252→521 and map-43 Hard70 non-exempt stationary
updates rise 1,208→2,113. Whole-episode work is not CPU elapsed time or resource acceptance;
different episode lengths also matter. No statistical, held-out or promotion claim is supported.

## Frozen evidence and disposition

Retain this candidate as a measured alternative, not the best policy. Live Hard70, retained
Search v1.3.55 and current application behavior remain unchanged. No full league, training,
cloud or held-out evaluation runs. Open priorities remain only in [BACKLOG.md](../../BACKLOG.md#single-player).

Evidence under `target/cpu-strategy72/` includes the five-file patch/hashes, build identity,
frozen executable, full reports, paired assessment and test logs:

- Patch SHA-256: `5fc748b18aca76ceb558cfe61b39e0e27f6809788db25c9a4d5e5f6431c7961a`.
- Executable SHA-256: `c55127550e28104c696f4ea029d8fc73ead156ed30849f3101f5d10e3c9320a6`.
- Raw comparison: 9,687,715 bytes, SHA-256
  `cd7eff95192a41676f7ab4dc687cb2dba38a386316ae612a73d2b3efff1e5a20`.
- Full reports SHA-256: `3560a1cfd0d5a4d4ac0ec741385f0b142e483760f99a2c8f146a2cd5f4be60d7`.
- Paired assessment SHA-256: `08e08c153e6cd18518579c2bc6ded3e3bedb315fce591ac399b4844f31010bec`.

Reproduce only from the pinned base and historical patch with cached `--locked --offline`
inputs and the absolute shared-cache convention. The ignored comparison test is:

```text
game::rooms::roster_owner::cpu_challenger::league::approach_comparison_tests::selected_eight_case_approach_comparison
```

Invoke its frozen release executable with `--exact --ignored --nocapture --test-threads=1`.
Eight reports use `GRENADIERS_CPU_APPROACH_COMPARISON=`; keep source, executable, raw reports and
assessment together. This historical diagnostic patch requires no application version or
container change.
