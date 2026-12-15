# Hard72 stopped-corridor escapes

Hard72 retains the Hard71 pursuit detour and adds a response for a stopped
bot whose public observation shows a mob approaching an open intersection
one turn behind it. The bot can try the next forward junction and then
continue sideways toward another junction. Both rays to the mob, the
reachable waypoint and every movement lease are checked against the
current observation and the existing owner admission rules. Renewals
require actual progress and a fresh proof. A departure that still ends
inside the original tile requires the extra stopped-publication margin
used by the previous graph detour.

The [development experiments](cpu-hard71-stopped-corridor-2026-12-15.md)
compared the one-turn rule with released Hard71 over 72 paired rounds
across all three board sizes. Seventy pairs preserve the ordered inputs,
final simulation and reports. The other two are the same Map 41 Bomb
Retreat scenario with CPU seed labels 71 and 91. Each changes the first
input at update 795 from Stop to South, then takes the West exit. The
round grows from 696 to 896 running updates. Seat Three wins both arms.
No pair changes the winner or per-seat elimination counts. Both sides
retain exact shadow and replay, with no failed, dropped or outstanding
worker jobs.

| Board size | Exact pairs | Hard71 logical work | One-turn logical work |
| --- | ---: | ---: | ---: |
| 15×13 | 46 of 48 | 495,186,714 | 499,912,087 |
| 13×11 and 11×9 | 24 of 24 | 172,624,032 | 173,050,766 |
| All | 70 of 72 | 667,810,746 | 672,962,853 |

Aggregate work increases 0.77%. The maximum decision cost remains
65,536. The live policy retains the same public observations and input
protocol as Hard71. Private Replay45 binds Hard72 to the existing
generator, navigation, reward and contact rules. Replay44 retains the
released Hard71 behavior. Easy68 and Standard62 keep their profiles.

The production Hard72 runtime matched all 72 opt-in experimental tapes
exactly, including the ordered inputs, final simulation and round
reports. The focused release tests also exercise the Map 41 exit, both
unchanged controls and Replay44/45 compatibility.
