# Screening retained escapes against later visible fuses

The [fixed Map 37 recovery](cpu-map37-future-fuse-native-2026-12-14.md)
converted a loss into a draw. The structural trial checks an
accepted retained escape when a newer public rival bomb is in
range on the actor's current row or column and its fuse outlasts
the escape's safety window. The preliminary check uses alignment
and range. The full forecast includes walls and determines whether
the original route completes.

A failed extended proof can trigger a paid observed recovery
from the same decision budget. The guard adopts only a completed
movement continuation bound to the same confirmed own bomb.
Duplicate checks suppress repeat proofs for the same public bomb
set, route tile and hazard window. Work is capped at 48,000 units
per check, within the 65,536-unit decision allowance.

| Policy | Wins | Draws | Losses | Points out of 96 | Non-exempt stationary rate |
| --- | ---: | ---: | ---: | ---: | ---: |
| Frontier escape control | 20 | 74 | 2 | 57 | 1.221% |
| Later-fuse guard | 20 | 74 | 2 | 57 | 1.236% |
| Plant-first control | 22 | 74 | 0 | 59 | 0.932% |
| Authentic Hard70 | 30 | 56 | 10 | 58 | 0.087% |

The guard reproduces the Map 37 Seat One draws against Hard70.
Both Map 23 Seat Two Reactive draws become losses with physical
fingerprint `d76b47b2f0ee41d2`. Ten other trajectories change
and keep their results. The 82 remaining physical fingerprints
match. The paired score difference against Hard70 is −1.04
percentage points with a map-clustered 95% interval of
−7.95 to +5.86 points.

The 96 matches record 46 proofs, 22 accepted extended routes,
24 extended rejections, 16 replacements, 438 duplicate skips
and zero budget exhaustions. The guard spends 1,927,992 work
units. Total controller work rises from 5.946 to 6.018 billion
units as match trajectories diverge. Keep the frontier control
for this comparison and trace the new Map 23 loss before
narrowing the guard.

## Reproduction

Apply the [structural guard fixture](fixtures/retained-search-future-fuse-guard.patch)
after the [Map 37 read-only proof](cpu-map37-future-fuse-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_future_fuse_guard_development --ignored --nocapture --test-threads=8`.
All eight native shards, 215 core experiment tests and the prior
read-only Map 37 exact replay pass. The fixture changes or adds
nine files and preserves 2,915. Local evidence is under
`target/cpu-future-fuse-guard/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-core-future-fuse-guard-verified` | `a4163167c27d42b4f0196ae348ee27f463913b4edd1039f8ef83dcfbb74a49f2` |
| `grenadiers-server-future-fuse-guard-verified` | `e85666138759553a18da3e4b992ede7f5a3a3daf73ffef1ef4b50e9119d8cf31` |
| `source-proof.json` | `7b9e973fb177c6d72ebf2f041afe4d5ca829ad897807359c4cbec622b0c28bd0` |
| `build-verified.jsonl` | `1c0e02e5af5959e3c53e6dafd83fd5d64b3697450980dc1d81eeb497bbeb501b` |
| `development-verified.log` | `887319e2f313395f7c63906538d4cae42b2c60e3c211008a7d7bc8ba4b167a8b` |
| `development-summary.json` | `270c0ca34d9f15354bb0e79f82cd0ec2996c08d030f8c5febf0e3b63ffc1aca6` |
| `core-verified.log` | `8b34b6449ee2771651f7772fdba44ca1238c4fb217219d3f9d5537c4a70568bf` |
| `regression-probe.log` | `635192d2a4c3d4e934f5b59246a784d52eb50e0b1238a35c50779a889c84e5c2` |
