# Hard70 pursuit and Heart grace in Map 29

The [stopped-junction trial](cpu-current-mob-graph-stop-egress-2026-12-14.md)
turned Seat Four east too early and shortened its survival. This audit
captures the real control worker bases, movement admissions and contact
events through the elimination. It runs finite route checks on the same
public inputs without substituting any commands.

| Update | Observed behavior |
| --- | --- |
| 1641–1647 | Seat Four repeatedly stops at `(9728, 9484)`. Two mobs approach along the same column. |
| 1650–1662 | A South command brings Seat Four to `(9728, 9944)`, where it stops. |
| 1657–1687 | A distant rival bomb detonates and its five flame cells expire. |
| 1684 | Both mobs overlap Seat Four. A Heart prevents damage and starts 60 updates of grace. |
| 1686–1743 | Every captured worker decision is Stop. Observed grace falls from 58 updates to one. |
| 1744 | Grace expires while both mobs overlap the actor. Seat Three wins. |

The assessed route is four East movements of 12, 12, 12 and 9 updates,
followed by a one-update Wait. Every allowed start reaches column 11,
row 9 in the motion model. The teleporter check rejects the full route
at bases 1641, 1644, 1647 and 1686. At bases 1689 and 1692 the route
reaches the ordinary mob-contact check and fails there. The captured
observations at those two bases include 55 and 52 updates of active
grace respectively. Both full route proofs extend past its expiry.

The control produces the same 1,564 running updates, winner, shadow
state and accepted-input replay. Test whether observed grace can certify
shorter departure pulses after the flame clears. A successful native
escape must survive after expiry.

## Reproduction

Apply the [approach fixture](fixtures/cpu-current-mob-map29-approach.patch)
after the [finite route fixture](fixtures/cpu-current-mob-finite-route.patch)
and its parent fixtures. Build the release library tests with Rust
1.100.1 and `cpu-experiments`. Run
`selected_current_mob_map29_approach --ignored --nocapture`.
The fixture changes six files and exactly reconstructs the tested tree.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-current-mob-map29-route/source-proof.json` | `9b374438780ad4b4f9c5a0ffa3069d7aa07ded97b302539e7cc7fe4276a5e054` |
| `cpu-current-mob-map29-route/native-map29-grace.log` | `8fc3cffddcfc82b048e2ffe54849465f5126660b96864aae294358ec17904e9c` |
