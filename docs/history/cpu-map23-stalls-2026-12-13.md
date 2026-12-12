# Map-23 retained escape stalls

Two ordinary development matches on map 23 put Search in seat One against
Standard62 and Hard70. Both use simulation seed 101, Search seed 47 and
reference seed 31. The combined displacement and rival-stop plant guards are
active throughout. Both matches reach the 10,800-update timeout.

| Opponent | Directional and stationary | Witnessed stationary waits | Unknown stationary | Physical fingerprint |
| --- | ---: | ---: | ---: | --- |
| Standard62 | 912 (8.44%) | 857 | 1,570 | `e4c1d16a93b46fb9` |
| Hard70 | 859 (7.95%) | 369 | 1,494 | `f4d06c3492751e1b` |

Every directional stationary update traces to an accepted retained escape
command while Search sees a bomb or flame. At ticks 232–255, an own-plant
continuation still commands South on its turning leg after reaching the same
obstruction in both matches. At tick 256 an admitted Stop starts a witnessed
wait. The remaining stalls are 835 and 888 root-leg updates respectively
for Hard70 and Standard62, mostly in two-update spans. The unknown stationary
category does not establish avoidable stalls.

## Repeated movement inside the frontier tile

At tick 787 the rival places bomb 6 at column 12, row 11. Search is in
column 1, row 3, with destructible blocks immediately east and south. From
physical tick 796 through 984 its start and end positions, effective movement
receipts and wait classes repeat on a 24-update period in both games. Search
stays inside the same tile, places no bomb and collects no item in that window.
This cycle includes physical movement and therefore extends beyond the
stationary counts above.

| Observation tick | Position in fixed-point units | Search decision |
| --- | --- | --- |
| 795 | `(1728, 3584)` | East renewal refused after reaching the block |
| 798 | `(1728, 3584)` | Observed recovery chooses South and anchors to bomb 6 |
| 807 | `(1536, 3776)` | South renewal refused after reaching the block |
| 810 | `(1536, 3776)` | Observed recovery chooses East with the same anchor |
| 819 | `(1728, 3584)` | East renewal refused again |

Each sampled refusal spends 618 charged work units and returns
`NoCompletedCandidate`, followed by the accepted lease Stop. The next fresh
recovery still targets the frontier at column 1, row 3. This establishes the
native refusal and restart cycle. It does not establish which alternative
root would complete a useful action through the same hazard forecast.

## Reproduction

Materialize the archived source from the
[rival-stop experiment](cpu-map41-rival-stop-2026-12-12.md#verification-and-reproduction)
and apply the [map-23 observer delta](fixtures/retained-search-map23-stalls.patch).
The delta reproduced five changed or added files and left 2,809 files
unchanged. Build the release server library tests with Rust 1.99.1 and
`cpu-experiments` under the
[offline build convention](cpu-earlier-movement-2026-12-06.md#reproduction).
Run the test below with `--exact --ignored --nocapture --test-threads=1`.

```text
game::rooms::roster_owner::cpu_challenger::league::map23_stall_tests::selected_map_23_seat_one_stall_diagnostic
```

The native observer captures 10,800 physical steps and wait classifications,
3,600 commands, accepted focal movement and bomb inputs, and a bounded
hazard tail per matchup. The two full reports match the saved development
reports after excluding the diagnostic tail and four elapsed-time fields.
Both pass exact shadow and Replay43. The two prior map-41 tests reproduce all
16 saved records outside elapsed-time fields, and all 12 wait-metric tests pass.

Local evidence is in `target/cpu-map23-stall/`.

| Evidence | SHA-256 |
| --- | --- |
| Frozen scope | `79908470eaea8535eb8e60095b8eb4cdfa9b1b8f27a6275b4c1c28cd05500563` |
| Observer executable | `e3f3a23e778c8e7fa384524195c35c76276b024476b56f4f2f798b09df407d60` |
| Source proof | `e6dcae71a5bd9ae65b5f34fac1500ac9f824f7cebb57f5ea9a37a52135482d39` |
| Native log | `d172c6e998199d09f70536d5810597325091401ef02132a24111a327bcb028a9` |
| Stationary assessment | `6d2eefc303477a6de2e08184dc5b6413aaf2f486419afcdb9e2db6e10270dea8` |
| Exact cycle assessment | `0f06892be6e8874b3cdb86713094764689f1a29e50a9e0df70c7f6a4d4e11efd` |
