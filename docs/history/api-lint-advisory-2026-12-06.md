# API-lint dependency assessment — 2026-12-06

## Audit and upstream availability

The committed web lockfile reports three moderate findings, zero HIGH and zero CRITICAL in
`npm audit --json --package-lock-only --ignore-scripts`. The three entries describe one chain:
`@stoplight/spectral-ruleset-bundler` 1.7.0 → `@rollup/plugin-commonjs` 22.0.2 → `glob` 7.2.3.
They are not three distinct underlying vulnerabilities.

[GHSA-c6wh-w8c3-cv3g](https://github.com/advisories/GHSA-c6wh-w8c3-cv3g) concerns absolute
ignore patterns when a glob root/working-directory path contains braces. The advisory lists
glob versions through 14.0.5 as affected and 14.0.6 as patched. Its presence in the dependency
graph remains an audit finding even when the affected operation is not used.

Official npm metadata for the latest
[`@stoplight/spectral-ruleset-bundler`](https://www.npmjs.com/package/@stoplight/spectral-ruleset-bundler)
is 1.8.0. It still declares `@rollup/plugin-commonjs: ~22.0.2` and Rollup `^2.80.0`, preserving
the affected chain. Updating this parent alone does not remove the findings. npm's proposed
automatic remediation is a downgrade to bundler 1.1.1, marked as a semver-major change;
this is not an accepted compatible fix. Replacing glob 7 with 14 through an override also
crosses its declared major version and has not been validated.

## Reachability and disposition

This is developer API-lint tooling, not a game/server dependency. `web/scripts/lint-api.mjs`
loads the fixed tracked OpenAPI document and YAML ruleset through the bundler's Node loader.
The installed 1.7.0 Node preset supplies the URL plugin; its node loader and bundle path do not
install the CommonJS plugin. In CommonJS 22.0.2, glob is called while enumerating configured
`dynamicRequireTargets`; the current Node-loader path does not configure that operation.
This source review narrows current reachability, without claiming the package is fixed or
safe under other bundler presets, plugins or future configuration changes.

No package, lock, runtime, severity threshold or advisory exception changes. No forced audit
fix, downgrade, broad major override or replacement ruleset loader is introduced. Existing
standard/custom API rules remain intact. A compatible upstream fix remains the preferred route;
reassess on 2026-12-13 or when the parent releases a dependency change. Open status belongs
only in [BACKLOG.md](../../BACKLOG.md#engineering-follow-ups).

## Evidence

The assessment uses clean application source `853ee1673dc2bd2ef475992b38716c4b496eca25`.
The audit exits 1 because moderate findings remain; this is not a HIGH/CRITICAL gate failure.
Preserved local inputs:

- `target/dependency-maintenance-current-web.json`: native audit against the committed lock.
- `target/dependency-maintenance-bundler-latest.json`: official registry version/dependency metadata.
- Installed source: bundler `dist/loader/node.js`, `dist/loader/common/bundle.js`,
  `dist/presets/node.js`, `dist/index.js`, and CommonJS `dist/cjs/index.js`.

No installation, dependency scripts, application build or game simulation is required for this
read-only assessment. This dated record supplements the
[earlier dependency maintenance](dependency-maintenance-2026-12-03.md); it does not replace
current release verification or change the deployed v1.3.69 image.
