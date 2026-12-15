# Hard74 rejects a stale farm plant on Map 11

The 15×13 Map 11 native round gives Seat Two different planting
opportunities under the two human scripts. Against Fixed Idle, the bot
plans its first Bomb at worker basis 198 and the owner accepts the input
at update 204. Against Bomb Retreat, it accepts no bomb input and stays
alive for 615 updates. The worker did find a useful later plant in that
round. The attempted application failed when the visible bomb scene
changed between observation and admission.

## Worker proof and owner admission

At basis 300 the bot is stopped at `(12139,1536)` with one bomb
available. It aims to destroy soft block `(11,2)`. The worker charges
16,397 units and returns a one-update West movement with a Bomb intent
and contact proof. The plant is scheduled for update 307 in `(11,1)`.
The owner holds the completed result until its normal admission update, 306.

The worker saw bombs in `(1,1)` and `(13,10)`. Seat Three placed a new
range-two timed bomb at `(3,11)` on update 304. By admission the old
bombs were still present with their expected fuses, but the new one
was absent from the certificate. Actor assumptions, terrain, blocks,
oil and flame checks matched. The forecast's bomb check failed, and
the owner recorded one route rejection. The bot tried no manual input.
At the next worker basis, 309, its settled Stop was still recorded
at 300 and it chose a West lease without a bomb.

This explains the refused plant in this round. A recovery test must
use a newly published observation and prove the plant against all
visible bombs, including the new one.

## Reproduction

Apply the [reporting-only fixture](fixtures/cpu-hard74-map11-opening-audit.patch)
to the v1.3.86 source. Run the exact native Replay47 library test with
Rust 1.100.1. Both human scripts use simulation root 113 and CPU seed
label 71. Each instrumented run matches its unobserved control for
accepted inputs, final simulation, reports and replay.

```sh
cargo +1.100.1 test --release --locked -p grenadiers-server --lib \
  game::rooms::roster_owner::hard74_map11_opening_tests::hard74_map11_opening_bomb_divergence_is_reporting_only \
  -- --exact --nocapture
```

| Evidence | SHA-256 |
| --- | --- |
| [Archived reporting fixture](fixtures/cpu-hard74-map11-opening-audit.patch) | `996355fd53290fb3b30f9ceb242b952c7ccbbb18bf4aff62f31581b8791fd5b6` |
| `target/cpu-hard74-map11-opening/native-map11-opening-audit.log` | `521b00e3bb1d17a28b927aee78f7cdd44e8562c977c81cbb1df0ecccf7004a1f` |
| `target/cpu-hard74-map11-opening/native-map11-opening-audit.raw.log` | `f9ded3d4ac90b56beb24b836357c2db4548236fced0840e0170a5bab4939ec21` |
