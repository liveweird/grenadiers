# Search development comparisons — 2026-12-04

These are development experiments, not promotion evidence. Live Hard70 is unchanged. Each run
contains 128 episodes: Search/Hard70 focal × eight maps × two physical seats × two simulation
streams × authentic Hard70/Standard62 reference. Every report has exact shadow/Replay43 replay,
64 complete terminal pairs and no censoring. Both contenders publish observations every three
updates and submit ordinary human actions for the next update; intrinsic reference worker delays
remain disclosed. Optional items and environment are disabled; real basic drops remain enabled.

| Candidate | Search W/D/L | Search score | Hard70 score | Paired difference, map-clustered 95% interval |
| --- | --- | --- | --- | --- |
| Straight joint model, 55 tests | 2/48/14 | 0.40625 | 0.515625 | −0.109375 [−0.212957, −0.005793] |
| Committed progress + retained corner escapes, 72 tests | 2/36/26 | 0.3125 | 0.515625 | −0.203125 [−0.379242, −0.027008] |
| Revalidated observed-hazard escapes, 75 tests | 8/56/0 | 0.5625 | 0.515625 | +0.046875 [−0.077266, +0.171016] |
| Occupied-board planting, 90 model tests | 2/14/48 | 0.140625 | 0.515625 | −0.375000 [−0.584038, −0.165962] |

The second candidate placed 336 bombs and collected 90 pickups versus 60/20 previously; wins
did not increase and losses rose. This does not isolate a causal effect of either individual
change. Hard70 placed 1,478 bombs and collected 444 pickups in both runs. Raw stationary counts
are neither normalized nor exempted for legitimate waits, so they cannot satisfy the stall gate.
Controller cost scopes also differ: Search includes decision/history work; reference timing
covers worker execution, excluding queue wait and synchronous renewals. No resource gate passed.

The third candidate placed 638 bombs and collected 124 pickups, with no focal losses. Its paired
gain is below five percentage points and the confidence interval crosses zero, so it does not
qualify for promotion. Independent streaming validation recomputed all outcomes, case keys,
intervals and 50 physical groups, verified every shadow/replay and checked all 1,528 recorded Rust
hashes against the clean source. The raw stationary count is 218,362; longer surviving episodes
make comparison with earlier raw counts particularly misleading.

The occupied-board extension is rejected as a playing-strength candidate. It placed 880 bombs
and collected 130 pickups, yet lost 48 episodes. More bombing did not produce stronger play.
Independent streaming validation recomputed all results, 64 complete pairs, 47 physical groups,
every replay/shadow flag and all 1,534 recorded Rust hashes. The entire interval is below zero;
the 75-test candidate remains the best measured search variant. All results remain development
evidence; the interval uses the wrapper's rounded eight-map critical value, `t*=2.365`.

## Retained provenance

- Straight report: `target/cpu-league-development-corrected.json`, SHA-256
  `d71f8b6f1686d25dc131cc757c6fbfe949c7019e6131023b4046274fc03afc4c`;
  source `79c6de2de767671324e17c66413654cacc8237d9` plus recorded dirty-file hashes.
  Source archive SHA-256 `4e0c6117173df02f65ad4f3af4fde890195a9a0969bcf1642e162fdb7ecc2692`.
- Corner-escape report: `target/cpu-league-bent72-development.json`, SHA-256
  `e64a80b05fdd43e88a24756f1809867f70c49019e8102db6ddc999e6ae8ca295`;
  source `25b2ede9fbc0ab42e346064e878e3042682d6853` plus recorded dirty-file hashes.
- Content-addressed executable SHA-256 values are respectively
  `7a5dc6ab5c499b8cae485ef81d5d3304c0873be87566bd8bca664356672a230f` and
  `243858ef2876ad1a5f98a9016f0cdc01e3999f3f779d880b9df38dc1fa3246a0`.
