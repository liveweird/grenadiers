# Timed West exit from the map 17 corridor

The [retained contact trial](cpu-retained-contact-native-2026-12-13.md) found
that moving North stays in the origin tile and moving West immediately would
reach the blast. This experiment uses the same map 17 Seat One match against
Hard70 with the archived Frontier lane preference enabled. It keeps the
ordinary waiting inputs until a West move completes both movement orders
through the comparison horizon.

Bomb 13 detonates at update 1975. Its flames expire at 2005. Starting West
at 1996 would sweep the actor's footprint into the fire at 2002. The check
rejects that move and ordinary Stop is admitted. Starting at 1999 completes
both movement orders. The native run admits West at executions 1999, 2002,
2005 and 2008. Search leaves tile `(6,1)` for `(5,1)` at update 2010
and survives. The matching control first leaves at update 2019.

| Result | Control | Timed West |
| --- | --- | --- |
| Physical fingerprint | `feb05f019e19248b` | `99dfb367a5118507` |
| First tile exit | 2019 | 2010 |
| Round result | Timeout draw | Timeout draw |
| Non-exempt stationary updates per 10,800 updates | 82 | 99 |
| Shadow and Replay43 | Exact | Exact |

The nine-update earlier exit comes with a 20.7% rise in full-match
stationary updates. This exceeds the paired progress limit. Preserve the
control for development comparisons.

The trial accounts for the complete West forecast through update 2017 in
both movement orders. Each native West pulse uses ordinary admission and
fresh accepted history. The old retained continuation is relinquished at
the first West pulse. Ordinary Search resumes after the tile exit. The
five measured decisions use at most 3,223 of 65,536 work units each.

## Reproduction

Apply the [timed West delta](fixtures/retained-search-retained-contact-timed-west.patch)
after the [native contact stage](cpu-retained-contact-native-2026-12-13.md#reproduction).
It changes or adds nine files and preserves 2,856. Build the server library
tests with Rust 1.99.1 and `cpu-experiments`.

- `selected_timed_west --ignored --nocapture` runs the two control and
  application tests.
- `selected_retained_contact_native_application --ignored --nocapture`
  and `selected_retained_contact_recovery_probe --ignored --nocapture`
  reproduce the existing North and read-only probe evidence exactly with
  timed West disabled.

Local evidence is under `target/cpu-retained-contact-timed-west/`.

| Evidence | SHA-256 |
| --- | --- |
| `grenadiers-server-timed-west-canonical` | `4a55abfb056589513c6e8fecd3b9cf2b3ec2a244c45ef08e265e216d6040ec83` |
| `source-proof.json` | `de25f9b44ef9feed9ccbb4df0af8a28375d925db77ff3bfb4904c85ab851245d` |
| `build-canonical.jsonl` | `eaa1c79da92f8085984c21bb146761299a5a7cf721e32ae8ba436e26d4996d68` |
| `timed-canonical.stdout` | `c2853d2cd9a22192c075235d5a4de80df64ca230a8cefa590bf67c8c650d1828` |
| `inactive-north-canonical.stdout` | `bbdaeac010b922e440166dd3a98b636254f54a49cf217fa3426b8fb4cc00aab1` |
| `inactive-probe-canonical.stdout` | `bf2173458a0bf60b87b1130d38744b2fdbc506c6e87fcd3b2adf66d9a1e2c07f` |
