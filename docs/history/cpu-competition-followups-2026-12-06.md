# Optional approach competition follow-up — 2026-12-06

Stages 74 and 75 are rejected historical follow-ups to the retained Search approach-competition
fixture merged through PR #418. Neither stage is a live-policy promotion. Retain the
v1.3.55-equivalent Search source and binary as the best measured Search.

## Shared basis

Both follow-ups start from historical base
`606cae9c2edea940b260d541197559b386d262a5` plus the
[v72 fixture patch](fixtures/retained-search-approach-competition.patch):

- v72 patch SHA-256:
  `5fc748b18aca76ceb558cfe61b39e0e27f6809788db25c9a4d5e5f6431c7961a`.
- The fixture lets an existing approach-turn family compete with a completed ordinary move.
- It preserves occupied, active-continuation, plant, fallback and exhausted-search paths.
- Its authored native witness proves bounded progress, not a saved full-game checkpoint.
- Its eight predeclared development cases are maps 17/29/37/43, both listed references,
  simulation seed 101 and controller seeds 47/31.

Apply the v72 patch and exactly one follow-up delta. Stage 75 is an alternative to stage 74,
not a patch on top of it.

## Stage 74: first actual divergence

Stage 74 adds a test-only, opt-in comparison around the real Search decision. It repeats the
ordinary decision with the v72 competition disabled and enabled, using a fresh 65,536-unit
budget for each. The candidate repeat must equal the actual v72 Decision, including diagnostics.
History remains immutable until the real decision is remembered.

The collector compares proposal Result plus the complete continuation, ignores diagnostics-only
changes, retains only the first behavior mismatch and then disarms. The snapshot records the
ordinary root, optional approach, all six Score components, goal and work before/after approach
evaluation. Diagnostic wall work is included in controller elapsed time and is not resource
acceptance evidence.

In the protected map-29 Reactive case, the first behavior mismatch occurs at observed tick 6198,
after 2,005 equal-prefix decisions:

| Field | Ordinary root | Optional approach |
| --- | --- | --- |
| Movement | North | East (North→East program) |
| Continuation | None | None |
| Worst terminal / wins | 0 / 0 | 0 / 0 |
| Demolition / upgrade | 0 / 0 | 0 / 0 |
| Worst committed progress | −154 | −154 |
| Safe-approach distance score | −8,922 | −7,257 |
| Work spent | 36,363 | 52,174 |

The decision changed solely because the last Score component improved. This falsifies the proposed
discriminator that required positive displaced ordinary-root progress: the root has committed
progress −154. It does not falsify every possible prefix discriminator or prove that this
divergence caused the protected win loss.

The candidate report remains a terminal, uncensored timeout draw with fingerprint
`76eb190e1b20270f` and exact shadow/Replay. In this diagnostic stage, no second case,
counterfactual runtime fork, scoring change or held-out run followed. Stage 75 separately tests a
different score-eligibility guard.

Stage-74 SHA-256 evidence:

- Delta from v72: `e656d7485e2be61ce6b2cf3e2d84233b845a22f275dd3b2514ee9e3f3535267b`.
- Frozen executable: `e384534237305862016b351a8a6f2cc208ec6acf7b1a4677570ac0a091bf7a78`.
- Raw / structured record: `86e9e9ea28afa56b4294eba10e87fad1c00050a7bee2354e4390f5f209888afc` /
  `eebf3bbe22fff3fe33dbef1e53d117027f38e00daa698fba028fd46da92f05bd`.

## Stage 75: exclude distance-only optional replacements

Stage 75 keeps global Score ordering unchanged. Only the v72 optional-family replacement check
normalizes `safe_approach` identically on copied root and approach scores before applying the
existing lexicographic ordering. Every earlier component retains its priority; a later distance
value cannot rescue an earlier regression. Root ranking, no-root fallback, plants, occupied and
continuation paths, programs, weights and work limits are unchanged.

