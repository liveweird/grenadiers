# Why Hard70 steers east on Map 11

Both [captured Hard70 bases](cpu-map11-hard70-incoming-basis-2026-12-14.md)
report a Bomb Capacity pickup at `(4, 1)`, west of the bot.
The refuge search treats pickup cells as obstacles and returns
the first step `(6, 1)` of its eastward route. Hard70 ranks its
certified pulses by distance to that step and chooses East.

The worker checks all ten pulses on each basis. The five
certified-only attempts refuse. All five pulses under
stationary-bomb assumptions certify, including West. The
three-update West pulse moves from `[6050, 1536]` to
`[5897, 1536]`. Its ordinary check uses 100 work units in both
replays, with more than 56,900 remaining at the start.

The independent West check includes the hazard forecast,
movement certificate and pit check in one budget. It spends
7,468 units against Hard70 and 7,466 against Standard62. Both
pass the existing short stopped-suffix check. The next trial
will let refuge steering consider known passive upgrades and
revalidate each short movement through ordinary admission.

The audit preserves the compared plan, contact certificate,
RNG draw count and reported work. Native controls keep the
exact original terminal fingerprints.

## Reproduction

Apply the [pulse audit fixture](fixtures/retained-search-map11-pulse-audit.patch)
after the [refuge route fixture](cpu-map11-hard70-refuge-route-2026-12-14.md#reproduction).
Build the server library tests with Rust 1.99.1 and
`cpu-experiments`. Run
`selected_map11_hard70_pulse_audit --ignored --nocapture`.
Both native controls and all typed comparison checks pass.
The fixture changes or adds seven files and preserves 2,915.
Local evidence is under `target/cpu-map11-pulse-audit/`.

| Local evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-map11-pulse-audit-pinned` | `3db8b6aa27c69d5fbab6f590d97baebad3b5676b4109f3caf20751ea4e11f069` |
| `source-proof.json` | `91988b1c824869a5e8132ee1b0beb4213e3195959e1b9c6e617a4270db39133a` |
| `build-pinned.jsonl` | `106df7074b4ac3cdf56ebc3023208a8cda57bdf8c962665c88124de439e77900` |
| `native-pinned.log` | `22502fbcbf3f2dab0e1fbaf40d4d5fb223fda8c20e4789966f92092253580ffb` |
