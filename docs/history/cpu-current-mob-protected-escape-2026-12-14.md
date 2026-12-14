# Hard70 native escape attempts during Heart grace

The [protected-contact proof](cpu-current-mob-protected-contact-2026-12-14.md)
certifies short departures in Map 29. This opt-in selector reads the
public board, protection countdown and nearby mobs. It chooses an open
lane with onward exits. Every attempt retains the full admission window,
stopped suffix, ordinary hazard guards, visible rival and pit clearance,
and positive movement along the selected axis.

| Arm | Accepted East holds with planning basis | Seat Four position at elimination |
| --- | --- | --- |
| Ordinary Hard70 | None during protection | `(9728, 9944)` |
| Heading-based threat | 12 at 1689 | `(9972, 9728)` |
| Include current mob overlap | 12 at 1689 and 1701 | `(10586, 9728)` |
| Also consider shorter holds | 12 at 1689 and 1701, 6 at 1716 | `(10893, 9728)` |

A new rival bomb appears at 1696. The owner ends the first movement early
at 1698. Both mobs still overlap Seat Four when the worker replans at 1701.
Their headings do not point toward the actor. Including current overlap
allows the second pulse. At 1716 the 12-update proof rejects while the
six-update proof certifies. From 1725 all three tested holds reject.

The actor reaches the next column, but the mobs catch up during the Stops.
Every arm ends at 1744 with Seat Three winning after 1,564 running updates.
Keep this selector experimental. Check whether a continuous route can
certify through the end of protection.

## Reproduction

Apply the [native escape fixture](fixtures/cpu-current-mob-protected-escape.patch)
after the [protected-contact fixture](fixtures/cpu-current-mob-protected-contact.patch).
Build release library tests with Rust 1.100.1 and `cpu-experiments`.
Run `selected_current_mob_map29_protected_egress --ignored --nocapture`.
It verifies the ordinary arm and the retained shorter-hold arm through real
worker dispatch, accepted-input replay and the shadow simulation. The
fixture reconstructs all seven edited files.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-current-mob-protected-escape/source-proof.json` | `113e74571ece931c769eedc68187e0afbd167aea9eacee78ea5e878a042e9024` |
| `cpu-current-mob-protected-escape/native-protected-short-holds.log` | `51a023d906b4210fd6ae7a7be4d3afb979930e6ae2f91e1ffa9d3403ce3ce698` |
