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
