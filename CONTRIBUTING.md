# Contributing

Read [README.md](README.md), [architecture](docs/architecture.md), and the topic documents
relevant to your change. Executable configuration wins when documentation disagrees; correct
both in the same change. This document and `docs/` are the current reference for the
implemented stack.

## Conventions

- Use four spaces in Rust and two in TypeScript, JSON, YAML, and Markdown. Rust formatting
  comes from rustfmt; TypeScript follows ESLint and the surrounding style.
- Rust modules/functions use `snake_case`, types use `PascalCase`. React components use
  `PascalCase`; hooks use `useCamelCase`. JSON fields are `camelCase`.
- Keep source files at most 400 lines. Split by responsibility rather than moving complexity
  into a helper with no domain meaning. The repository gate checks this ceiling for `.rs`,
  `.ts`, and `.tsx` files under `core/src`, `server/src`, `web/src`, `e2e/tests`, and every
  immediate `e2e/*-tests` directory, including nested source files. It skips directories named
  `node_modules`, `dist`, `coverage`, `target`, `playwright-report`, or `test-results`, plus
  generated `*schema.ts` and `*realtime.ts` files.
- Use `--color-*` semantic properties in `web/src/App.css` for recurring UI roles; retain
  distinct one-off shades when their meanings differ.
- Import the used Mantine stylesheet dependency closure in canonical stylesheet order,
  with globals first and application overrides afterward. Recheck rendered states when
  introducing a new Mantine component.
- Resolve Rust `#[path]` test modules through tracked directories in a clean checkout;
  inline modules change the relative path base. Do not rely on empty local directories.
- Keep `core/` independent of networking, async runtimes, storage, and UI libraries.
- Fix lint warnings; do not add baselines or lower coverage floors to accommodate new code.
  Any deliberate rule exception needs a local explanation and review.
- All visible UI text belongs in EN/PL locale resources; add matching keys together.

## Changes and verification

### Local-first verification

This is a single-maintainer project. Successful local checks are as authoritative as remote
checks for the same tested source and environment. Run remote checks when they add distinct
coverage, such as Linux behavior not exercised locally; do not require duplicate full suites
for branch pushes, pull requests, merges, and release tags.

Run independent checks and isolated test groups in parallel. Reuse dependency/build caches and
verified artifacts, while retaining assertions, coverage floors, source identity and failure
reporting. For worktree tasks, confirm the absolute working directory, branch and source commit
before editing or checking; pass that directory explicitly to commands. Checks in another checkout
do not verify the candidate. For interface layout changes, verify the affected browser states
and viewport geometry before the full frontend coverage run; finish visual corrections before paying for the complete
suite. Keep latency measurements and browser assertions of short-lived lifecycle states
isolated from competing heavy workloads. Retain each running command's
session ID and log; resume it when execution yields instead of launching another copy.
Do not rebuild shared-target executables while partition workers still launch them; keep Cargo
ownership exclusive until those partitions finish, or use a separate target directory.
In worktrees, reuse the primary checkout's build cache with an absolute `CARGO_TARGET_DIR`.
Relative `target/...` paths create duplicate caches inside each worktree. Keep check logs in the
primary checkout's `target/` as well, so removing a completed worktree preserves its evidence.
Use the shared `target/trivy-cache` for local image scans; do not create a cache per release.
Remove owned temporary exports, source copies and preview containers after recording acceptance.
After replacing a previously built source copy with an archive, refresh crate-entry-point mtimes
before Cargo; preserved archive timestamps can otherwise reuse an older executable. Verify archive
bytes against Git and check that the selected test count matches the intended package.
Use the same explicit Python interpreter for measurements and numerical recomputation; different
working directories may resolve `python3` differently, including standard-library statistics.
Assertion-based measurement runners must reject optimized Python so validation cannot be disabled.

Quiet output alone does not establish a hang. Before interrupting a check, inspect elapsed time,
process CPU and a known passing run; Vitest coverage can remain quiet until its worker completes.

Record the tested commit, commands, outcomes, environment and deployed image digest concisely.
Repeat checks for relevant changes, failures or an identified coverage gap. Do not add repeated
approval, evidence-generation or review cycles to routine changes. See [testing](docs/testing.md)
and [release verification](docs/releases.md#release-verification-policy).

Update contracts first for transport changes. Regenerate types, add runtime conformance and
behavioral tests, and update API guidance in the same change. Add a scenario document with
verbatim test titles for every Playwright spec. Never edit generated types directly.

Run the relevant `scripts/gates.sh` targets before submitting.
Use `node scripts/check-repository.mjs` for the executable repository/source-size check;
`scripts/source-size.mjs` exports helpers and does not run that check by itself.

The server gate tests both debug and release profiles; required state changes must execute
outside assertions. Use ephemeral listeners and
independent test state; never rely on test order or shared developer database contents.
Update the canonical topic document when behavior or operational requirements change.

Keep work status and priorities only in `BACKLOG.md`. Feature guides describe current behavior;
move dated acceptance results, source/image identities, seals and screenshot fingerprints into
`docs/history/` or release records, and link to them once. An artwork-only update should not
require refreshing narrative hashes in feature guides; retain automated asset integrity checks.

Use Conventional Commits, following Flow's convention: `feat:`, `fix:`, `docs:`, `chore:`,
`test:`, or `ci:`, optionally scoped (`fix(server): reject invalid input`). No local Git
history existed at scaffold creation; this is an adopted convention.

Pull requests explain the concrete problem and resulting behavior, link relevant issues,
list verification performed and remaining limitations, and include screenshots for visible
UI changes. Keep unrelated refactors separate. Do not commit secrets, generated build output,
or credentials. Commit dependency lockfiles and review updates intentionally.
