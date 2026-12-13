# Bomb and flame waits after the map-37 frontier exit

The [same-direction renewal experiment](cpu-map37-frontier-renewal-2026-12-13.md) increased witnessed
`searchRetainedTail` updates from 825 to 4,449. This diagnostic compared the
same frozen inactive and treatment match, summarized every complete retained
episode, and captured a bounded fair-observation and accepted-input window
around the first treatment-only material episode. The capture reads the
existing planner results and pose, movement and receipt records.

## The first new wait tracks an owned bomb

The inactive match has 6 retained-tail episodes and the treatment has 31;
their longest episode is 153 updates in both arms. The increase comprises
25 additional finite, witnessed episodes. The detailed trace establishes the
lifecycle of the first added episode.

The first treatment-only material episode runs from update 2053 through 2193:
141 updates, all stationary, admitted as renewed three-update `Stop` receipts.
It belongs to the continuation for the focal player's bomb at `(9,11)`, planted
at 1981. The continuation ends motion at 2053, expects detonation at 2161 and
has nominal retirement 2203. The view for execution 2053 contains that timed
bomb and zero flames. The views for executions 2188 and 2191 contain seven
flames after the bomb disappears, and the owner accepts the retained Stop.
The view for execution 2194 has zero flames. The continuation clears, all
eight ordinary roots run, and the accepted action moves North while
planting another bomb. The model scores a demolition opportunity.

The receipt and visible hazards qualify the episode as a finite wait.
The separate increase from 70 to 127 `nonExemptStationaryUpdates` counts
admitted directional commands with unchanged position. The evaluator counts
unwitnessed Stops as unknown waits.

## Reproduction

Starting from Git commit `606cae9c2edea940b260d541197559b386d262a5`,
apply the retained Search fixture chain through
`retained-search-quiet-frontier-renewal.patch`, then apply the
[retained-tail patch](fixtures/retained-search-map37-retained-tail.patch) with
zero fuzz. The freeze proof reconstructs 7 changed or added source files and
2,854 unchanged files exactly.

Build the server library tests in release mode with Rust 1.99.1 and
`cpu-experiments`, then run the ignored exact selector ending in
`map37_retained_tail_diagnosis::selected_map37_retained_tail_diagnosis`.
The paired reports retain physical fingerprints `339a128376c058e0` and
`90a1b183166d1285`, exact shadow and Replay43, and their expected timeout
results.

| Evidence | SHA-256 |
| --- | --- |
| Archive patch | `15e68343ed02635dafa337bb4286900144fa3c897b47d9f71d0e94bda1441047` |
| Freeze proof | `9e2d4f43691c2e85e3a0f41d34f1483cb2fb05067651eab498df3ad2c8517fa6` |
| Source manifest | `910037db41229d8a18df99ed73e26d69abb480a990965267185169c17bd404a4` |
| Release build record | `5440b4c28dd441ff55ee49902804687cc9ca7a7e14bebf9b47ea19e062e109f6` |
| Immutable server executable | `17d177f1cbc0624a6c5a771a90de957405bfac185077ee554b668ef386a911d3` |
| Focused release log | `1378b27107ff73ca063ba13487a37005a25b656381098a41690fc395c11d7aaa` |
| Compact evidence | `5bcc1e9d70b3177681db99c3da18994764ff9a3278d2b87e9ec1bf0d87e89270` |
