# Why Hard70 stops before two mob contacts

The [current-default terminal trace](cpu-current-default-terminal-2026-12-14.md)
showed two bots accepting Stop repeatedly before hitboxes overlapped.
The new audit captures eight authentic Seat Two worker bases per match.
Cloning each basis reproduces the worker's survival plan, contact lease,
logical work and RNG draws. Work parity includes the ordinary planner and
the worker's subsequent teleporter selection.

| Case and observation ticks | Native result and movement certificates |
| --- | --- |
| Map 67 bomb-retreat, 1092 and 1095 | South, one update per pulse |
| Map 67 bomb-retreat, 1098 | North for three updates, the only certified direction |
| Map 67 bomb-retreat, 1104–1110 | Stop after all candidates fail swept or stopped mob contact |
| Map 67 bomb-retreat, 1113 and 1116 | Stop after every candidate fails the wait before its possible start |
| Map 41 fixed-idle, 873 and 876 | Stop, then North for three updates |
| Map 41 fixed-idle, 882–897 | Stop after all 11 candidates fail the teleporter candidate-pair check at each basis |

Map 67 shows no other successful directional certificate after 1098.
A different ranking at those late bases has no movement to select.
Map 41 has 12 distant flame cells expiring at update 898. The expired
cells can expose pickups. The contact guard finds possible teleporter
pairs whenever the pulse's safety window extends through that expiry.
The next comparison will shorten the admission interval while preserving
all existing contact and stopped-safety checks.

## Reproduction

Apply the [worker audit fixture](fixtures/cpu-current-mob-stop-basis.patch)
after the [current-default terminal fixture](cpu-current-default-terminal-2026-12-14.md#reproduction).
Build the core and server library tests with Rust 1.100.1 and `cpu-experiments`.
Run `selected_current_mob_stop_bases --ignored --nocapture`. The two native
rounds, all 16 worker clones, two audit tests, 171 core experiment tests,
and the release check without the experiment feature pass. The fixture
changes or adds 12 files and preserves 3,249. Local evidence is under
`target/cpu-current-mob-stop-basis/`.

| Local evidence | SHA-256 |
| --- | --- |
| `source-proof.json` | `7cf08eba56fc96b986f4bff33b175634f5b9b1bc44de246e4fed8538be2ffbbc` |
| `grenadiers-core-current-mob-stop-basis-parity` | `7d38f252555f301c9e11f148888103b7134205c2882cb5e739565f9eb7e91397` |
| `grenadiers-server-current-mob-stop-basis-parity` | `79b8298173dbcd943d4199b40b81bf8552a3df21e979683e99a004adf7e1dd04` |
| `build-worker-parity.jsonl` | `a8374fcd9d68b0cacbd32f914bf5601bf103f7667e7b246e5cc5933ca1ff0d40` |
| `native-parity.log` | `e39f80741f0927094d714e202201c91004b1e56a466d83452c7b5896c23af49d` |
| `core-focused.log` | `7b1b79abddeffb7129af7e99879be3ef695fafcab9218312fd602c6a72f79526` |
| `core-experimental.log` | `53c9a3f98695f129eb052c91dd607c3c4e0b24e525ee928800fc2b747357454c` |
| `build-default.log` | `a16e1915d771609e7b542b2d84ec96d7579c7860fd55ce8420c8176e17ee6e58` |
