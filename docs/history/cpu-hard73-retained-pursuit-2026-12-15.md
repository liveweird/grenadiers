# Retaining a pursuit waypoint after a settled Stop

The [controlled Map 41 trial](cpu-hard72-map41-after-exit-2026-12-15.md)
found an escape waypoint the bot could still use after a distant explosion
invalidated its previous movement certificate. The experimental policy
preserves the waypoint only after confirmed completion and Stop. It revokes
the old execution authority and checks the pursuer and waypoint against
the new public observation. A fresh proof can try a shorter movement
when the normal duration fails, within the existing work cap.

The automatic variant admits West at update 840 and reaches the north
turn at 900. On both Map 41 Bomb Retreat seed labels, Seat Two's alive
updates rise from 784 to 813 and tile transitions rise from 18 to 19.
Seat Three still wins at 896 running updates. The two changed pairs use
the same physical scenario.

The other 70 of 72 rounds retain exact accepted inputs, final simulation
and reports across the three board sizes. The candidate preserves all
winners. Aggregate work rises from 672,962,853 to 674,029,301 units
(+0.16%) and maximum decision work remains 65,536. The focal round's
work rises from 7,129,303 to 7,662,527 (+7.48%). Both controls and
candidates pass exact shadow and replay without failed, dropped or
outstanding worker jobs.

The integrated Hard73 runtime matches all 72 experimental tapes. Private
Replay46 binds Hard73 to the same arena, navigation and reward rules.
All 72 Hard72 comparison tapes also match the v1.3.84 release exactly.
The focused controller test confirms that only Hard73 can retain guidance
after a confirmed terminal Stop while revoking pulse and contact authority.

## Later north lane

A separate controlled trial starts from the longer Map 41 route. At
update 951 the bot is at `(7680,6684)`. The first open junction is
1,052 units north, beyond the normal first-lease reach plus turn tolerance
of 880 units. North holds of 12, 9, 6 and 3 updates all pass the normal
movement and contact proofs. The full departure check also requires
three more stopped updates when the endpoint stays in the entry tile.
The 12-update North attempt fails that additional check. The trial
admits no movement and reproduces the same accepted inputs and result.
Leave the extra margin in place.

Starting earlier at update 942 admits North12 through the full margin
and reaches `(7680,6556)` by 954. At the next basis, 957, all four
independent North holds of 12, 9, 6 and 3 updates fail the same margin.
Each reaches its ordinary pulse and contact proof while remaining in
the entry tile. A descending retry sequence also rejects every hold
within the shared 16,384-unit cap. Independent checks show that spending
work on a longer rejected hold does not explain the short-hold failures.
The earlier trial gains 18 alive updates over the controlled West840 arm.
Seat Two still dies in the entry lane and Seat Three wins both rounds.

To reproduce the earlier trial, use the v1.3.84 release tree and the
[controlled waypoint fixture](fixtures/cpu-hard72-map41-after-exit.patch),
then apply the [earlier North fixture](fixtures/cpu-hard72-map41-early-north.patch).
The [independent hold probe](fixtures/cpu-hard72-map41-north-hold-audit.patch)
adds the four separately charged checks. Run the same focused Map 41 test
through normal owner admission. [Map 41 reproduction command](cpu-hard72-map41-after-exit-2026-12-15.md#reproduction)

| Local evidence | SHA-256 |
| --- | --- |
| `cpu-hard72-retained-waypoint/paired-screen.log` | `02ac84076aae855a42bde05faa78e56e8a231507c9ed651629cc04cd79c9f968` |
| `cpu-hard72-map41-after-exit/native-map41-staged-north.log` | `dd0dead474f4ba40169be173272160550747b6475abd61831a4aba6704d9756a` |
| `cpu-hard72-map41-after-exit/native-map41-early-north.log` | `0b8fe799914dab44554d108ca95af419036e59e4a52449e4da7f9f38c98c676d` |
| `cpu-hard72-map41-after-exit/map41-b957-independent-holds.txt` | `c61a2a9dbd65e358aeeca36aea6c77bfdffff6505cc60ceb3bcfa06e01885eea` |

## Release verification

The v1.3.85 tag points to `321e01eb5e036d37114f15345f4ce59065e14766`.
Its Git tree matches the tested candidate `9250ef2ba926bbb2acff40989433f20645b063eb`.
The promoted local Linux arm64 image is `grenadiers-app:v1.3.85` with image ID
`sha256:cb4e2fdffd46ed7aa2472fdfba130de99d1b9241cc2f4ef328adc186e883a234`.
[GitHub source release](https://github.com/liveweird/grenadiers/releases/tag/v1.3.85)

- `scripts/gates.sh server-parallel` passed the 4,194,304 item configurations
  in 32 partitions per profile in debug, release and instrumented coverage.
  Line coverage was 93.07% against the 90% floor. The separate Linux job
  passed its debug and release unit tests and doctests. [Linux job](https://github.com/liveweird/grenadiers/actions/runs/49441282326/job/152191061520)
- The repository check passed. The web, static E2E, dependency audit and strict
  Kubernetes schema checks reuse verified v1.3.84 inputs. Cargo lockfile changes
  only update the two workspace package versions. The new image passed the
  configured Trivy gate with zero fixable HIGH or CRITICAL findings.
- Isolated Compose passed all 28 real browser scenarios. Isolated OrbStack
  Kubernetes passed both browser smokes. Both ran the same tested image and
  passed health, readiness and a WebSocket upgrade.
- The integrated Hard73 planner matched all 72 opt-in development tapes. The
  historical Hard72 planner also matched all 72 v1.3.84 tapes. Both comparisons
  include accepted inputs, final states and reports.
