# Consecutive fresh Search renewals

The first [renewal-prefix experiment](cpu-search-renewal-prefix-2026-12-13.md)
protects one missed Search worker slot but deliberately refuses a fallback in
the immediately following cadence slot. In the controlled paired miss at
observations 1779 and 1782, that guard admits West for execution 1780, suppresses
the newly checked West renewal for execution 1783, and seat One dies to its own
bomb.

This follow-up tests a narrower alternative. Consecutive fallback is a separate
opt-in mode; the existing disabled and one-slot modes remain unchanged. Every
cadence publication prepares the retained-continuation prefix from its own fair
observation and current Core history. A missed result may consume that exact
publication's fallback once. It never extends or reuses the preceding grant.

## Authority and equality gates

The consecutive gate uses two owner-side facts created only after an ordinary
movement action is accepted.

1. `HumanActionBoundary::history().admissions().back()` is the authoritative
   accepted-admission record. It must be the immediately preceding three-tick
   cadence, have the same directional movement, and have no accepted bomb.
2. The Driver-issued `MovementReceipt` returned by the accepted movement path
   must match the seat, world, round command epoch, admission tick and direction
   of the prior fallback. This receipt is not worker output.

The prior Search receipt must also match world, seat, epoch and input generation,
and its observation and expected execution ticks must each be exactly three
before the current receipt. Finally, the fresh decision's complete
`EscapeContinuation` must equal the previously accepted continuation. That
equality includes owner, bomb cell/range/birth and visible identity, expected
detonation, root/turn/switch/end, retirement, speed and residual. An identity or
generation transition clears the stored receipt and continuation.

The equality gate does not use a worker's speculative accepted-history clone.
The fresh prefix does use the newly prepared Core history to revalidate the
current view, but admission authority remains the owner boundary plus the
Driver-issued movement receipt.

## Controlled result

| Arm through 1,800 updates | Fallback executions | Admitted actions | Result / fingerprint |
| --- | --- | ---: | --- |
| Ordinary on-time control | none | 1,066 | running / `fb0934a87dc74b13` |
| Consecutive mode, no misses | none | 1,066 | exact control |
| Existing single mode, misses 1779 and 1782 | 1780 | 962 | `Winner(Two)` / `584f9013346eba57` |
| Consecutive mode, misses 1779 and 1782 | 1780, 1783 | 1,066 | exact control |
| Bounded diagnostic, plus miss 1785 | 1780, 1783, 1786 | 1,066 | exact control |

The independent prefix charges are 6,493, 6,400 and 6,298 logical work units.
The recovered two- and three-miss arms match every control admission, the full
physical trajectory, controller work `9,897,840`, shadow and Replay43. The
no-miss opt-in arm is also exact. The existing single mode preserves its known
double-loss behavior.

An early miss with no eligible retained renewal admits no fallback. An actual
input-generation fence rejects pending authority. The two existing paced
mailbox boundary tests and the three Core prefix parity/refusal/budget tests pass.
This package does not widen queue denial or mailbox-disconnection behavior.

## Verification and reproduction

Materialize `target/cpu-renewal-prefix-load/source` and apply
[the consecutive-renewal delta](fixtures/retained-search-renewal-consecutive.patch).
Build the server library tests with Rust 1.99.1, `--release --locked --offline`
and `cpu-experiments`. Run the exact ignored selector ending in
`selected_paced_consecutive_renewal_fallback_preserves_escape`, the earlier
single-fallback and generation-fence selectors, `paced_driver::boundary_tests`,
and the Core `prepared_tests` selector.

The frozen archive is `target/cpu-renewal-consecutive/`. Its source differs from
the prefix-load stage in five server files and preserves 2,861 files byte for byte.
All five sources remain below 400 lines. No broad 96-case
regression, heldout evaluation or training was run.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-consecutive-renewal-release` | `99421d8e2b6f3b11b659c7aa437b1deb18f53ff81f46871da0e8f9dac15608d5` |
| `source-proof-zerocontext.json` | `5fb345cbf03ffb9f89a8d85821267232a2771e7c21ee4fe6103125891c1fe50b` |
| `consecutive-renewal-build.json` | `0e9b0d003e36e4d9224bccb304beeaa8dcd9c993926571371fd90db91927b29d` |
| `consecutive-renewal-run.log` | `f8f008b0ecbd2f08486d15c49ae938117e4ba508a70fc2a9a0cca6d0795840dc` |
| `consecutive-renewal-previous.log` | `d74134fb3201800e4984300e6c9d6a786a56eed89cd4e414e835ae95067f7b60` |
| `consecutive-renewal-boundary.log` | `79fc1afc5f0499fed2d17351cda90a39ee5728ecd70cd5aaf05d46e618050891` |
| `assessment.md` | `179ba6f58b6e8c0d4db6710e0d5d42e2850dd8c0d9a04570d4f018087bc41c0e` |
