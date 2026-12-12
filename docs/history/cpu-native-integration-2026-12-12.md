# Native CPU task integration precheck — 2026-12-12

The [fixed precheck](../game/cpu-program12-pilot.md#required-native-factory-integration)
ran once against the preserved bridge on map 80, simulation seed 101 and opponent seed 31.
The maintained Stable-Baselines3 2.9.2 `DummyVecEnv` ran two positive clearance controls
through the native factory and alternating scheduler. The second completion automatically
reset a third child, which was closed after its prefix.

| Run | Prelude | Result | Native updates | Primitive reservations |
| --- | --- | --- | ---: | ---: |
| 0 | East bomb | Success, raw reward 1.0 | 252 | 84 |
| 1 | South bomb | Success, raw reward 1.0 | 252 | 84 |
| 2 | East bomb | Unused prefix finalized | 72 | 24 |
| Total | | | 576 | 192 |

Both positive controls returned a vector reward of 0.9850748777389526. Their terminal
observations differed from the next reset observations, which matched the corresponding
child records. Generation started at zero for every child. Clean finalization preceded
each new process. The trusted bridge requires exact native shadow and Replay43 results
and an empty input queue for clean exit. Public primitive traces, engine counters and the
shared budget agreed for all three children.

The supervised worker finished in 1.71 seconds, with a 120-second watchdog and a cap of
288 primitive reservations. Each requested task had a 360-update limit. The final prefix
used exactly its 72-update allowance. This check used scripted inputs and the first training
fixture only. It supplies evidence for the factory/scheduler boundary before a training pilot.

## Evidence

- Candidate source `91d5340342c9d66110716f22c3c081ad9770eb41`. All 160 optional Python
  tests passed on Python 3.12.14. The repository and diff gates passed. Independent review
  verified no failed terminal result can start another case through vector autoreset.
- Frozen bridge source `402bf31131093332566cf51907a2d88553e83e78`, executable SHA-256
  `e4be65bd709faa81056e868b1368e5979c2a3c5c7ebf3bf5febef970dfb0d4fa`.
- Local records in `target/cpu-native-integration81/`. Manifest SHA-256
  `b037ad78e06b2b8e10795a6aa06bc58efe780c678999a42598654ff4136ce272`.
  Worker report SHA-256 `1b94963aac9ee02b10cec82f696deea1762701c791554a9a8cf7176bc18d9a96`.

The [experiment guide](../../experiments/cpu-learning/README.md#precheck-native-alternating-tasks)
describes the freeze and run commands. Work status and training prerequisites remain in the
[backlog](../../BACKLOG.md#single-player).

## Linux runtime verification

The Linux arm64 production build passed with the pinned Rust builder. The candidate image
is `sha256:b0ec011a4f82f85ee114aaecbc91a87bdab445d9ddc7d8e5a12b1da68b664e64`.
The server SHA-256 is `121de6664f5affb5c3e014642bc4755c789782a0b61d4ee38516d7bf034a0175`.
A hardened Compose preview passed health and readiness. All 11 served assets matched
v1.3.80 byte for byte. The pinned Trivy scan using the current local advisory database
found zero fixable HIGH or CRITICAL vulnerabilities.

The Chromium authentication, realtime and room lifecycle tests passed on the first run.
The rendered duel reached the expected authoritative result, but its DOM assertion missed
the three-second display window. The unchanged duel test passed in isolation against the
same image. Build, image scan, preview and browser records are in
`target/cpu-native-integration81-runtime/`. Source-level game, dependency and
Kubernetes verification was reused from the prior releases for unchanged inputs.
