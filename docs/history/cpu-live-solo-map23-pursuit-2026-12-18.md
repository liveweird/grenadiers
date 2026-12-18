# Hard74 pursuit on the 15×13 Solo Map 23

The [matched Solo screen](cpu-live-solo-difficulty-2026-12-18.md)
showed Hard74 eliminated after 748 running updates and Standard62 after
3,503. The test captures each profile's real worker observations,
memory, decisions, contact authority, admitted input and physical updates
through Hard's elimination at world tick 928. Uninstrumented control
rounds match the traced rounds' accepted input, deterministic measurements,
initial state and final inspection. Both profiles receive the same human
commands through that cutoff.

## Pursuit and missed movement

Hard's first bomb is placed at 226 and Standard's at 418. Hard moves
into column nine and oscillates near rows six and seven before the lairs
spawn at 780. Standard stays near column eleven during that period.
Mob 7 turns South into column nine at 822. Hard starts a certified
South movement, then repeatedly reverses toward the approaching mob.

| Worker basis | Hard y | Pursuer y | Separation | Ordinary hold | Alternative work |
| ---: | ---: | ---: | ---: | --- | ---: |
| 837 | 7,336 | 6,067 | 1,269 | North × 1 | 2,905 |
| 858 | 7,848 | 6,604 | 1,244 | North × 1 | 2,895 |
| 879 | 8,411 | 7,142 | 1,269 | North × 1 | 2,789 |
| 900 | 8,923 | 7,680 | 1,243 | North × 1 | 2,688 |

All four ordinary plans match a direct Hard74 replan, including the
plan, charged work and RNG draws. Each one issues a contact-certified
North pulse. For each basis, a twelve-update South pulse and its
stopped suffix also pass the native hazard and mob-contact certificates
within the remaining work allowance. The alternate endpoint is 614
units farther South than the observed starting position. This establishes
a missed bounded movement opportunity. A complete escape still requires
fresh graph, progress, rival and owner checks.

The repeated short North pulses and Stops reduce the gap to the mob.
Hard's last South pulse ends at 909, and it remains stationary until
elimination at 928, with Mob 7 only 629 units away. No overlapping flame
or raised spike is present. The observed strategic objective is Farm
until it switches to Attack at 879. The worker continues reversing during
the pursuit. The ordinary Hard74 junction-sightline preference handles
perpendicular turns; an exact reversal does not qualify.

## Native policy trials

Two experimental preferences add a visible, unfrozen pursuer on the
clear ray behind the actor as a trigger. The first chooses the next
forward junction. The second also tries a perpendicular junction when
the actor is within turn tolerance. Both use the existing graph egress
proof and work allowance. Neither changes any accepted input or physical
update on Map 23. The first adds 649 work units; the second adds 4,809.
The side-junction check at 858 spends 3,882 additional units and retains
the original North pulse without selecting a graph intent. The trace
does not identify the individual failed graph proof predicate.

A third trial permits a single local retreat toward an open forward
cell under exact reversal and pursuit geometry. It uses the existing
graph egress proof for progress, pits, rivals, contact and the stopped
suffix. The trial does not retain a graph waypoint. At 837 the first
119 accepted CPU operations match the control, then North × 1 changes
to South × 12. The second South × 12 pulse begins at 852. Hard reaches
y=9,176 before reversing and stops at y=9,023. The same mob eliminates
it at 928, two units from the control's final position.

| Arena | Board | Hard74 updates | Local retreat updates |
| ---: | --- | ---: | ---: |
| 11 | 15×13 | 943 | 942 |
| 23 | 15×13 | 748 | 748 |
| 31 | 13×11 | 2,780 | 2,780 |
| 67 | 13×11 | 979 | 979 |
| 41 | 11×9 | 749 | 749 |
| 53 | 11×9 | 703 | 703 |

All six Hard rounds end with the scripted player winning in both arms.
Bomb counts and tile transitions remain equal in every pair. Total Hard
planning work rises from 6,465,128 to 6,544,424 units (1.23%). Easy and
Standard reports match in all six pairs; shadow execution and replay
remain exact. Four experimental release selectors pass. The local
retreat changes the missed movement but gives no survival or combat
advantage. All three variants remain development fixtures. Further
work should look earlier at entering the shared lair corridor and
reaching a usable turn while sufficient clearance still exists.

## Reproduction

Run the native diagnostic using Rust 1.100.1.

```sh
cargo test --release --locked -p grenadiers-server --lib -- \
  live_solo_map23_matched_pursuit_trace --ignored --nocapture
```

The diagnostic limits capture to world ticks 181–928 and 160 worker jobs
per round. It does not alter runtime policy or replay rules. Local
evidence lives under `target/cpu-live-solo-map23/`.

For each trial, start from `c0bf204511f14804e3b3e444832796b23ea972d1`
in a separate source copy. Apply one of the
[straight-junction](fixtures/cpu-hard74-reversal-straight-junction.patch),
[side-junction](fixtures/cpu-hard74-reversal-junction-turn.patch), or
[local-retreat](fixtures/cpu-hard74-reversal-local-pulse.patch) fixtures
with `git apply --unidiff-zero`. The first two can use the pursuit
selector. The local-retreat fixture also permits the Hard trajectory to
diverge from the original captured episode and runs the six-arena screen.

```sh
cargo test --release --locked -p grenadiers-server --features cpu-experiments \
  --lib -- live_solo_map23_matched_pursuit_trace live_solo_comparison_full \
  --ignored --nocapture
```

| Evidence | SHA-256 |
| --- | --- |
| Pursuit, geometry and paid pulse checks, `paid-final.log` | `0ff9ecab1dcc91de6054f09703848e9c79010d9ac7dadfb04528fcbad2b84487` |
| Matched Solo and 72-case Hard74 comparison, `verified.log` | `d42ff4aa411c264dfbb84199aff3d3d50ca26f6831e434a704257c3c473c6108` |
| Straight-junction native trial, `reversal-junction.log` | `e837cae3bfbbc44c40abe9191e126e938bb9b58a72e4d3f88dd9f6f5b38fb363` |
| Side-junction native trial, `reversal-junction-turn.log` | `98e83aa1dd91e1085b89f6e465858153b80f672dd1d91ca7d3229833ff74946a` |
| Local-retreat native trial and six-arena screen, `local-pulse-trial.log` | `71119f1207b7b11841bea90ffec888910807f96db8d80d9b16623c4e841b16e1` |
| Paired results, `reversal-local-pulse-comparison.csv` | `5688c7343b0f0da38099a08400e7e9fd81a64a3394813cef18b5da83f72fdc3c` |