- Compact `*-summary.json` files retain metadata/statistics without loading full trajectories.
  The noncryptographic physical-subset grouping found 48/50 distinct groups, respectively;
  duplicate physical trajectories are explicitly disclosed rather than counted as independent.
- Observed-escape report: `target/cpu-league-foreign75-development.json`, SHA-256
  `f9f761c8e2c8c761e961d92d0712348152d6829db61ad336e055ef53ea111336`;
  clean source `55e438549aac030599fe7b69d7d8f419209546e6`, immutable executable SHA-256
  `918870b04873b9e6a408309c9a9500b76003d052cc96cdffe1cd8068b478ccc9`.
- Occupied report: `target/cpu-league-occupied48-development.json`, SHA-256
  `32dd8e5e3bbf635382cbe10943a49ec470f096f397802bb00af4b80adc3c8658`;
  clean source `cdad03cf143f59f403ac666d6f0cdb357d512549`, executable SHA-256
  `d214ae4b92c8e713de3bba298e3de89ef30efd1843163f0e9247c7b09f9eeeb9`.
  Frozen 75-test source is preserved by tag `experiment/cpu-search-2026-12-04`.

## Selected death diagnostics

Opt-in map-43 traces reproduce original physical fingerprints `aaca9484065086b4` and
`73824d7e7f2888a9`. Neither death uses a retained own-bomb escape. One repeatedly admits East while
the rival physically blocks progress; the other oscillates, then moves north into an active blast
footprint near detonation. These are bounded public-policy/physical traces, not privileged policy
inputs. ActorEliminated events lack damage-source ownership; geometry and timing support the
diagnosis without establishing event-level causal bomb ownership.

The collector retains at most 80 decisions, is omitted from ordinary reports and leaves outcome/
fingerprint unchanged. Independent review caught collector overhead inside controller timing;
the corrected timer snapshots before diagnostic work. Earlier diagnostic timings are therefore
unsuitable for controller-cost comparisons. Frozen held-out maps 160–191 were not inspected.

Later public traces added actor heading and speed: the blocking rival was facing East at speed
One while physically stationary. Corrected real-engine fixtures with Clear input reproduce both
deaths on the old model and survive with the third candidate. The original full cases now end
in natural timeout draws, shadow/replay exact, with physical-subset fingerprints
`81c193b4dd1c0b7d` and `dd0084adc2280bc9`. Selected diagnostic logs alone lack embedded binary
provenance; the complete matrix binds its immutable executable and independently covers those cases.

## Comparison-lab release acceptance

Candidate `fbf0f88f98c72918c899610b8fac16cdea7d3410` isolates the adapter, authentic equal-delivery
league, measurement wrappers and bounded diagnostics. Core/server/scripts match the measured
clean candidate exactly; package-version and documentation edits do not change policy behavior.
Independent review covered the controller/evaluator boundary, ordinary input provenance, work/
timing scopes, continuation lifecycles, parser validation and the recomputed development result.

- Native server feature tests: debug/release 37/37 each, with five intentional opt-in ignores;
  strict all-targets Clippy, formatting, repository and both Python parser checks pass.
- Distinct Docker Linux server feature tests: 37/37, five opt-in ignores. Core Linux 75/75 is
  reused from the identical v1.3.46 model rather than repeated.
- Accepted production image:
  `sha256:4686a95cc5a61370768660b3641c1c5ceaa2862ca44b5d3d2d28b552987456ba`.
- Server SHA-256: `4f19d22a1e4ac7b52c322a1672c5775d48e7a175fdbf794aad27d1e5bb414b66`.
- Exact-image native multiplayer 2/2; health/readiness and isolated Kubernetes probes/image/
  binary identity pass. Preview, namespace and exported scan image removed.
- Pinned Trivy reports zero fixable HIGH/CRITICAL vulnerabilities. Ten web assets equal v1.3.46;
  unchanged frontend/browser, default gameplay and dependency acceptance is reused.

Artifacts: `target/cpu-lab47-*`. This is source/local-image distribution; no hosted deployment or
stronger live policy is claimed.
