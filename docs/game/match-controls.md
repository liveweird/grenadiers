# Match controls

## During a match

**Exit match** leaves the current room and returns to the main menu. **Restart match** creates
a fresh room with the same controller roster, board, environment and gameplay settings. Scores
and round history reset; other human players must join the new invitation code. Both actions
require confirmation during countdown, play and round-result holds. Cancel or Escape keeps the
match; opening a confirmation releases held movement and disables gameplay input. Other players
continue playing while it is open.

Restart waits for the server's leave acknowledgement before creating the room. Saved rules are
restored through the ordinary settings command, and Ready remains blocked until authoritative
settings match. The new room starts unready, allowing review before starting. Reconnect during
restoration compares/retries against the admitted room; a restoration error is visible and
requires reviewing settings. A failed operation cannot leak saved rules into a later admission.

## After a match

The result panel exposes **Play again** and **Return to main menu** directly. Play again remains
visible but disabled during the authoritative result hold or while required participants are
unavailable; its explanation describes the restriction. Rematches reuse the existing room and
require the normal eligible-human consent. CPU seats participate automatically. Accepted rematch
consensus returns to Waiting with zero scores; choose Ready to begin.

Returning to the main menu leaves only your seat. It does not reset another human's session or
force their rematch consent. Waiting rooms retain the ordinary Leave room action.

## Language and delivery

English is available immediately. Polish dictionaries are hashed static assets, loaded with a
three-second request deadline and checked against the English dictionary shape. Failed HTTP,
JSON, shape or network loads retain usable English with the correct document language. Successful
cold Polish preferences and later switches apply without reconnecting the game; the latest
language choice wins when a request finishes late.

These controls use the existing gameplay21 commands; there is no reset wire command or new key
binding. See [reconnect](reconnect-browser.md) and [match lifecycle](match-lifecycle.md).

Implementation and browser acceptance: [dated release record](../history/match-controls-2026-12-04.md).
