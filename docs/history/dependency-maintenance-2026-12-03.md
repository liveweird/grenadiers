# Tooling advisory maintenance — 2026-12-03

The web and browser-test projects shared vulnerable minimatch 10 through their lint tools.
Native npm audits reported ten moderate findings in web and eleven in e2e; several were
parent-package paths to the same matcher. No HIGH/CRITICAL finding was present.

## Remediation

The three direct development dependencies were updated separately and each step passed both
complete lint commands:

| Package | Previous | Accepted |
| --- | --- | --- |
| eslint | 10.11.0 | 10.16.0 |
| typescript-eslint | 8.70.1 | 8.74.0 |
| eslint-plugin-sonarjs | 4.2.1 | 4.2.3 |

Normal exact-version npm installs selected minimatch 11.0.10 through upstream dependency ranges.
There was no forced audit fix, global matcher override, peer-policy change, advisory suppression
or lint/coverage-budget relaxation. The only application-source edit removes an obsolete lint
suppression while preserving its type and explanatory comment. Runtime dependency records and
Rust sources are unchanged; Cargo local-package versions advance to 1.3.36.

The upstream [ESLint notes](https://github.com/eslint/eslint/releases),
[TypeScript ESLint release](https://github.com/typescript-eslint/typescript-eslint/releases/tag/v8.74.0),
[SonarJS changelog](https://github.com/SonarSource/SonarJS/blob/master/packages/analysis/src/jsts/rules/CHANGELOG.md)
and [matcher advisory](https://github.com/advisories/GHSA-c859-jr93-m5j4) informed the review.
The affected minimatch 10 line has no patched release; updating its parents avoids imposing a
new major matcher version on incompatible consumers. Unaffected v3/v5 copies remain scoped
to their existing consumers.

## Verification

- Source candidate: `066dce7bd096d979e88fbe65d2a305956675669d`.
- Clean `npm ci --ignore-scripts --no-audit` succeeds for both independent npm projects under
  pinned Node 24.21.0 with npm 11.19.0. No changed dependency declares a lifecycle install script.
- Native audits report **zero vulnerabilities at every severity** in both updated lockfiles.
  The committed-candidate `scripts/gates.sh security` also passes Rust advisories, licenses,
  sources and bans. No Rust dependency version was changed.
- `npm audit signatures` verifies all 517 installed web packages and all 135 installed e2e
  packages; provenance attestations verify for 120 and 51 respectively. Independent review also
  confirms all 21 changed-package cached tarball digests match their lockfile SHA-512 values.
- Independent dependency review approves the scoped manifest/lock changes, Node/peer compatibility,
  unchanged production graph and comment cleanup.
- Frontend tests pass in two complete groups: 174 coverage files/7,441 cases and the isolated
  validator-generator file/seven cases, **7,448 total**. Coverage remains 95.54% lines, 92.58%
  statements, 91.85% functions and 88.95% branches, with unchanged floors.
- API lint/contracts, realtime/gameplay contracts, production validators/build/bundle checks,
  both unused-code checks, e2e type/scenario checks and the repository gate pass. Every intended
  test remains enabled. Bundle output remains 399,832/400,000 compressed JS bytes and
  17,524/20,000 CSS bytes.

## Runtime reuse and release scope

All nine rebuilt `web/dist` files have exactly the same inventory and SHA-256 contents as the
accepted v1.3.35 image. Rust application sources, external Cargo dependencies, toolchains,
protocols, fixtures, Dockerfile and deployment configuration are unchanged. No runtime code
consumes Cargo's product-version environment values. This supports reuse of the v1.3.35 backend,
replay, browser, image and Compose/Kubernetes acceptance under the local-first policy.

Version 1.3.36 publishes a **source/tooling-only release**. No new runtime image is built, relabeled
or promoted. Localhost:8085 retains accepted v1.3.35 image
`sha256:a8abb51ff834444a908d67f6eacfaa914a1b43167ecd890f73abb3f73c015804`.
The existing container had exited cleanly on December 2, without OOM or startup error; restarting
that same image restores healthy health/readiness endpoints for the user's playtest.

An extra verification command accidentally omitted the `repository` selector and started the
full backend gate. It was stopped with exit 130; its partial results are not release acceptance.
A focused TCP test reproduces `EPERM` in the sandbox and passes with loopback access. The
correctly scoped repository gate then passes. No test, failure, threshold or source assertion
was removed to accommodate that environment restriction.
