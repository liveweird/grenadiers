# Local learning bridge v1

This contract joins the optional Rust benchmark to the Python Gymnasium adapter. It grants no
production access. The engine owns seeds, real State, queued opponent, ordinary validation and
replay. The policy receives only normalized fair features and its own bounded proposal history.
The [experiment contract](cpu-challenger.md) owns budgets and promotion criteria.

## Process and requests

Start the already-built Rust test binary with its exact ignored interactive test, `--exact`,
`--ignored`, `--nocapture`, `--quiet`, and one test thread. `--quiet` keeps the harness test
name from prefixing the first JSON frame. Do not start Cargo for each environment step.
Requests are limited to 4,096 bytes before allocation grows further.
One process owns one environment. A client sends one JSON line per request, one request at a time:

```json
{"id":1,"op":"reset","arenaSeed":11,"simulationSeed":101,"opponentSeed":31,"updateCap":10800}
{"id":2,"op":"step","action":9}
{"op":"close"}
```

Reset replaces any previous episode. Seeds are byte values; updateCap is 1..10800. Initial
configuration is a 15x13 duel, human-controlled learning seat One and actual queued Hard70 seat
Two, all optional items/environment OFF, real basic drops retained. The source and experimental
controller identity are recorded separately. This asymmetric reference-opponent setup is a
capability screen, not proof of production superiority.

Action is Discrete(10): `action % 5` selects Stop, North, East, South, West; `action >= 5` adds
ordinary Bomb input. Inputs are admitted for the next physical update. Advance at most three
running updates per step, stopping at a natural result or the remaining update cap. Use the same input expiry and
manual-ID validation as the benchmark. Count admission and physical placement separately.

## Responses

Ignore Rust harness noise; each protocol response starts a new line with `CPU_LAB_V1 ` followed
by a JSON object. Echo the integer request id and operation; wrong/stale ids are errors.

```json
{"id":2,"op":"step","featureVersion":1,"features":[],"reward":0.0,"terminated":false,"truncated":false,"info":{"physicalTick":183,"runningUpdates":3}}
```

The example omits feature contents; the real vector must have exactly 1576 finite values in
[-1,1]. Reset returns the initial fair view with reward zero and both flags false. Natural
round results set terminated only. An update cap without a result sets truncated only; never
turn it into a draw. A truncation must return its actual final fair observation for correct
value bootstrapping. Terminal results may retain the last fair vector if no result-phase view
is available; terminal value is zero. The terminal info may add the honest episode report.

Terminal reward: own win +1, own loss -1, natural draw 0. Initially there is no shaping and no
reward for requesting bombs. Terminal outcome is public. Do not put hidden contents, seeds,
private opponent intent or privileged counterfactuals in policy observations or critic inputs.
Optional later shaping must have its own visible-progress definition and be reported separately.

Errors use `{"id":2,"op":"error","error":"invalidAction"}`. Invalid input must not advance
physics. Early exit, malformed JSON, nonfinite features and missing responses fail the run rather
than becoming training samples. The Python side bounds lines to 65536 bytes and exchanges to
15 seconds. Close reaps only its own process. This protocol is local experiment tooling.

## Fair feature layout

Build features from v21 recipient `Observation` alone, never from environment State or seeds.
The eight row-major planes each contain 195 cells in this order:

1. Hard terrain (1 or 0).
2. Visible soft block (1 or 0).
3. Visible ordinary timed bomb: 0 if absent, otherwise `0.01 + 0.99 * remaining/180`, clamped.
4. Visible finite flame: remaining/30, clamped; zero if absent.
5. Visible basic pickup: capacity=1/3, range=2/3, speed=1; zero if absent.
6. Living own actor cell (1 or 0).
7. Living rival actor cell (1 or 0).
8. Remaining game time / 10800, clamped and repeated across the plane.

Append sixteen scalars: own x/y, rival x/y (positions divided by width/height in fixed-point
units), own heading dx/dy, rival heading dx/dy, own/rival speed normalized by the public maximum,
own/rival bomb capacity normalized by the public maximum, own/rival blast range normalized by
the public maximum, then own/rival live bomb count normalized by the same capacity maximum.
Use canonical public maxima, clamp finite values, and retain signed heading components.
The version-one encoder uses speed denominator 5120 fixed-point units/second and capacity/range
denominators 8. Positions divide by board width/height times 1024 units per cell. These are
covered by encoder tests. No private residual,
held inputs, origin grace or cooldown estimate belongs in these features.

Hidden bombs/actors, remote/contact weapons, effects or unsupported overlays fail explicitly in
this initial bridge. Basic upgrades are ordinary real mechanics; the learned policy gets their
visible effects rather than a privileged prediction. Add differential hidden-state-equivalence,
shape/bounds, two deterministic reset, invalid-action-without-advance and natural/truncation tests.

The first policy may use two consecutive feature vectors plus one-hot previous requested action.
Requested input history is not proof of admission or physical placement. Keep policy inference
work (including encoder/history and network multiply-accumulates), timing and guard suppression
visible. A tiny MLP is an experiment, not evidence that these features or weights are sufficient.

## Bounded command programs

The inactive `cpu_learning.action_program` tooling represents short requested command sequences;
it does not change Gymnasium's ten-action space, bridge v1, checkpoints, rewards or live CPUs.
`Movement` uses the existing values Stop=0, North=1, East=2, South=3, West=4.
`Segment(movement, chunks)` and `ActionProgram(segments, bomb_on_start=False)` are immutable.
Segments must be a tuple containing one to three `Segment` values. Each duration is an integer
from one to three; booleans are invalid durations. The sum must not exceed three chunks.
Movement must be a `Movement` member and the bomb flag a boolean. Invalid constructor inputs
raise `ValueError`. Stop segments permit a deliberate wait.

`ActionProgram.compile()` returns a tuple of existing primitive action IDs. It repeats each
movement for its chunk count, adds five to the first action only when `bomb_on_start` is true,
and always appends a final Stop action. Thus every program contains two to four actions and
requests at most one Bomb, with a maximum of twelve running updates. For example,
East for two chunks followed by South for one, with an initial Bomb, compiles to `(7, 2, 3, 0)`.
Compilation is deterministic and has no engine, observation, reward or policy access.

Send each compiled action through an ordinary step exchange, inspect its resulting observation,
and stop immediately on either `terminated` or `truncated`; never send later chunks after either
flag. An exchange may advance fewer than three updates. Compilation neither executes a program
nor certifies escape, admission, bomb placement or safety. A later policy integration needs a
separate action-space identity and evaluation contract.

The shared cases in `server/src/game/rooms/roster_owner/cpu_challenger_action_program_cases.json`
bind Python compilation to native session conformance. Python tests cover validation, bounds,
mapping and immutability; Rust tests exercise the declared primitives through ordinary native
admission, early stopping, exact shadow/Replay43 verification and queue cleanup. Run the Python
suite with the isolated interpreter described in the [learning tools](../../experiments/cpu-learning/README.md).
