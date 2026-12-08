## Why

The shared press animation moves some compact controls away from their visual anchor on hover and press. This is especially noticeable in the title bar and the Settings actions, where the controls should remain aligned with the surrounding interface.

The numeric fields in Settings also expose browser-native spinner controls, which do not match the application's Neo-Brutalist styling.

## What Changes

- Add a fixed-position mechanical press treatment for the title-bar controls, the update-check action, and the first-run guide action.
- Keep hover feedback visible without translating the button or changing its layout position.
- On press, collapse the hard shadow inward and move only the icon or label slightly, preserving the button's anchor.
- Replace browser-native number-input spinners with integrated increment/decrement controls that respect each field's minimum and maximum.
- Separate the numeric display from the stepper rail with a visible boundary; center the value and size its region according to the largest permitted value.
- Give the stepper rail a distinct theme-aware color and divide it into two equal stacked buttons with stationary hover and inner-only mechanical press feedback.
- Keep the existing `.neo-press` and `.neo-btn` behavior unchanged for unrelated controls.

## Capabilities

### Modified Capabilities
- `main-window`: define anchored hover/press behavior for the title-bar and Settings utility actions, and custom bounded numeric controls.

## Impact

- Frontend styles: `src/globals.css`.
- Window controls: `src/App.tsx`.
- Settings number fields and utility actions: `src/pages/Settings.tsx`.
- Design-system documentation: `docs/DESIGN.md`.
- No backend, persistence, Tauri command, or dependency changes.
