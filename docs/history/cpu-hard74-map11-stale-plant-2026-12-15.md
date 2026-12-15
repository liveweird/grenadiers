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

## Recovery after a confirmed Stop

A controlled trial keeps the ordinary rejection at 306 and sends one
real Stop through owner dispatch at 307. The normal publication confirms
it at 309. The worker plans from the bot's unchanged position with all
three now-visible bombs and its real memory. The Farm target `(11,2)`
remains. Hard74 spends its full 65,536-unit allowance and issues an
ordinary eight-update West move without a plant.

The only change in accepted inputs is the extra Stop. Seat Two still
places zero bombs, survives for 615 updates and crosses 18 tiles. Seat
Four wins at 1,023 running updates. Shadow and replay are exact, with
no failed, dropped or outstanding jobs. The confirmed Stop makes the bot eligible to plan a new plant.
The normal search does not complete the proof in this scene.

For this trial, apply the [fresh Stop fixture](fixtures/cpu-hard74-map11-fresh-stop.patch)
after the reporting fixture, then use the same Cargo arguments with
`game::rooms::roster_owner::hard74_map11_opening_tests::hard74_map11_replans_after_an_owner_confirmed_stop`.

## Work spent on the reactive plant

Live preflight at 309 accepts the reactive assumptions. The ordinary
West fallback costs 22,103 units and remains available. The strict
plant path refuses all five directions before route search because
there are visible bombs. The separate reactive path has 43,417 units
left. It spends 26,053 on West and 4,341 on each other direction. All
five exhaust their slices while constructing a forecast.

A second trial uses the same confirmed Stop and gives West the 43,417
remaining units. Forecast construction finishes. The escape route then
runs out of work. The bot takes the same ordinary West move, with the
same accepted tape and terminal outcome as in the confirmed Stop trial.
Run `hard74_map11_reproves_west_with_the_shared_remaining_allowance`
in the same test module and with the same Cargo arguments.

## Reuse of the paid baseline forecast

The third trial reuses the already paid absent-bomb forecast from
West's ordinary fallback at basis 309. The observation, hazard history,
forecast limits and route rules stay the same. The original forecast
cost 20,196 units and the lookup costs one. The new hypothetical-bomb
forecast uses 20,291 units and the escape route takes 9,017. The worker
finishes purpose and contact checks with 52,336 units spent in total.

The owner accepts West and Bomb at 315. The bomb appears in `(11,1)`
at 316 and detonates at 496. The target block is absent at the end of
the round. Seat Two survives the detonation and is eliminated at world
update 792. Shadow and replay match the accepted tape exactly, and
there are no cancelled, failed, dropped or outstanding jobs.

| Result | Released Hard74 | Paid forecast reuse trial |
| --- | ---: | ---: |
| Seat Two bombs placed | 0 | 1 |
| Seat Two alive updates | 615 | 611 |
| Seat Two tile transitions | 18 | 16 |
| Running updates | 1,023 | 612 |
| Total planning work | 3,569,686 | 5,058,060 |
| Winner | Seat Four | Seat Four |

The trial establishes that a fresh plant can fit inside the existing
limits. Keep the current policy on this route. The experiment gains one
bomb, slightly reduces mobility and survival, and increases the round's
planning work by 41.69%.

For this trial, apply the [forecast reuse fixture](fixtures/cpu-hard74-map11-reuse-forecast.patch)
after the fresh Stop fixture, then use the same Cargo arguments with
`game::rooms::roster_owner::hard74_map11_opening_tests::hard74_map11_reuses_the_paid_absent_forecast_for_full_west`.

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
| `target/cpu-hard74-map11-opening/native-map11-recovery.log` | `8f55eabf23f057a11fdf3a5ebaf9c1f44da7b57ed60376992e1b8676f48915ad` |
| `target/cpu-hard74-map11-opening/native-map11-shape-stage.log` | `b41b98e48981fc9dfc75dc5bc88189ff4fa949dc7bb3559bfa5776ae8320aec6` |
| `target/cpu-hard74-map11-opening/native-map11-full-west.log` | `53b576af4ab67aa5fed01ae8dd60d2b1e5716b37009bb4bfde60e93bfad80f8f` |
| [Archived fresh Stop fixture](fixtures/cpu-hard74-map11-fresh-stop.patch) | `92cd99b0575546dbf8de9ab79eb443e66cfee9c8234670e5e13473f2afae5614` |
| `target/cpu-hard74-map11-opening/native-map11-reuse-west.log` | `e4073f789c7c665ea815e0487109f80d4b7822e092889d78be87ec00a72d9678` |
| `target/cpu-hard74-map11-opening/native-map11-reuse-west.raw.log` | `1d966dce240c3e6936632f4139da41dce29ffe9881bb1070073173177480787f` |
| [Archived forecast reuse fixture](fixtures/cpu-hard74-map11-reuse-forecast.patch) | `5b976a805cdc25afc9772c58d5e39d5c1a4d9d35fb2dad1ed3a7cfe79df8e58c` |
