# Checking the later fuse before renewing the Map 37 escape

The [terminal audit](cpu-map37-frontier-loss-2026-12-14.md)
found a later Hard70 bomb visible while Search was renewing
an earlier escape. At execution 4828 Search is still at
`[11776, 6464]`. Its existing North command has a safety
window through 4993. The second bomb extends the public
hazard window to 5035.

The probe runs the same retained movement through 5035.
It returns no completed candidate and charges 4,324 work
units. Stock observed recovery then completes a South
approach with a West turn at 4852 and safety through 5035.
That search charges 30,369 units under its supported rival
assumptions. The two isolated forecasts plus the anchor check
use 34,695 of the 58,570 units still available after the
ordinary renewal.

Both replay seed labels keep the exact original loss
`800d781351c9fa53` and ordinary controller work. The probe
establishes a completed model route for an earlier recovery.
The [paid native follow-up](cpu-map37-future-fuse-native-2026-12-14.md)
adopts the recovery and survives the decisive blast.

## Reproduction

Apply the [future-fuse fixture](fixtures/retained-search-map37-future-fuse.patch)
after the [terminal audit fixture](cpu-map37-frontier-loss-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map37_seat_one_future_fuse_native_probe --ignored --nocapture`.
All four native replays and 211 core CPU experiment tests pass.
The fixture changes or adds five files and preserves 2,914.
Local evidence is under `target/cpu-map37-future-fuse/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-core-map37-future-fuse-pinned` | `bea734059ec3937e97cc2a7857072f050183929534198a3440e3a781d7b98196` |
| `grenadiers-server-map37-future-fuse-pinned` | `ff7b4ab68b876052ca147d9274967773127d7a84111bbe5b36a07fee98e1a4e8` |
| `source-proof.json` | `83894c1f3056862ca93f39892313f520a4f70af7d8567c4c380111abc7603f66` |
| `build-pinned.jsonl` | `3681bb030cdec42683952bd0d1612f653a07198a49eca98316728cea898e94f9` |
| `pinned.stdout` | `1e06fe94dfd9d8085abbae8067fda70758a0e31d26fe5603f6c0376eec1c7729` |
| `core-pinned.stdout` | `32803333149cef2214a9bb8e762b3053298ac12b5efb72b6048da0d9f04cfaa8` |
