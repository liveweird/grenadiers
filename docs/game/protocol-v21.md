# Gameplay v21: weighted Bomb Capacity drops

Gameplay21 is the paired live contract on `/api/v1/game/ws`. Its authoritative sources are
`api/gameplay-v21.schema.json`, Rust `core::protocol::v21`, generated browser declarations and
the standalone frame validator. Authentication requires protocol21; older versions are rejected
before credential claim. Deploy server and browser together and reload open tabs.

Accepted room settings and `updateSettings` require `bombCapacityDropMultiplier`, an integer
from 1 through 10. New rooms select 5; Classic selects 1, Restore selects 5, and All on/off
preserve the value. It multiplies the existing Bomb Capacity selection weight, leaving the
separate concealment trial unchanged. See [settings](settings.md) for normalized probabilities.
A genuine multiplier-only change advances the settings revision and resets human readiness;
an identical update does neither. Creator, phase, epoch and stale-revision checks are unchanged.

V21 retains rules10, ContactV2 Punch, Bomb-only manual input, recipient privacy,
board sizes and bounded frames. Live rooms select `SightEscapeV7` (navigation7) and `BasicUpgradeV1` (rewards1). CPU68/62/75 observe
accepted settings and public pit facts without learning concealed items.
New rooms use generator7 with lair clearance and pit-layout2. The explicit published v21
constructor remains pinned to generator6/pits1 and CPU60/61; older construction/replay profiles
retain their original settings and algorithms. Snapshot and admission binding validate the
expected construction profile as well as accepted settings; they never infer it from a capture.

Private replay43 binds gameplay21, generator7, pit-layout2, `SightEscapeV7` (navigation7), `BasicUpgradeV1` (rewards1), CPU68/62/70 and complete
accepted settings. Private Replay44 identifies Hard71, Replay45 identifies Hard72,
Replay46 identifies Hard73, Replay47 identifies Hard74 and Replay48 identifies Hard75
with the same wire contract and physical rules. Archived replay39 retains navigation3 and the same CPU profiles; replay33
retains navigation3 and CPU62/64. Published replay32 retains generator6, pit-layout1 and CPU60/61.
Reconstruction uses the same initial configuration and accepted updates. Historical replay
profiles reject new multiplier provenance rather than silently ignoring it. The
[archived v20 contract](protocol-v20.md) remains a reference for the unchanged contact controls.

Private Replay40 retains reached-target navigation4; Replay41 remains the archived navigation5
profile with rewards disabled. Replay42 retains navigation6 and basic rewards; Replay43 fixes
the off-center pursuit-to-escape retreat while keeping reward policy1,
retaining ordinary sight/patrol without new wire fields or CPU policy identities.

Snapshot and personal-admission binding receive the expected reward policy from the trusted
runtime. Existing binding APIs retain disabled rewards; the explicit opt-in v21 APIs validate
`BasicUpgradeV1`. Captured state cannot select its own expected reward policy. CPU observation
still receives only the ordinary filtered exposed pickups, without hidden reward queues or RNG.
