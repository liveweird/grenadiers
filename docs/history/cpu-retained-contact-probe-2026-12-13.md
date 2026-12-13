# Modeled recovery from a retained soft-block contact

The [stall audit](cpu-frontier-lane-stalls-2026-12-13.md) finds an accepted
East escape pushing against a soft block on map 17, Seat One against Hard70.
This fixed probe uses the fair observation at execution 1843, after ordinary
renewal completes. Its checked stationary-rival prefix leaves the actor at
the same position.

The probe reuses the already built hazard scenario and runs the existing
observed-hazard recovery with a copy of the remaining decision budget. The
standalone audit suspends the lateral development recorder during that
search and keeps the original East command and its continuation.

Two candidates complete. The model selects North with a retained continuation
for the same bomb at `(3,1)`, starting at 1843 and retiring at 2005.
At the probe point the decision had used 7,954 work units. The additional
search uses 26,645, for 34,599 of 65,536 combined units. This establishes
modeled feasibility under the existing recovery assumptions. The North route
still needs native admission, displacement checks and survival through the
flame retirement.

The native comparison preserves fingerprint `feb05f019e19248b`, physical
steps, admitted inputs, focal controller work, Frontier selection counts,
exact shadow and Replay43.

## Verification and reproduction

Apply the [recovery probe delta](fixtures/retained-search-retained-contact-probe.patch)
after the [stall capture](cpu-frontier-lane-stalls-2026-12-13.md#verification-and-reproduction).
It changes or adds six files and preserves 2,852 files. Build with Rust 1.99.1
and `cpu-experiments`. Run
`selected_retained_contact_recovery_probe --ignored --nocapture` on its own.
Local evidence is in `target/cpu-retained-contact-probe/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-retained-contact-final` | `c86a349445286d92e21f11794d334cbcb0ad5d3f8717d9996803ef2156edc0ef` |
| `source-proof.json` | `db1e7df1ae48b592fb36534c3afa2e21b2b4b6b997d19c8cbfb93e4f99e1cf0b` |
| `build-final.jsonl` | `3f88750751a8acaf0f70ddb1e80f9a101e4f5e0ada357d8dfa6cd7f56cfe3dcf` |
| `final.stdout` | `65b1a1b3dec3d922372c4866bec13e0fd3e32293079f695eddfaece747d80443` |
