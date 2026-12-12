# Web, browser test and Debian dependency refresh — 2026-12-12

Pull requests [#431](https://github.com/liveweird/grenadiers/pull/431),
[#430](https://github.com/liveweird/grenadiers/pull/430) and
[#132](https://github.com/liveweird/grenadiers/pull/132) update the grouped npm dependencies and
the pinned Debian runtime base. Vite's output changed, so the standalone validators were
regenerated from the existing schemas. The checkout independence test accepts the updated
module marker. The StrictMode test checks that only the live mount creates a renderer.

Playwright 1.65.2 ships Chromium 159.0.8154.6. The test-only screenshot and trace hooks now
require those versions. The existing diagnostic test exercised real screenshot stages and
the trace fixtures. A separate Chromium probe confirmed category availability, trace and
clock marker completion, process samples and session cleanup.

The default browser run passed 26 of 28 scenarios and found stale cleanup steps in the solo
and round camera tests. Both scenarios passed focused reruns through the current confirmed
exit flow. The camera test resumes its clock before leaving the match.

- Application and image source `8eb1a31eeffcf844695e3d79f3c2382f8018e3d9`. Later changes affect
  E2E diagnostics and documentation.
- The repository gate, API and gameplay contracts, lint, unused-code checks and E2E static
  checks passed. All 7,473 frontend tests passed across 179 files with 95.37% line and 88.92%
  branch coverage. The production build measured 396,870 gzip bytes of JavaScript and 18,359
  of CSS, within the existing limits.
- Both frozen npm installs succeeded with lifecycle scripts disabled. Registry signatures
  verified for all 518 web and 138 E2E packages. The web audit reports the three known
  moderate Spectral tooling findings. The E2E audit reports zero findings.
- The Linux arm64 production image `sha256:0ff2755ee175b44090a03a635111e157c8bf21da12a6d369b653829c36be2932`
  passed hardened startup, health and readiness. Eleven served assets matched the exported
  image. The pinned Trivy gate reported zero fixable HIGH or CRITICAL findings. The full
  HIGH/CRITICAL scan found eight HIGH and one CRITICAL without available fixes, and zero secrets.

The frontend preview reused v1.3.78 backend evidence. The stable release uses a separately
verified image with the subsequent Serde security fixes.

## Final runtime candidate

The release combines Node 26.14.0, Rust 1.100.1, the five reviewed Rust library updates
and the patched Serde packages. `serde_json` 1.0.157 addresses
[RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649),
[RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650) and
[RUSTSEC-2026-0659](https://rustsec.org/advisories/RUSTSEC-2026-0659). Serde 1.0.230 replaces
the yanked 1.0.229 family. Cargo deny passes advisories, bans, licenses and sources.

Node 26 passed the complete frontend gate with the same 7,473 tests and coverage floors.
The final Linux arm64 image built from `decae18fddf12c05e31bbb547f8c3795683fa0df` has ID
`sha256:267a8df125d5e76cba2cf3d652b9ec634fa1dbe8aaff3669333d67adec296920`.
Its eleven web assets match the frontend preview byte for byte. The hardened Compose preview
passed health and readiness with PostgreSQL. Readiness returned 503 when PostgreSQL stopped
and returned to 200 after PostgreSQL recovered. Trivy found zero fixable HIGH or CRITICAL
findings. The full HIGH/CRITICAL scan found eight HIGH and one CRITICAL without available fixes,
and zero secrets.

The Rust debug, release and instrumented coverage profiles completed all 32 replay partitions,
covering 4,194,304 masks in each profile. GitHub's Linux debug and release checks passed on
`95ef456e19249453b0b45967355f316e95217bce`. The initial coverage report could not find the
new Cargo executable layout. The report recovered from the same three hashed binaries and
40 hashed raw profiles with the unchanged 90% line floor. It measured 93.02% line coverage.
The report staging compatibility fix preserves this layout translation for subsequent runs.

Eight focused browser scenarios passed on the final image, including a duel, WebSocket
roundtrips, match exit and solo reconnect. A smaller WebSocket smoke also passed with the
pinned Node 26 Playwright runner. The Kubernetes manifest and pinned tooling gates passed.
