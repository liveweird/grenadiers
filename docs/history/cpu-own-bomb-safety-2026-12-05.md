# Own-bomb safety after predicted wins — 2026-12-05

Candidate source `198b07881064fc5dc058b253fe17f8980dd7210c` corrects the
[premature-win certification flaw](cpu-occupied-model-2026-12-04.md#exact-early-loss-diagnostic).
This is development evidence, not a live-policy promotion or published release.

## Change and regression evidence

Keep nominal terminal value and endpoints separate from independent own-plant safety. After a
predicted rival death, the committed own escape continues against the same hazard timeline while
the modeled dead rival remains stationary and nonblocking. Own death rejects the branch; the
same work budget covers the suffix. Late speed changes remain continuation-safety evidence,
while terminal progress, endpoints and upgrade value stay snapshotted. Native physics is unchanged.

The synthetic trapped regression returned six incorrect wins before the fix. All six response/
movement-order branches now reject it; six safe positive controls still win. E0 predicted deaths
also require safety. Tests preserve terminal snapshots and detect a suffix speed pickup. The
six-branch groups spend 18,558 and 24,954 units respectively, below the unchanged 65,536 ceiling.
Independent review caught and resolved an intermediate post-terminal committed-progress mutation.

## Frozen development comparison

The unchanged 128-episode equal-delivery matrix uses eight development maps, both seats, two
simulation streams and Hard70/Standard62 opponents. Each contender has 64 terminal episodes;
none is censored. Cold held-out maps remain untouched.

| Search candidate | Wins / draws / losses | Score |
| --- | --- | --- |
| Best retained 75-test source | 8 / 56 / 0 | 0.562500 |
| Rejected occupied candidate | 2 / 14 / 48 | 0.140625 |
| Own-bomb safety correction | 4 / 56 / 4 | 0.500000 |
| Frozen Hard70 focal baseline | 10 / 46 / 8 | 0.515625 |

The corrected candidate's paired difference is −0.015625, with map-clustered 95% interval
[−0.102848690, 0.071598690]. It places 922 bombs and collects 136 pickups, compared with the
baseline's 1,478 and 444. Fewer losses than the rejected candidate do not establish superiority;
the best retained search variant still has the higher measured score. Remaining deaths require
diagnosis before expanding mechanics. Raw stationary counts are not normalized stall evidence,
and controller timing scopes still do not establish resource parity.

The four losses comprise two identical physical-trajectory pairs: map 37/seat two versus Hard70
ends at 6,874 updates (`7c73a534197daed6`), and map 43/seat one versus Hard70 at 6,961
(`6b5f16a28e7acc93`). Each repeats under simulation streams 101 and 211. These are two observed
failure families, not four independent physical failures.

The exact map-17/simulation-101/seat-one/Hard70 diagnostic now reaches the natural 10,800-update
timeout draw, fingerprint `d4967f43765a392b`, with exact shadow and replay. The old source died
after 460 running updates. The diagnostic is observational evidence; the core regressions test
the safety invariant independently of that match's changed trajectory.

## Verification and retained artifacts

- Core feature debug and release: 2,205 passed, two intentional ignores, each.
- Server challenger debug and release: 37 passed, six opt-in ignores, each.
- Strict workspace all-target feature Clippy, rustfmt, repository and eight source-size tests pass.
- Report: `target/cpu-league-safety48-development.json`; compact metadata/statistics in
  `target/cpu-league-safety48-development-summary.json`.
- Report SHA-256: `e24ee21d1de5815435c26c39aa1c56d3cb31852ecfe4a7d8996e90e77e1f90a9`.
- Independent streaming verification matches all 1,535 recorded Rust hashes to the frozen Git
  source and matches the immutable executable and full report digests.
- Immutable executable SHA-256:
  `00df7d5ac8c90b2c73f8f8a224a02b3a852c52e554306995d74a981cb71e813c`.
- Exact diagnostic: `target/cpu-league-map17-safety48-diagnostic.log`.
- Check logs: `target/cpu-own-safety48-*`; full comparison elapsed 106.338 seconds.

These are native local checks of the optional experiment. Live Hard70 and released v1.3.47
remain unchanged. The aggressive/reactive opponent, non-exempt stall/death metrics, isolated
resource measurement, held-out evaluation and production-worker acceptance remain separate gates.
