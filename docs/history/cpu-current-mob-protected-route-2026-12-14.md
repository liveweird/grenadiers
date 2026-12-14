# Executing the protected Map 29 route

The [earliest Teleporter reveal audit](cpu-current-mob-teleporter-reveal-2026-12-14.md)
certifies two finite routes past Heart expiry from the protected-pulse trial.
This experiment runs one of them through the ordinary worker and roster owner.
At basis 1716, a fresh proof obtains both the typed route and its contact lease
from the same public observation. The proof consumes 7,001 units from that
decision's existing budget. The owner performs its usual admission and checks
the route and the lease against subsequent observations.

| Accepted input basis | Seat Four's command |
| ---: | --- |
| 1716 | East |
| 1728 | Stop |
| 1731 | East |
| 1743 | Stop |
| 1761 | Ordinary planner returns Stop |

Seat Four finishes the two East moves at column 11, row 9 and remains alive
through update 1760. The regular worker plans again at 1761. Its Stop leaves
both mobs in pursuit. They reach the bot at 1764, 20 updates after the
protected-pulse control dies. Seat Three wins both rounds. Both accepted
operation streams reproduce exact shadow simulation and private replay.

The route shows that the owner can execute a protected departure and still
resume ordinary planning. The later stop leaves the pursuit unresolved.

## Turning before the final stop

Two further proofs start at the same worker basis and use the same seven
possible first updates. They append South moves to the East route while
retaining normal stopped intervals.

| South holds | Destination | Exclusive route horizon | Result |
| --- | --- | ---: | --- |
| 12, 12 | Column 11, row 10 | 1790 | Mob contact refusal, 8,490 work |
| 12, 12, 12 | Column 11, row 11 | 1805 | Mob contact refusal, 10,156 work |

Both motion proofs reach their destination before the contact check refuses
authority. Each falls back to the exact protected-pulse input stream and
terminal result at 1744. The tested route shapes add no new accepted movement.

## Reproduction

Apply the [native route fixture](fixtures/cpu-current-mob-teleporter-reveal-route.patch)
after the [reveal-bound fixture](fixtures/cpu-current-mob-teleporter-reveal-audit.patch).
Build release library tests with Rust 1.100.1 and `cpu-experiments`.
Run `selected_current_mob_map29_protected_route_witness --ignored --nocapture`.
The native test checks the exact accepted commands, physical arrival, survival
through the certified horizon, ordinary replanning and the natural result.
The [development comparison](cpu-hard71-pursuit-2026-12-14.md) preserved this
Map 29 control under Hard71 in both reference seed labels.

For the South continuation, apply the
[turn fixture](fixtures/cpu-current-mob-teleporter-reveal-turn.patch) next
and run `selected_current_mob_map29_protected_turn_trials --ignored --nocapture`.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-current-mob-teleporter-reveal-route/source-proof.json` | `979d8244fefa20357d5513f2e9108e311fa4df8f62819dad03350e5abb033b93` |
| `cpu-current-mob-teleporter-reveal-route/native-protected-route-final.log` | `f3ebf4faf0b75c1c971ede4e5b38c5b960da50b8488d99f02c514517ca2710bb` |
| `cpu-current-mob-teleporter-reveal-turn/native-protected-turn.log` | `4c08f3e5e934737e6c7e011549ec0706f5299a3184892461e99de86ca253517b` |
