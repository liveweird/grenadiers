# Hard70 continuous routes during protected pursuit

This offline audit attaches to the real worker observations produced by
the [native protected escape attempts](cpu-current-mob-protected-escape-2026-12-14.md).
It compares the same finite East route in both arms. Both use identical
forecasts, motion, rules, teleporter checks and stopped suffixes. The
experimental contact proof recognizes already observed protection only
until its exclusive expiry at 1744.

| Candidate basis | East holds | Exclusive tested horizon | Result in both arms |
| --- | --- | ---: | --- |
| 1689 | 12, 12, 12, 9 | 1760 | Mob contact |
| 1701 | 12, 12, 12 | 1760 | Teleporter guard |
| 1716 | 12, 12 | 1760 | Teleporter guard |
| 1725 | 12, 6 | 1763 | Teleporter guard |

Every motion lane reaches `(11814, 9728)`, including the final Wait.
The first proof has no visible bomb and reaches the ordinary mob-contact
check after expiry. From 1701, the distant bomb planted at 1696 is visible.
The current teleporter guard rejects a horizon longer than the flame
interval while a visible bomb and soft blocks remain. The later route
assessments stop at that guard.

No commands change. Both native arms retain the exact accepted operations,
physical trajectory, terminal evidence, and Seat Three result at update 1744.
Keep the protection-aware finite proof experimental while its terminal
route evidence remains inconclusive.

## Reproduction

Apply the [finite protected fixture](fixtures/cpu-current-mob-protected-finite.patch)
after the [native escape fixture](fixtures/cpu-current-mob-protected-escape.patch).
Build release library tests with Rust 1.100.1 and `cpu-experiments`.
Run `selected_current_mob_map29_protected_egress --ignored --nocapture`.
The fixture exactly reconstructs its five changed files.

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-current-mob-protected-finite/source-proof.json` | `903c386cb5dc9d93137fcdf87b466f9bc1f93199b45440a4847a15d7d219c39b` |
| `cpu-current-mob-protected-finite/native-protected-finite.log` | `6c07e6358219012c35ac7422831fb503fb8a7cb5bbbc24c0727b1860a09af844` |
