# Native Search candidate coverage — 2026-12-06

## Question and method

The [earlier-window trace](cpu-earlier-movement-2026-12-06.md) exposes bomb-free horizontal
reversals followed by refusal. A small authored corridor with stopped history does not reproduce
the reversal: it selects South plus a bomb at the first two snapshots, while reproducing refusal
at 8814. Its two debug/release tests preserve that negative result. Do not treat this partial
reconstruction as a saved native checkpoint or its diagnostic capture panic as a defect test.

The [exact diagnostic patch](fixtures/retained-search-candidate-explanation.patch) instead reads
the real, post-ingestion fair Observation and accepted History at ticks 8778, 8781 and 8814.
It applies to `606cae9c2edea940b260d541197559b386d262a5`, the v1.3.55-equivalent historical
v1.3.56 source. A pure hidden experimental helper repeats ordinary `decide` and requires complete
Decision equality, including diagnostics, before the original history remembers its decision.
An opt-in thread-local collector is cleared on unwind and leaves other cases untouched.

Each snapshot evaluates eight ordinary roots and at most sixteen existing approach-turn programs.
Each explanatory row has its own 65,536-unit budget including setup, caches and diagnostics;
these are **isolated evaluations**, not proof of availability within the real shared decision
budget. Report completion, unspecified `Ok(None)` rejection, or the actual error. Do not infer
unsafe motion from rejection alone. No evaluator State, future actions, Core I/O or dependency
is introduced. Hazardous scenes and active continuations fail explicitly.

## Result

One ordinary native case runs with capture and exact control replay, without counterfactual
movement tapes: map 29, Search seat one, simulation 101, focal seed 47, Hard70 seed 31.
It retains fingerprint `15be4c82bdf5436c`, death 9007, exact shadow/Replay43 and exact full-inspection
fork replay. Exactly three prefixed JSON records contain the real repeated decisions.

| Observed tick | Ordinary choice / work | Best root progress / final-distance score | South approach progress / final-distance score |
| --- | --- | --- | --- |
| 8778 | West / 35,355 | −80 / −7,360 | +154 / −8,155 |
| 8781 | East / 35,327 | +80 / −7,360 | +154 / −8,075 |
| 8814 | NoCompletedCandidate / 31,628 | All eight rejected | Both generated approaches rejected |

At the first two snapshots, North/East/West complete and all plants reject. The ordinary root
ranking genuinely selects the recorded direction: committed progress precedes final-distance
score. Both generated approaches complete, and the south approach has the better complete score
with the same two winning hypotheses. Its program has a zero-length east leg followed by South
through offset 60. The selector only considers that family after ordinary candidates fail, so
the better-scoring program is omitted when a root completes. This establishes a candidate-coverage
gap; shared-budget feasibility and native follow-through still require a separate regression.

The exact own residuals are 48, 24 and 0. Own capacity/range/live-bomb count is 2/3/0; the rival's
is 7/4/0. These facts show why the earlier stopped-history/inventory reconstruction is not
equivalent; they do not isolate which missing fact explains its different choice. At 8814 every
root and both approaches return `Ok(None)`, without an invented rejection explanation.

## Verification and provenance

Core debug/release tests pass two each; server replay groups pass six each with two intentional
ignored probes. The exact native probe passes once. Strict feature/all-target Clippy, rustfmt
and repository checks pass. Reducing the approach bound from sixteen to zero fails the bounded
repeatability test, then restoration passes. Unit guards directly cover flame hazards and tick
misalignment; separate bomb-unavailable/present and active-continuation guards receive static
review. Independent source/data review finds no actionable defect.

Only four tracked files and one new helper differ from the 2,795-file base. Every changed source
fits 400 lines. An independent clean archive applies the committed patch without offset/fuzz and
reproduces all five tested hashes. Preserved evidence under `target/cpu-strategy71/`:

- `exact-explanation-hashes.json`: base, source, executable and artifact bindings.
- `exact-fixture-reproduction-proof.json`: independent fresh-archive application.
- `exact-explanation-probe.raw.log`: 18,515 bytes, SHA-256
  `0dc37e7377b5b6aec2aaa30b88a19fc2709dd9aca0d2f8cab7e501a5807e84c6`.
- `exact-explanation-summary.json`: SHA-256
  `97ea3ed5d43c5df07133e90529b64431010a794bd55f85bd5f68dc8e0cf36ff4`.
- Frozen executable SHA-256:
  `71af9b3f8f2be5cc3977c38677068add4df0ae3b096352906e0edc298de15f7a`.
- Patch SHA-256: `30ea8b4418be8e27043e172fc21d44a89f3322fd7897583bdddb2a7edb80bf40`.

Diagnostic execution is included in controller elapsed time; it does not change ordinary
WorkBudget/Decision diagnostics or establish production controller resource acceptance.
This historical patch changes no current application API, policy, version or deployed
v1.3.69 image. No full league, training or held-out evaluation runs. Priorities remain only in
[BACKLOG.md](../../BACKLOG.md#single-player).

## Reproduce

Apply the fixture to the exact base archive, following the [historical offline/cache rules](cpu-earlier-movement-2026-12-06.md#reproduction).
Freeze the release test executable before invoking the one ignored test with
`--exact --ignored --nocapture --test-threads=1`:

```text
game::rooms::roster_owner::cpu_challenger::league::intervention_replay_tests::selected_map_29_exact_candidate_explanation_probe
```

Its three JSON records use `GRENADIERS_CPU_EXACT_EXPLANATION=`. Retain the assertions and complete
source/artifact identity; an authored local scene is not a substitute for this native probe.
