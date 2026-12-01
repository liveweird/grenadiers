# Professional interface polish

## Scenario: lobby and settings preserve keyboard focus and dark-theme accessibility

Real Chromium audits the English lobby and its open custom-match settings dialog against the
WCAG 2 A/AA axe rules, including color contrast. The settings trigger opens from the keyboard,
the dialog places focus on its close control, Escape dismisses it, and focus returns to the
trigger.

## Scenario: lobby and settings actions remain unclipped at supported viewports

At 1440×900, 1024×768, 390×844, and 320×568, every visible lobby action can be scrolled fully
into view without horizontal document overflow. The same check covers every visible control in
the custom-match settings dialog, including clipping by scroll containers, before Escape closes
the dialog. At 320 pixels, the CPU controls retain their accessible **Solo match** group name.

## Scenario: lobby actions remain reachable at 200 percent text size

At a 390×844 viewport with the document root text size doubled, all visible lobby actions and
custom-match settings controls remain fully reachable without horizontal document overflow.

## Scenario: Enter submits a valid join code while incomplete codes stay disabled

Two real browser contexts load the lobby. One creates a room; the other confirms an incomplete
invitation keeps **Join room** disabled, enters the valid invitation, and submits the form with
Enter. The joined client then renders the matching invitation code from the authoritative room.
After resizing to 320×568, its named player roster remains reachable and identifies both players.
