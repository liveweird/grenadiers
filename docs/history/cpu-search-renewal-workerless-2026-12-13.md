# A fresh Search renewal after queue denial or sender loss

The [owner-prefix experiment](cpu-search-renewal-prefix-2026-12-13.md) retained the
current escape when a submitted worker result missed its slot. This follow-up
exercises a real bounded queue denial and a worker sender disconnect, both at
observation 1779 of the same native Driver case.

The fixture fills the 32-entry Search queue with already cancelled jobs before
the target submission. Those entries drain on the next update. In the disconnect
arm, the target job enters the queue and is cancelled before the worker services
it, dropping its sender. Both faults use an explicitly pumped planner for
deterministic delivery. They do not measure fault frequency under load.

The opt-in path retains a prepared exact-slot movement when submission fails or
the reply channel disconnects. It uses the same current observation, existing
work allowance and accepted-action history as the previous fallback. The Driver
checks the world, round, tick and input generation before consuming the renewal.
It goes through ordinary input admission and commits only from the accepted
receipt. A queue-denied slot never counts as a submitted job. The existing
one-use cadence limit and expiry of the old worker mailbox still apply.

## Controlled results

| Arm through the 1,800-update window | Admitted human actions | Physical result |
| --- | ---: | --- |
| Ordinary on-time control | 1,066 | Both survive, fingerprint `fb0934a87dc74b13` |
| Queue full, workerless renewal disabled | 961 | Hard70 wins at update 1,711 |
| Queue full, workerless renewal enabled | 1,066 | Exact control trajectory |
| Sender disconnected, workerless renewal disabled | 961 | Hard70 wins at update 1,711 |
| Sender disconnected, workerless renewal enabled | 1,066 | Exact control trajectory |
| Queue full with a same-tick input fence | 961 | Generation rejected, Hard70 wins at update 1,711 |

Each recovery commits exactly one West renewal at execution 1780, charged
6,493 logical work units. Both recovered arms preserve all 1,066 typed inputs
in order and the full 9,897,840-unit focal controller total. After the input
generation advances, the Driver rejects the pending receipt before applying
any focal action at that slot.
All arms match shadow and Replay43. The
[previous eight-room sample](cpu-search-renewal-prefix-load-2026-12-13.md)
recorded no queue denials. This follow-up changes only the test-owned Driver
harness and establishes no production performance result.

## Verification

Materialize the [prefix-load fixture](cpu-search-renewal-prefix-load-2026-12-13.md)
and apply the [workerless renewal delta](fixtures/retained-search-renewal-workerless.patch).
It changes six files and preserves 2,860 files byte for byte. Build with
Rust 1.99.1 and `cpu-experiments`. The two workerless selectors, two prior
renewal selectors and two native Driver boundary tests pass.

- `selected_paced_workerless_renewal --ignored --nocapture`
- `selected_paced_retained_renewal_fallback --ignored --nocapture`
- `paced_driver::boundary_tests`

Local evidence is in `target/cpu-renewal-queue-fallback/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-queue-fallback` | `5e5c4a687843908d6d3c598c2e286ea8d5fcc01d52aae5a0bf7b5ba08c28a922` |
| `source-proof.json` | `50ffd63d7d0c7cd9441b8162771e8a2f95ef7676379169e2ca00402f26f37d7b` |
| `queue-fallback-build.jsonl` | `96d4d177c2818f1882984c73b696e0952515f5e8532c475eaaa7dfddf552c656` |
| `queue-fallback-focused.log` | `af2c18fabb7d4875d9f25c1f598ba65b57f8a03d86ef70b058c38b4307ecc76c` |
| `queue-fallback-old-renewal.log` | `f57a906e0b7ea94dc7f93f071559594b65fbbe2c3a29f2035d4bb7a8f6674425` |
| `queue-fallback-boundary.log` | `910367d9341cc73e3e2c8d0b9b1427c471c723a2425c511ed34fbdc7eb508161` |
