## 1. Frontend controls

- [x] 1.1 Add a fixed-position mechanical press style with stationary hover, inset active feedback, disabled states, visible focus, and reduced-motion support
- [x] 1.2 Apply the anchored style to minimize, maximize/restore, and close controls without changing Tauri actions or drag-region behavior; preserve existing SVG transforms through inner wrappers
- [x] 1.3 Apply the anchored style to Check now / Update now and Open guide without changing their actions or disabled state
- [x] 1.4 Replace browser-native numeric spinners with accessible in-field increment/decrement buttons, preserving editable drafts and enforcing min/max for direct input and keyboard stepping

## 2. Design documentation

- [x] 2.1 Document when to use the anchored press variant while retaining the standard translating press effect for unrelated controls

## 3. Verification

- [x] 3.1 Run `bun run compiler:check` and confirm no new React Compiler bailout (Linux and Windows CI)
- [x] 3.2 Run `bun run build` (Linux and Windows CI)
- [ ] 3.3 Verify the title-bar, Check now / Update now, and Open guide controls on hover and press in the running Tauri app; confirm their outer boxes do not move
- [ ] 3.4 Verify numeric steppers increment/decrement, disable at bounds, preserve direct editing, clamp out-of-range input, and constrain keyboard Up/Down
- [x] 3.5 Run the complete frontend unit-test suite with `bun run test` (Linux and Windows CI)
- [x] 3.6 Test adaptive numeric display sizing against one-, two-, and four-digit bounds, including negative ranges
- [x] 3.7 Confirm the Verify workflow runs on pushes to `dev`
- [ ] 3.8 Verify the numeric control layout and mechanical press states in the target Ubuntu desktop session
- [ ] 3.9 Confirm the Linux AppImage workflow builds the current `dev` commit and uploads its artifact

## 4. Documentation

- [x] 4.1 Update `.agents/AGENTS.md` with the active CI branch filters and aggregate frontend test command
- [x] 4.2 Add the numeric Settings control layout and interaction constraints to the project agent guidance
