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
Screenshots and Axe cover the actual desktop and 320-pixel match result. Rendered text ranges for
all eight HUD labels stay visible inside their own cells without overlapping, using four columns
on the English desktop and two columns on the Polish 320-pixel view.
