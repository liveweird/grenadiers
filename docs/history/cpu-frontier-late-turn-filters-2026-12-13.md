# Narrower later-turn filters across the development league

Two laboratory modes restrict [later-turn plants](cpu-frontier-late-turn-development-2026-12-13.md)
to at least two marginal block destructions in every evaluated branch and
committed progress at least as good as the original move. The residence
mode also requires the same own cell in 60 consecutive three-update
observations. Its tracker uses the existing history budget, resets on an
identity, cell or cadence change and withholds the optional plant if a
valid sample is unavailable.

| Policy | Wins | Draws | Losses | Score out of 96 |
| --- | ---: | ---: | ---: | ---: |
| Retained Search v1.3.55 | 10 | 84 | 2 | 52 |
| Side-exit control | 16 | 80 | 0 | 56 |
| Demolition and progress filter | 20 | 76 | 0 | 58 |
| Filter with observed tile residence | 20 | 74 | 2 | 57 |

Both modes reproduce the later-turn wins at map 17 seat Two against
Standard62 and map 31 seat One against Hard70. Both still convert the
map-17 seat-Two Hard70 win to a timeout. The residence gate admits the
same plant at tick 418 in the two [identical map-17 input histories](cpu-frontier-late-turn-development-2026-12-13.md#identical-fair-inputs-before-the-map-17-choice).

The simpler filter preserves survival in the map-31 Reactive case and
keeps the map-43 Hard70 and Standard62 wins lost by the wider rule. Its
map-41 seat-Two Reactive match still ends in mutual elimination. The
residence mode preserves survival in that map-41 match and introduces a
loss on map 23 against Reactive. Each of these changes repeats under both
simulation labels. Aggregate non-exempt stationary time falls from 2.38%
to 1.66% and 1.67%, respectively. Eight case labels regress by more than
20% under the simpler filter and 14 under the residence filter.

The simpler filter gains 6.25 percentage points over retained Search,
with a map-clustered 95% interval of 0.00 to 13.54 points. The residence
mode gains 5.21 points, with an interval of −2.08 to 11.46. Both intervals
include zero. The survival regressions also block promotion.

## Planning work

The simpler filter generates 13,730 programs, selects 82 and charges
118,015,144 additional planning units. The residence mode generates
13,116, selects 80 and charges 112,112,904 additional planning units
plus 322,282 history units. Its eligibility counter includes attempts
that reach the residence gate and fail it. A rejected choice can leave
Search in the same posture for a later evaluation. Each mode's 36 reports
with zero selections reproduce the control beyond measured additional
work and elapsed fields.

## Reproduction

Materialize the archive through the [wider late-turn screen](cpu-frontier-late-turn-development-2026-12-13.md#reproduction)
and apply the [filter delta](fixtures/retained-search-frontier-late-turn-filter.patch).
The delta reproduces seven changes or additions and 2,824 unchanged files.
Use the same offline release server build and run each ignored test ending
in `frontier_late_turn_filter_tests::selected_late_filter_<arm>_map_<seed>`
with `--exact --ignored --nocapture --test-threads=1`. Arms are `structural`
and `dwell`. Seeds are 11, 17, 23, 29, 31, 37, 41 and 43.
All 192 replays pass exact shadow, Replay43, ordinary input and queue
drainage. The original two-case later-turn regression passes in this
build. Local evidence is in `target/cpu-frontier-late-turn-filter/`.

| Evidence | SHA-256 |
| --- | --- |
| Frozen comparison scope | `c970ee4c88441b61a11003f6021bf804be8c3bcd78077c61aa0e59ad68e54b98` |
| Server executable | `6adf367e8015c5d792aae065b7416a8e7c9b22027015826a9cbeb2b3e53797b9` |
| Source proof | `9f889a76ba7613ae1c7ca4f3a02b4c013c2e95dd69dd640be337f869b40fede0` |
| Demolition and progress reports | `f206d38a7ffad7ed59eab05f9f9bea0b770f2841d272de4ec285dffac79ea70b` |
| Residence reports | `576e52242970b1dbd505843e6cbaa1a845ac13b624fcbb3ec5b136f81dc050df` |
| Assessment | `525739c1f07769d5140e1c476bae5a502f824ab901c123548cac1e5c4010d15d` |
