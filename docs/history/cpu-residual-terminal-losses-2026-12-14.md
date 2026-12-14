# Tracing the two residual-checkpoint losses

The [development screen](cpu-residual-checkpoint-2026-12-14.md)
turned two plant-first wins against Reactive into losses for
Seat One. The paired native audit reproduces both changes under
both seed labels and captures the terminal detonations.

| Map | First changed input drain | Control winner fingerprint | Trial loss fingerprint | Trial fatal update |
| --- | --- | --- | --- | ---: |
| 11 | 2817, Stop to South | `ac607039e42aecf9` | `eeb9dae9562ae049` | 7528 |
| 29 | 2847, Stop to East | `413fecd6f0132214` | `d68dec1268d5741f` | 7381 |

On Map 11, the first later Search bomb is placed in `(1, 6)`
three updates earlier. Both arms detonate it alongside a second
own bomb and survive that chain. The trial later dies in
`(11, 7)` when Search's own bombs in `(11, 9)` and `(11, 7)`
detonate together.

On Map 29, both arms place the first later Search bomb in
`(1, 2)` at 4651 with the same range and fuse. The trial dies
in `(9, 1)` when Reactive's range-2 bomb in `(9, 3)` detonates
at 7381. The losses follow later tactical exchanges after the
initial movement diverges. Keep the plant-first control while
evaluating narrower uses of the checkpoint.

## Reproduction

Apply the [paired loss fixture](fixtures/retained-search-residual-terminal-losses.patch)
after the [checkpoint fixture](cpu-residual-checkpoint-2026-12-14.md#reproduction).
Build the server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_residual_checkpoint_terminal_losses --ignored --nocapture`.
All eight native replays pass. The fixture changes or adds
three files and preserves 2,926. Local evidence is under
`target/cpu-residual-terminal-losses/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-residual-terminal-losses-pinned` | `a06249ea31d848b08669501c3cd52d11242d1462470d0ddff733be4945b32849` |
| `source-proof.json` | `10b81772bd4d56156cab22de4e5e25465313f6b4af9852b55ea663fa8b048c08` |
| `build-pinned.jsonl` | `1f8ae9463255fe50940ce9688b0b0c2339018a475f0dcd08931e0132d8f83902` |
| `native-pinned.log` | `8abdc0bdd9c892f27d02298b314bd245b2518e208b75bbbb4ac0ec845452a7d4` |
