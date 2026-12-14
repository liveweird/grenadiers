# Contact limits after the Map 29 protected departure

The [native protected route](cpu-current-mob-protected-route-2026-12-14.md)
can carry Seat Four past Heart expiry. The bot ends its route near the
center of column 11, row 9, with both mobs still following. Two experiments
separate late planning failure from the contact proof for an earlier turn.

## What the renewed plan could certify

At the genuine reopening basis 1761, the bot is at `(11814, 9728)`.
Both mobs are at `(11110, 9728)`, 704 units behind. The ordinary worker
returns Stop without a movement lease after using 2,007 of 65,536 work
units. Physical contact ends the round at 1764.

An offline matrix pairs every cardinal direction with holds of 3, 6 and
12 updates and four admission widths. The stopped-safety horizon stays
fixed within each hold. All 48 attempts refuse movement:

| First-update choices | North, South and West | East |
| ---: | --- | --- |
| 1 or 2 | Swept mob contact | Mob contact during the final stop |
| 3 or 7 | Mob contact while waiting to start | Mob contact while waiting to start |

Earlier delivery alone cannot certify these late pulses. Exact shadow,
accepted-input replay, and the original tick-1764 natural result still pass.

## Earlier turns with fewer possible starts

At basis 1716, the two full-window South variants also failed contact.
Allowing only the earliest one or three normal starts makes neither
route feasible.

| South holds | First-update choices | Exclusive contact horizon | Result |
| --- | ---: | ---: | --- |
| 12, 12 | 1 | 1784 | Mob contact |
| 12, 12 | 3 | 1786 | Mob contact |
| 12, 12, 12 | 1 | 1799 | Mob contact |
| 12, 12, 12 | 3 | 1801 | Mob contact |

The attempted final Wait padding extends the replayed wait. The contact
horizon still derives from the last movement Stop, so the two-leg
horizons remain shorter than the full-window horizon of 1790. The
three-leg horizons also shorten from 1805. All four proofs refuse within
their actual shorter horizons. Every run reproduces the protected-pulse
input stream and the original mob elimination at 1744.

## First rejected movement

The instrumented proof finds the same first failing segment in all six
two-leg and three-leg trials across the one-, three- and seven-start
windows. With the earliest first update of 1717, the second South move
sweeps from `(11776, 10355)` to `(11776, 10406)` at update 1763.
Both pursuers start the proof at `(9958, 9728)`. The existing travel
bound permits up to 1,204 units by 1763. The near edge of the swept
contact area at row 9 is 1,179 units away along its open corridor.
That open path reaches the projected contact region before the actor
clears the junction. The contact guard refuses this earliest lane
before any terminal stop or later start can matter.

## Turning with less overshoot

The next comparison shortens only the second East hold from twelve updates
to eleven. The prior route passes the column center by 38 units and spends
movement turning back toward it. The shorter hold ends 13 units before
center and starts its South turn one update earlier.

| South holds | Possible first updates | Outcome |
| --- | ---: | --- |
| 12, 12 | 1 | Certified and admitted. Reaches column 11, row 10 and dies at 1850. |
| 12, 12, 12 | 1 | Certified and admitted. Reaches column 11, row 11 and dies at 1883. |
| Either | 3 or 7 | Contact refusal. The protected-pulse trajectory and death at 1744 are exact. |

Both admitted routes check the full existing contact proof, including the
stopped suffix. The owner accepts South at 1745 and 1760, plus 1775 for the
longer route. Ordinary planning resumes in both cases. Seat Three remains
the winner. The longer route gains 139 updates versus the pulse control
and 119 versus the earlier East-only route. The experiment depends on
delivery in the currently tested single-start window.

## Reproduction

- Apply the [late renewal fixture](fixtures/cpu-current-mob-teleporter-reveal-renewal.patch)
  after the [native route fixture](fixtures/cpu-current-mob-teleporter-reveal-route.patch).
  Run `selected_current_mob_map29_protected_route_witness --ignored --nocapture`.
- Apply the [turn windows fixture](fixtures/cpu-current-mob-teleporter-reveal-turn-window.patch)
  after the [turn fixture](fixtures/cpu-current-mob-teleporter-reveal-turn.patch).
  Run `selected_current_mob_map29_protected_turn_window_trials --ignored --nocapture`.
- Apply the [contact frame fixture](fixtures/cpu-current-mob-teleporter-reveal-contact-frame.patch)
  next. Run
  `selected_current_mob_map29_protected_turn_trials --ignored --nocapture`
  and `selected_current_mob_map29_protected_turn_window_trials --ignored --nocapture`.
- Apply the [aligned turn fixture](fixtures/cpu-current-mob-teleporter-reveal-aligned-turn.patch)
  after the contact frame fixture and run
  `selected_current_mob_map29_protected_aligned_turn_trials --ignored --nocapture`.

Build release library tests with Rust 1.100.1 and `cpu-experiments`.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-current-mob-teleporter-reveal-renewal/native-protected-renewal.log` | `c94809c1ea77cbdd808e0f2835f7f852b522841487eeff89bdd7bafe870bd692` |
| `cpu-current-mob-teleporter-reveal-turn-window/native-protected-turn-window.log` | `5cad12257642b745abae60eb0dd59067b99db3681c63b69218a469c9b2dbdc78` |
| `cpu-current-mob-teleporter-reveal-contact-frame/native-protected-contact-frame.log` | `99786e60172f0d63ee19f6a47cee56a46438e8dffac6aec479d0b341ce4cc176` |
| `cpu-current-mob-teleporter-reveal-contact-frame/native-full-contact-frame.log` | `3020cc66efd611d81b534f0327a4135ddce409c7bef82fe8f9a8b27c82950c36` |
| `cpu-current-mob-teleporter-reveal-aligned-turn/native-protected-aligned-turn-final.log` | `144bb75acd55e758ae3ede89488a01f7d50ad9b92c89b4ecc05aaaeca003e242` |
