# Hard70 escape windows before mob contact

This read-only probe takes 11 public bases from the [two native Hard70
retreat traces](cpu-current-mob-stop-basis-2026-12-14.md). It checks cardinal
pulses with candidate admission windows of different widths. Each pulse
keeps the existing mandatory stopped suffix and runs through the normal
hazard and mob-contact certifier. No probe input enters the native round.

| Case and basis | New or earlier certified movement | Latest first update | Safe-until deadline |
| --- | --- | ---: | ---: |
| Map 41 at 882 | North for three updates | 885 | 898 |
| Map 41 at 885 | North for one update | 887 | 898 |
| Map 67 at 1092 | East or West for three updates with the ordinary window | 1099 | 1112 |
| Map 67 at 1095 | East or West for three updates with the ordinary window | 1102 | 1115 |
| Map 67 at 1098 | East or West for three updates with a narrower window | 1103 | 1116 |

On Map 41 the North pulse makes progress away from the pursuing mob. Its
proof ends at the public flame expiry, before a concealed pickup could
become available within the proof. By 888 all sampled windows still fail
the teleporter candidate-pair check. The next native trial attempts this
recovery before that limit, using ordinary admission.

On Map 67 the actor takes two early one-update South moves toward the
mobs. The only visible pickups at those bases are three distant Slow Foot
curses. East and West at 1092 and 1095 already certify with the usual
window and have clear lateral movement. At 1104 and 1107, the only
certified three-update movement is North toward the boundary. All sampled
windows fail by 1110. The native lateral comparison starts at 1092.

## Reproduction

Apply the [window probe fixture](fixtures/cpu-current-mob-window-probe.patch)
after the [worker audit fixture](cpu-current-mob-stop-basis-2026-12-14.md#reproduction).
Build the server library tests with Rust 1.100.1 and `cpu-experiments`.
Run `selected_current_mob_window_probes --ignored --nocapture`. Both native
rounds terminate with exact replay and match the pinned results. All 11
cloned bases agree with the worker. The fixture changes or adds three files
and preserves 3,259. Local evidence is under `target/cpu-current-mob-window-probe/`.

| Local evidence | SHA-256 |
| --- | --- |
| `source-proof.json` | `1496fe9250f4f1a10dca602fd26079778521a3db0e4dc95615eb201524366e70` |
| `grenadiers-server-current-mob-window-probe` | `4e259b51a492051588d7b77b7919dc3b87781272a42c76b2c4d52b3aa2ca188a` |
| `build-probe.jsonl` | `ee6364b69bfed1fdef55758b3b1af29a92d803a53277cb437cfcacd561a4ff65` |
| `native-probe.log` | `e62fd0bb09578142c1200c8009483758a7416eabef0c569a3ee01d6bdd93cf5c` |
