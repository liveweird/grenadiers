# Finite-wait measurement acceptance — 2026-12-05

## Scope and correctness

Source `016d25dca5ec41123b6715522e6eb0cd1a0cf1fc` adds opt-in movement receipts and
admission-associated finite Stop witnesses. Read committed Search, route, pulse and continuation
authority without new planning or validation. Replacement, fencing and invalidation revoke
coverage. Overflow disables classification without altering gameplay. Default recording is off.

Start facts use native next-update freeze semantics; an alive, unfrozen actor remains eligible
on its death update. Count witnessed waits, directional commands and unknown waits separately.
Only exact unchanged position under a known directional command counts non-exempt stationary;
unknown breaks that consecutive span. Preserve existing post-update alive/stationary counters.
Schema 4 requires exactly two side objects and validates eligibility, partitions, sources,
spans and explicit cost exclusions. Independent review corrections cover route stamp renewal,
pulse terminal admission boundaries, all running input fences and extra-side validation.

## Frozen parity

`target/cpu-league-wait54-development.json` is 611,218,443 bytes, SHA-256
`3978aa090ccb720ee0f3b4f9e38c1c7997e9a89320836b29836f4255cac45bcd`.
Binary SHA-256: `ad6dac3c8b71261b1aded3de51a67789a6fc6783f4fd30fef0429e5f15e8aeac`.
Wrapper SHA-256: `8c959d3f171e28b9032373ab9311697f881e41823c68d85dcd4eb9943d6b9c9b`.
All 1,581 Rust files and nine build inputs match immutable Git. Reactive-v2 files are unchanged.
The run took 135.810 seconds without competing heavy builds.

All 192 reports are projected-equivalent to frozen v1.3.53. Remove only the new finite-wait
side object and three associated report fields, then normalize only `controllerTimeNanos`
and `timeNanos`. Existing Search diagnostics, work, RNG, action counts, schedule, outcomes,
fingerprints and every other key/order/value remain exact. This does not claim cross-version
input-tape byte equality. Shadow/Replay43, privacy, paired cadence and queue accounting pass
separately. Search remains 10 wins / 82 draws / 4 losses; Hard70 remains 30 / 56 / 10.
Held-out maps 160–191 were not run.

## Observed coverage

The following are focal-side totals across 96 episodes each, with start-controllable denominators:

| Metric | Search | Hard70 |
| --- | ---: | ---: |
| Controllable updates | 1,000,262 | 865,444 |
| Witnessed finite waits | 147,320 | 442,216 |
| Known directional updates | 761,716 | 242,250 |
| Unknown waits | 91,226 | 180,978 |
| Directional stationary updates | 66,336 | 752 |
| Longest directional stationary span | 51 | 11 |

Unknown coverage is 9.120% and 20.912% respectively. These subsets cannot establish universal
stalls, ineffective loops or tactical optimality. No unknown wait is silently exempted or zeroed;
`nonExemptStallMetricsAvailable` remains false. The development cases have no start-dead/frozen
updates; authored tests cover both exclusions and freeze expiry.

Shared start capture totals 46,883,041 ns across all reports. Per-side classification is measured
separately; admission/authority tracking, controller work and `Driver.tick` are excluded. This is
not complete resource accounting or resource-parity evidence. Spans aggregate by maximum, counts
by sum; zero eligible updates yields a null fraction.

Proofs: `target/cpu-wait54-parity.json`, `cpu-wait54-source-proof.json`,
`cpu-wait54-metadata.json` and `cpu-wait54-summary.json`.

## Verification

Native full core feature suites pass debug/release: 2,253 each, two ignored. Server challenger
passes 76 each, seven ignored. Wait-witness, experiment, native, contact and input-fence cohorts,
strict workspace feature Clippy, rustfmt, executable repository/source-size checks and Python
regressions pass. The one socket bind permission failure passes on the exact elevated rerun.
Independent producer, consumer, schema and parity-tool reviews are clear.

Pinned Rust 1.99.1 Linux release repeats the full core 2,253/2, challenger 76/7 and
wait-witness 7/0 results. The accepted production image is
`sha256:05b63e1b95caac378a06c7d8578328e5eb50bddd8b1d04cdc3fe36e5fcb5ccad`;
server SHA-256 `340af5a724266368023f6d92370bdc5458eea5858b7358c1d22c25a4bb8c49ee`.
Both native browser cases pass, health/readiness API paths return 200 with `{"status":"ok"}`,
Kubernetes is Ready with zero restarts and the exact binary, and eleven served assets match v1.3.53.
Pinned Trivy 0.74.0 reports zero HIGH/CRITICAL vulnerabilities. Exported config and inspected/scanned
RootFS match independently. Temporary resources/export were removed; accepted 54 and rollback 53
images remain. Proofs: `target/cpu-wait54-acceptance.json` and `cpu-wait54-identity.json`.

Browser setup corrections reused the existing matching installation, escalated Chromium launch
and configured the preview's explicit allowed origin. The early health probe hit the SPA fallback;
the corrected proof checks the actual API paths and JSON bodies. These setup failures remain in
the logs; no assertions or gameplay controls were weakened.

Live Hard70 is unchanged. Cycle measurement, bounded death witnesses, complete resource accounting
and cold held-out promotion remain separate work; see the [backlog](../../BACKLOG.md#single-player).
