# Rust builder image refresh — 2026-12-12

[Dependabot #380](https://github.com/liveweird/grenadiers/pull/380) refreshes the Rust
1.100.1 Bookworm builder from `49b7b30` to `e8e9a26`. The production and measurement pins
now match. The application source, external dependency graphs and deployment manifests
are identical to v1.3.79. Cargo's local package versions are 1.3.80.

- Tested source `83068e8d9e80a99083b0f390a11388fc0b45137f`. The Linux arm64 production build
  compiled with a fresh BuildKit Cargo cache namespace. The measurement image built its
  locked test executable without running measurements, and the copied Node binary passed
  a linkage smoke test against the new builder.
- Image `sha256:67e3a102397641a2c5be06193750df88212aa1ae7d448aa7738f259ef333d34f`.
  Server SHA-256 `bb30c4b3963da1cf4fee6ac00a1e8ef585dedbe66245a7b00ea40df2b7b5a4a3`.
  The rebuilt server resolves the same runtime libraries as v1.3.79. The hardened preview
  passed health and readiness, and all 11 served assets matched the v1.3.79 image byte for byte.
- The repository gate passed. Four Chromium tests passed against the rebuilt server and
  covered a rendered duel, authentication, realtime traffic, and room lifecycle.
- The pinned Trivy gate found zero fixable HIGH or CRITICAL findings. The full scan reported
  eight HIGH and one CRITICAL without available fixes, and zero secrets.

The v1.3.79 source-level suites, dependency audits, PostgreSQL fixture and Kubernetes manifest
evidence were reused for their unchanged inputs.
