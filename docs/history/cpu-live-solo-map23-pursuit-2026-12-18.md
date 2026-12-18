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

## Reproduction

Run the native diagnostic using Rust 1.100.1.

```sh
cargo test --release --locked -p grenadiers-server --lib -- \
  live_solo_map23_matched_pursuit_trace --ignored --nocapture
```

The diagnostic limits capture to world ticks 181–928 and 160 worker jobs
per round. It does not alter runtime policy or replay rules. Local
evidence lives under `target/cpu-live-solo-map23/`.

| Evidence | SHA-256 |
| --- | --- |
| Pursuit, geometry and paid pulse checks, `paid-final.log` | `0ff9ecab1dcc91de6054f09703848e9c79010d9ac7dadfb04528fcbad2b84487` |
| Matched Solo and 72-case Hard74 comparison, `verified.log` | `d42ff4aa411c264dfbb84199aff3d3d50ca26f6831e434a704257c3c473c6108` |
