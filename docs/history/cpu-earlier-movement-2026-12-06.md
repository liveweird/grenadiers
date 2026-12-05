# Earlier retained-Search movement probe — 2026-12-06

## Scope

Test one earlier movement window in the retained best Search policy's map-29 loss against
Hard70: Search seat one, simulation seed 101, focal seed 47 and reference seed 31. The prior
[probe](cpu-death-interventions-2026-12-05.md#selected-map-29-probe) began at tick 8940 and found
no rescue among eleven completed tapes. This experiment begins at physical tick 8760 and
retains the same absolute validation endpoint, 9300.

The [historical diagnostic patch](fixtures/retained-search-earlier-window.patch) applies to source
`606cae9c2edea940b260d541197559b386d262a5` (the v1.3.56 test infrastructure with v1.3.55-equivalent
Search behavior). It changes five server test-only files. Core, policy, dependency lock and live
controllers remain unchanged. Current source contains the weaker v1.3.57/v1.3.58 alternatives;
running this probe against that source would answer a different question.

## Capture and interpretation

Capture one fixed checkpoint before that publication's new inputs, ignore earlier operations,
stop capture at the first focal death, and reject a suffix longer than 300 updates. Retain the
32,768-operation cap. The existing rotating capture and checkpoint-plus-360 evaluator remain
the defaults. The explicit endpoint must be at or after the control death and within 540 updates
of its checkpoint. Missing checkpoints, premature death, unsupported state and invalid bounds
fail explicitly.

Before testing movement alternatives, require the original fingerprint, shadow and Replay43,
then exact full-inspection replay of the unaltered captured suffix. Generate at most 21 unique
tapes from the checkpoint's fair observation. Preserve both players' manual requests and the
recorded opponent tape, including its declared EOF Stop extension. Changed physical placement
or acceptance does not mean requests were changed. The 80-decision diagnostic ring is evaluator
output and may omit the first checkpoint decision.

A rescue requires the focal alive at a natural terminal result, or alive with no remaining
bombs/flames at the validation endpoint. Merely surviving the original death is insufficient.
Results describe this frozen-input window and movement family; they do not prove safety
against a responsive opponent, inherent unavoidability or bomb causality.

## Result and observed decisions

The original fingerprint remains `15be4c82bdf5436c`, with focal death at tick 9007 and exact
shadow, Replay43 and full-inspection control replay. The checkpoint has 247 updates of lead;
its suffix contains 372 operations, including 289 ordinary operations. Nine unique tapes complete,
none unsupported, and all end in focal death at 9007. No rescue is demonstrated.

| Tape | Physically moved updates |
| --- | ---: |
| Stop, east-60, west-60 | 0 each |
| North-60 | 16 |
| South-60 | 60 |
| South-east, switch 27 / 30 | 50 / 57 |
| South-west, switch 27 / 30 | 87 / 90 |

The retained diagnostic ring covers ticks 8769–9006, not the entire checkpoint window.
It shows twelve alternating west/east proposals at ticks 8778–8811, with the focal remaining
near position `(7680, 2560)` and no visible bombs. At tick 8814 it begins refusing strategically:
zero completed candidates, no unsupported branches, 31,628 charged work units and no score
exhaustion. All 65 retained decisions from 8814 through 9006 refuse strategically at unchanged
position `(7717, 2560)`. Rival bomb 39 is placed at 8827, observed at `(7, 3)`, and detonates in
the same update as elimination at 9007. This establishes an ineffective cycle followed by refusal
before the bomb appears; simultaneous events alone do not attribute the death to a causal bomb.

## Verification and identity

Debug and release intervention groups each pass 25 tests, with two intentional opt-in ignores.
The single frozen earlier-window probe passes. Strict feature/all-target Clippy, rustfmt and
repository checks pass. Relaxing the suffix boundary from 300 to 301 makes its boundary test
fail; restoration passes. The existing suite also caught and corrected applying explicit endpoint
ordering to legacy early-terminal fixtures. Independent review finds no actionable defect.

All 2,795 tracked historical files are checked against the pinned base; only the five approved
files differ, each below 400 lines. An independent clean archive accepts the patch without fuzz
and produces byte-identical tested files. Preserved local evidence under `target/cpu-strategy70/`:

- `overlay-file-hashes.json`: base, changed-file hashes, executable and artifact bindings.
- `patch-reproduction-proof.json`: clean-archive dry-run/application and output-byte checks.
- `fixture-reproduction-proof.json`: the committed zero-context patch produces the same five
  tested files, without offset or fuzz. Its format avoids whitespace-only unified-diff context
  triggering the containing Git diff's trailing-whitespace check; no check is disabled.
- `earlier-movement-probe.json`: 1,579,652 bytes, SHA-256
  `bd1a54d6e8a41f6b71fbdcc1b6a8944ea4db7ef2ec14db7b59ec027f7a013931`.
- Raw log SHA-256: `751c3e941dfbda6b4e4fa88a4e5dca1236367623b9ff4763d535d355cfaa3de6`.
- Frozen executable SHA-256: `964a66437da4215245d78fb30999e4f862b59946cf90c634780789bb78b4fc7b`.
- Fixture SHA-256: `d0d1b0e32a99822118b162a7f5e934948663eb7f4e18bfa6efc22d03d2a7d3d9`.

This diagnostic does not change application sources, product version or the deployed v1.3.69
image. No production rebuild, full league, training or held-out evaluation is performed.
Prior runtime acceptance remains applicable to the unchanged application. Work priorities
remain only in the [backlog](../../BACKLOG.md#single-player).

## Reproduction

Use the exact base above and apply the linked patch to a clean source archive. Do not run Git
inside an archive: it can discover the primary checkout's `.git` and misidentify the source.
Use `patch -p1 -d "$probe_source"` from the primary checkout, with the fixture on standard input.
Verify archive and patched-file hashes before building. Refresh `core/src/lib.rs`,
`server/src/lib.rs` and `server/src/main.rs` modification times when replacing a previously built
archive. Follow the [absolute shared-cache convention](../../CONTRIBUTING.md#local-first-verification)
and give one process exclusive Cargo ownership.

This historical graph must build with `--locked --offline` and existing cached dependencies.
Do not fetch replacements, update its lock, deploy it or weaken current dependency gates. Stop
if a cached input is missing. Current production dependencies remain separate.

From the materialized archive, with `CARGO_TARGET_DIR` set to the absolute shared cache:

```sh
cargo test -p grenadiers-server --locked --offline --features cpu-experiments --lib intervention_
cargo test -p grenadiers-server --release --locked --offline --features cpu-experiments --lib intervention_
```

Freeze the resulting release test executable under a distinct filename before running the one
ignored probe, using its full name and `--exact --ignored --nocapture --test-threads=1`:

```text
game::rooms::roster_owner::cpu_challenger::league::intervention_replay_tests::selected_map_29_earlier_movement_probe
```

The output token is `GRENADIERS_CPU_EARLIER_MOVEMENT=`; the test runner may print it after the
test name on the same line. Record the original run, complete result and provenance together.