The guard runs after optional approach evaluation. It does not recover the extra CPU work added
by v72 and makes no resource-acceptance claim. The truthful authored witness still selects South,
retains West when the remaining budget is tight, gains 850 units at twelve publications and
survives 360 updates. It places no bomb, so that witness adds no detonation/flame coverage.

The same eight predeclared development cases compare stage 75 with the frozen v1.3.55 reports:

| Case | Retained v1.3.55 | Stage 75 |
| --- | --- | --- |
| Map 17, both references | Draw / draw | Draw / draw |
| Map 29, Hard70 | Loss | Draw |
| Map 29, Reactive | Win | Draw |
| Map 37, both references | Draw / draw | Draw / draw |
| Map 43, both references | Draw / draw | Draw / draw |

Aggregate focal score remains 4.0/8, but the protected Reactive win remains lost. All candidate
reports are terminal, uncensored and exact under shadow/Replay, with ordinary-input provenance
and drained queues. Against v72 only the two map-29 physical traces change; outcomes do not.
This is mechanism context, not a replacement baseline.

Stage-75 SHA-256 evidence:

- Delta from v72 / full base patch: `fdcdc9e895dddf0af6f940105c73e5e5c18601fc9a1d4e17e206e8ea62835323` /
  `cde60943d2d4f7a45bc4d8c8685c6f9f207adae613a6b2e0527346e8e8df19f0`.
- Frozen executable: `b70e39e2bb1d625c8c7997e476c723d6cd8122fc145402630cb56c94ababb887`.
- Raw / full reports: `00aff129ae6711557bf75a1fcbd043796b2a24d9862b3e0a38c8a66d3bd30850` /
  `57daec76fb2d538cd1ea3b7e5b0952d06066b47d6f588467a96187d98532559e`.
- v1.3.55 assessment: `71c045d285153f42dbe40c90c55a689b8421093c13bd2f64df47072999fcb0ac`.

## Disposition and limits

Reject stage 75 as the best Search because it does not retain the protected Reactive win. Preserve
stage 74 as explanation evidence and stage 75 as a measured alternative. Neither result supports
live promotion, causal attribution, statistical significance or held-out quality. No full league,
training, cloud, native counterfactual fork or parameter sweep was run.

## Executed verification

Every Cargo command used the historical archive as its working directory, the absolute shared
`CARGO_TARGET_DIR`, `--locked --offline` and feature `cpu-experiments`.

Stage 74 ran the pure comparison filter
`comparison_is_repeatable_and_does_not_mutate_history` in debug/release (1/1 each), the unchanged
`approach_competition_native_tests` in debug/release (3/3 each), and the server manifest filter
`approach_comparison_pins_eight_existing_development_cases` (1/1). Strict workspace/all-target
Clippy with `-D warnings`, rustfmt and repository validation passed. Its single ignored protected
case passed 1/1; no eight-case rerun occurred in stage 74.

Stage 75 ran `competition_tests` in debug/release (3/3 each),
`approach_competition_native_tests` in debug/release (3/3 each), Search regressions in
debug/release (11/11 each), continuation regressions in debug/release (7/7 each), and the server
manifest (1/1). Strict workspace/all-target Clippy, rustfmt and repository validation passed. Its
one authorized ignored eight-case comparison passed 1/1 and emitted exactly eight full reports.
Independent static review found no source blocker in either stage.

The recorded decision stops this optional-competition family and retains v1.3.55. These outcomes
do not establish that endpoint distance caused the lost win or that the Hard70 loss-to-draw trade
is an improvement under the protected-case criterion. Current priorities live only in
[BACKLOG.md](../../BACKLOG.md#single-player).

## Reproduction

Materialize the pinned historical base without using Git inside it. Apply the v72 patch with
`patch -p1`, then apply either
[retained-search-first-divergence.patch](fixtures/retained-search-first-divergence.patch) or
[retained-search-priority-competition.patch](fixtures/retained-search-priority-competition.patch).
Do not apply both. Local acceptance artifacts under `target/cpu-priority75/publication/` record
byte-exact final hashes and patch output with no offsets, fuzz, rejection or malformed input.
