## 1. Frontend controls

- [ ] 1.1 Add a fixed-position mechanical press style with stationary hover, inset active feedback, disabled states, visible focus, and reduced-motion support
- [ ] 1.2 Apply the anchored style to minimize, maximize/restore, and close controls without changing Tauri actions or drag-region behavior
- [ ] 1.3 Apply the anchored style to Check now / Update now and Open guide without changing their actions or disabled state
- [ ] 1.4 Replace browser-native numeric spinners with accessible in-field increment/decrement buttons, preserving typing, keyboard stepping, and min/max bounds

## 2. Design documentation

- [ ] 2.1 Document when to use the anchored press variant while retaining the standard translating press effect for unrelated controls

## 3. Verification

- [ ] 3.1 Run `bun run compiler:check` and confirm no new React Compiler bailout
- [ ] 3.2 Run `bun run build`
- [ ] 3.3 Verify the title-bar, Check now / Update now, and Open guide controls on hover and press in the running Tauri app; confirm their outer boxes do not move
- [ ] 3.4 Verify numeric steppers increment/decrement, disable at bounds, preserve direct editing and respond to keyboard Up/Down

## 4. Documentation

- [ ] 4.1 Update `.agents/AGENTS.md` if conventions, workflows, or reference docs changed (mark N/A otherwise) — N/A: no agent convention or workflow changed; the new control guidance is documented in `docs/DESIGN.md`
