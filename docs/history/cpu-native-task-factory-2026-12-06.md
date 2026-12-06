# Inactive native-task factory — 2026-12-06

## Bounded assembly component

This slice supplies the trusted native assembly layer for the
[alternating scheduler](cpu-alternating-task-2026-12-06.md). The complete pilot and real
factory/scheduler integration check remain separate capabilities in the
[proposed pilot design](../game/cpu-program12-pilot.md). Work status belongs only in
[BACKLOG.md](../../BACKLOG.md#single-player).

The factory validates the canonical first training map and preserved native profile before
launching. Process creation is deferred until a declared prelude is requested. Existing
transport, fixed-case environment, evidence, shared external primitive budget, program executor
and owned-bomb task are composed without changing their behavior. The factory creates no new
budget or deadline. Construction failures clean resources owned before the child is returned.

After return, the managed child owns its lifecycle. Its close must finalize the full chain and
verify native closed/nonbroken/zero-exit state before the next engine can be created. Dirty
finalization blocks further creation; no unbounded child archive is retained. The component
does not provide an optimizer, model, complete pilot or training allowance.

## Verification

Verified source: `e0c7c27ece4e4274b112ee2ebe7d46dc4c4492e8`.
All 152 optional Python tests pass on Python 3.12.14 in 1.900 seconds; seven focused factory
tests pass in 0.002 seconds. Repository, line-limit and diff gates pass. Independent source
review is clear. Review corrected cancellation masking: cleanup groups now preserve
`KeyboardInterrupt`/`SystemExit` alongside errors through `BaseExceptionGroup`, while ordinary
exception groups retain their existing type.

Tests assemble the actual existing wrapper chain around a fake engine and verify fixed
map/settings, the same external budget object, deferred creation, invalid/exhausted-budget
rejection, one-child ownership and clean release. Construction, managed-wrapper construction,
silent close, broken/nonzero finalization, delegated/fallback failures and cancellation are
covered. Dirty states block another engine. Fake engine exchange raises if called, proving
these tests do not reset or step a native episode. They require no ignored retained artifacts.

This verifies assembly/ownership only. Real factory/scheduler composition remains subject to
the separately frozen integration precheck. No model, optimizer, real episode or trial is run.
Accepted native task results remain bound to their prior source identities.

## Runtime acceptance

Accepted Linux arm64 image:
`sha256:4a095451a183ad533f1aa07774446089dd0246de3ace6c956e60ad9ac1f0509d`.
Server SHA-256: `ad216e7c08901b275d77806ea0af92ec3959850c5426e51d2b911ee51c537757`.
The fresh production build and hardened non-root preview pass health/readiness and all eleven
asset comparisons with v1.3.77. Normative pinned Trivy has zero fixable HIGH/CRITICAL;
the full scan retains sixteen HIGH and one CRITICAL unfixed vulnerabilities and zero secrets.

Compose on localhost:8085 uses the exact image with diagnostics enabled. Deployed image,
server bytes, health/readiness and all eleven served assets match acceptance; v1.3.77 remains
available for rollback. Owned preview, source archive and extraction containers are removed.
Runtime evidence remains under `target/cpu-native-factory78-runtime/`; deployed proof is
`target/cpu-native-factory78-deployed.json`.

Unchanged Rust/Linux, dependency, frontend/browser and Kubernetes evidence is reused from
v1.3.77. Optional Python checks use the supported macOS environment; no Linux Gymnasium/PyTorch
validation, native factory integration, training allowance or live AI improvement is claimed.
