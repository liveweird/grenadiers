# A fresh Search renewal when one worker slot is missed

This experiment protects the escape in the [isolated deadline-miss case](cpu-paced-miss-diagnosis-2026-12-13.md).
The Driver validates an accepted continuation from the current fair
observation. It uses the same scene, chain validation and two movement
orders as ordinary Search. The worker resumes the remaining search
with the same planning allowance. The ordinary completed result keeps
priority. The split preserves on-time decisions and charged work.

The pending renewal is available for one exact slot on a submitted job
whose receiver is still empty at pre-step. It requires the same birth,
owner, position and timing of the visible owned bomb, and the same
direction as the immediately preceding accepted movement. It grants
three updates and sends no manual action. The Driver cancels the worker
request before applying the fallback and remembers the decision only
after the ordinary movement receipt. A generation change cancels the
pending authority. The first experiment also blocks consecutive
fallbacks and leaves the mailbox cancellation lifecycle intact.

## Controlled result

| Arm through the 1,800-update window | Admitted human actions | Physical result |
| --- | ---: | --- |
| Ordinary on-time control | 1,066 | Both survive, fingerprint `fb0934a87dc74b13` |
| Split on-time search | 1,066 | Exact control trajectory |
| One missed result at 1779 | 1,066 | Exact control trajectory |
| Consecutive misses at 1779 and 1782 | 962 | Hard70 wins at update 1,711 |

The recovered single slot commits West for execution 1780. Its fresh
continuation validation costs 6,493 logical work units. The whole
on-time and single-miss recovered paths each consume 9,897,840 units of
focal controller work, including History ingestion, with the same
1,066 admitted inputs in order. The input fence at 1779 rejects the
pending generation and admits no fallback. All arms reproduce in shadow
and Replay43. The paired misses commit only once and expose the existing
escape interruption limit.

The split charges 3,133,138 units across 493 owner prefixes in the
on-time arm. Moving that work ahead of enqueue can change queue order
and time available before the step. The controlled proof uses manually
serviced queues, so paced load acceptance remains open. Queue denial
and disconnected results currently follow the existing expiry path.

## Verification

Three Core split-parity tests, seven continuation tests and one
chain-renewal test pass. Two focused server fallback tests, two prior
boundary tests, the isolated-miss test and both controlled application
tests pass. All 96 inactive development reports match outside the four
elapsed fields. The archival feature Clippy run still reports the
pre-existing `question_mark` lint in `chain_recovery_probe.rs`.

Materialize the [isolated deadline-miss fixture](cpu-paced-miss-diagnosis-2026-12-13.md#reproduction)
and apply the [renewal prefix delta](fixtures/retained-search-renewal-prefix.patch).
It changes or adds 12 files and preserves 2,854 byte for byte. Build with
Rust 1.99.1 and `cpu-experiments`. Run the following selectors.

- `selected_paced_retained_renewal_fallback_ --ignored --nocapture`
- `paced_driver::boundary_tests`
- `selected_paced_missed_slot_consequences --ignored --nocapture`
- `selected_lateral_recovery_development_map_ --ignored --nocapture --test-threads=8`

Local evidence is in `target/cpu-search-renewal-prefix/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-renewal-prefix-final` | `f448b3353e0331ccc6f2c92ec47d333bb81f747f2058777a4e8e5c71acdafd7d` |
| `source-proof.json` | `481fe51ec4b2769bada80eec75f292653c5a027f9533d9aceabe0b18baea4834` |
| `renewal-prefix-final-build.jsonl` | `9b2cfe9aeed53bf3ef38f2808f5472269124a19f92ff445eb2d1925d869fe3ff` |
| `renewal-prefix-final.log` | `683b894da6c572470fdc1ec2add8e9b5c519e07bd0c4f7d3fcf411f5d56af901` |
| `renewal-prefix-inactive96.log` | `d0f86146c25b01d7c7b31f6b37c6cd6d99a8faba3e567193ded4c9e16b62e795` |
