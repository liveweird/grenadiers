# Hard75 chooses farming positions before lair births

The [Map 23 pursuit study](cpu-live-solo-map23-pursuit-2026-12-18.md)
showed that moving away from a visible pursuer was too late to improve
survival. Earlier in that round, Hard74 travels through column nine to
collect a Bomb Capacity pickup at `(4,1)`. A human bomb destroys the
pickup at world tick 641. At 645 the CPU chooses block `(10,5)` from
firing position `(9,5)`. It reaches that position at 690 and defers the
failed planting target, then reaches `(9,7)` at 744 and fails to plant
again. Both lairs spawn at 780. The CPU has already spent 135 updates
near their corridor trying to farm.

Hard75 adds a bounded fresh Farm preference after the ordinary origin
yield comparison. It uses public lair deadlines and the current effective
bomb fuse to compare stationary contact-envelope clearance at reachable
firing positions. Retained objectives retain their usual commitment.
The preference grants no movement or planting authority.

## Development comparison

The opt-in laboratory variant selected block `(9,2)` from `(9,3)` at
645. The first 77 accepted CPU operations match Hard74; at 690 it moves
North for twelve updates instead of South for twelve. It takes five
more tile transitions, visits six additional distinct cells and survives
115 more running updates. The scripted human still wins.

| Solo arena | Board | Hard74 updates | Laboratory updates |
| ---: | --- | ---: | ---: |
| 11 | 15×13 | 943 | 943 |
| 23 | 15×13 | 748 | 863 |
| 31 | 13×11 | 2,780 | 2,780 |
| 67 | 13×11 | 979 | 979 |
| 41 | 11×9 | 749 | 749 |
| 53 | 11×9 | 703 | 703 |

All six Hard rounds end in defeat in both arms. The other five Hard
cases preserve lifetimes, outcomes, bombs and transitions. Total work
falls from 6,465,128 to 6,449,932 units. Easy and Standard reports match
exactly in each pair.

| 72-case roster comparison | Released Hard74 | Laboratory preference |
| --- | ---: | ---: |
| CPU wins | 61 | 63 |
| Accepted CPU bombs | 690 | 706 |
| CPU alive updates | 296,523 | 297,989 |
| CPU cell transitions | 6,105 | 6,076 |
| Planning work | 674,594,895 | 672,438,946 |

Fourteen roster labels change physical trajectories. Two human victories
become CPU victories; the other winner changes are between CPU seats.
Some individual CPU lifetimes shorten. The aggregate improvement is
small, with two more CPU wins and sixteen additional accepted bombs.
All 72 episodes retain exact shadow execution and replay. Maximum work
is 65,536. The laboratory gate also affected its same-run Hard73 arm,
so these figures compare the trial against the previously frozen Hard74
reports. Production uses a dedicated mode and profile to keep earlier
identities immutable.

| Local development evidence | SHA-256 |
| --- | --- |
| `cpu-live-solo-prebirth/map23.log` | `5bbf380948969628a06d4dfb2f0a11e0a659126ead6c29e6a96a3430d637e366` |
| `cpu-live-solo-prebirth/six.log` | `14924167d33dd3d772ff4b1f64867390cca21361eb34b8b7bc99f133d875d5c0` |
| `cpu-live-solo-prebirth/hard74.log` | `20a73840a1b6a3d807dd739704f6290e3914df13404ba650553a40caabeea150` |

## Production comparison

Replay48 selects the new Hard75 profile. The production six-arena and
72-case screens run the ordinary queued room driver, capture accepted
operations and require exact shadow execution and replay for each arm.
All 72 Hard74 deterministic reports equal the previously frozen reports.
All 72 Hard75 reports equal the development reports after accounting for
the policy version. The six Solo pairs preserve the laboratory results,
and the Easy68 and Standard62 accepted inputs and deterministic reports
match across Replay47 and Replay48. The focal Map 23 test checks the first
77 CPU actions and the direction change at 690. Eight core selectors and
six server selectors passed using Rust 1.100.1 in the release profile.

```sh
cargo test --release --locked -p grenadiers-core -p grenadiers-server --lib -- \
  prebirth_farm replay48_closes replay47_closes --include-ignored --nocapture
```

Local production evidence `cpu-hard75-release/focused.log` has SHA-256
`c7e0d04c03eb2a6172414ef6ee4e5bb7852699e55205ccc2e43adb653374c411`.

## Release verification

The [v1.3.87 release](https://github.com/liveweird/grenadiers/releases/tag/v1.3.87)
points to `b436c4f900711ebf7cf6999c9fed2ec582039b81`, with the same tree as
the tested candidate `7bc9af889fef79ae8129fb82cfed33ac61181c36`.
The runtime image is `sha256:7c1bb9e517e6506536eb5ba189ec3d5deb053c80ad6a0b09402462e662240813`.
Its refreshed Debian packages clear the configured fixable HIGH/CRITICAL
scan. The 4,194,304 exhaustive masks passed in debug, release and
coverage; line coverage is 92.90%. The [Linux job](https://github.com/liveweird/grenadiers/actions/runs/50195046825/job/154801782104)
passed. The two initial Compose browser timeouts passed in isolation and
the other 26 scenarios passed in the full run. Both Kubernetes browser
smokes passed. The same image passed the local health, readiness and
WebSocket checks at port 8085. The version is available locally.

| Local release evidence | SHA-256 |
| --- | --- |
| `cpu-hard75-release/server-parallel.log` | `a04b80bdb53a84b8495481729adf2eee203f09c3e3fee256117cd26a7b1008b1` |
| `cpu-hard75-release/runtime/compose-browser.log` | `db5511faa167647ea67345d34b76635d4cd6f58de8a703e074d189873fcbeea0` |
| `cpu-hard75-release/runtime/compose-isolated-browser.log` | `e72ff093952ac43c62cf668eb7d7623d26c9ff5b0ca0745fcf3e701a031797d6` |
| `cpu-hard75-release/runtime/k8s-browser.log` | `b0de3198639f7fb7af0001f0a8eb78edb0a4e34d19d7d5dc30cc8b5dc0454a9b` |
| `cpu-hard75-release/runtime/image-scan.log` | `a221d1c354165157b44dde6a0819fff67ddbc574719f81429174502` |
