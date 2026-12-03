# Complete classic match acceptance

## Scenario: two browsers finish a drawn round, first-to-three match, and consensual rematch

Run separately against the release image with the read-only arena-v7-matches operator seed
fixture. The fixture is generated through the public generator7 profile with Classic settings.
Setup is explicit and missing acknowledgement fails. Two actual browser contexts create/join
and ready through the UI. Native keyboard movement follows the generated open corridor to an
unoccupied cell beside the stationary opponent; one shared bomb gives a real
mutual-elimination draw without overlapping the actors. Three subsequent ordinary round losses
award the opponent a first-to-three match. Both clients agree on scores and completed records,
automatic countdowns, spawn parity, and fresh base world/upgrades.

The final hold gates rematch. One player votes and withdraws, then both consent. The same
two sockets return to occupied/unready Waiting with zero scores/count and no old world;
readying again starts actual round one and resets bomb action IDs without replacing transport.
During a live round, the compact Restart and Exit actions open native confirmations with Cancel
focused; Escape dismisses them without sending leave. At match end, Play again and Return to
main menu are fully inside the desktop and 320-pixel viewports beside the authoritative result
without opening or scrolling the match drawer.
Screenshots and Axe cover the actual desktop and 320-pixel match result. Rendered text ranges for
all eight HUD labels stay visible inside their own cells without overlapping, using four columns
on the English desktop and two columns on the Polish 320-pixel view.

## Scenario: active lifecycle confirmations restart into zero scores with preserved custom rules

Desktop and 320-pixel clients enter a live generated match with a nondefault two-win target.
Restart and Exit open native confirmations with safe Cancel focus and remove the courtyard from
keyboard input. Escape sends no leave command. Confirmed Restart waits for acknowledged leave,
creates a new invitation, restores the same roster, board, environment, and complete rules, and
lands unready in Waiting with no completed round and every score at zero. The remaining player
sees the old room's forfeit result and returns to the main menu, then joins and readies in the
fresh room. A confirmed active Exit finally returns the restarting player to room creation.

## Scenario: Polish cold load succeeds and missing locale assets fall back to identified English

A cold browser with stored Polish preference loads the external Polish app and game dictionaries
before presenting Polish controls. A second cold browser aborts both locale assets; it remains
usable in English, identifies the document and selector as English, and emits no broken mixed-
language state.
