## Context

The application uses two related press patterns. The shared `.neo-press` and `.neo-btn` classes intentionally translate some controls during hover and active states. That effect remains useful for larger actions, but it makes small title-bar controls and compact Settings actions appear to jump when the pointer enters them.

Settings number inputs currently use native `type="number"` spinners, leaving their appearance to the webview/browser.

## Decisions

### 1. Add a separate anchored press variant

Keep `.neo-press` and `.neo-btn` unchanged so unrelated controls retain their current visual language. Introduce `.neo-press-fixed` for controls that must remain at their exact layout position.

- Rest: retain a hard offset shadow.
- Hover: keep the element and shadow in place; use a subtle brightness change as feedback.
- Active: remove the outer offset shadow, use an inset edge to suggest compression, and move only the direct icon or explicit label wrapper down by one pixel.
- Disabled: restore the resting shadow, suppress hover/press feedback, and show a not-allowed cursor.
- Focus: preserve the global visible keyboard-focus outline.
- Reduced motion: disable the transitions without changing the control geometry.

Apply this variant only to the three title-bar buttons, the Check now / Update now action, and Open guide.

### 2. Replace native number spinners with bounded in-field controls

Keep each field as a native `input type="number"` and hide only the browser's painted spinner affordance. Add two compact chevron buttons inside the existing field width.

Keep a local string draft while the user types so empty and partially entered values are not replaced after every keystroke. Commit the draft on blur, clamp the committed value to `min` / `max`, and restore the current value if the draft is empty or invalid. Route Up/Down through the same bounded stepping logic so keyboard interaction cannot move beyond either bound. The chevron buttons use `type="button"`, expose action-specific accessible labels, disable at the configured bounds, and step from the current draft.

### 3. Keep the existing design system local

Use the existing theme tokens, black borders, hard shadows, and compact geometry. Do not change global press classes or introduce a new palette, dependency, or layout dimension.

## Risks / Trade-offs

- The custom stepper adds pointer controls while preserving native keyboard stepping; both interaction paths must be checked at min/max.
- The new anchored variant intentionally differs from the translating arcade interaction, so its use must stay limited to controls identified in this change.
