# Developer support reminder manual verification

The automated Verify workflow covers the frontend build, React Compiler checks, and Rust settings tests. It does not run a desktop Discord session or interact with the reminder UI.

Run these checks in a desktop build using a fresh settings store or a test profile whose support counters can be reset safely.

## Session counting

- [ ] No reminder is shown before three successful Discord sessions.
- [ ] A session is counted when sharing is enabled and the Discord RPC connection flag is true, including when presence state is Paused by Game or Updating.
- [ ] Starting the app with sharing disabled does not count an already-connected Discord RPC session.
- [ ] Enabling sharing while Discord is already connected counts that eligible session once.
- [ ] Repeated settings updates while the same connection remains active do not increment the count again.
- [ ] Disconnecting and reconnecting during one app process does not count more than one successful session for that process.
- [ ] After restarting the app, the next successful eligible session increments the persisted count once.
- [ ] A failed settings write is logged and does not cause an automatic retry loop or duplicate count.

## Reminder behavior

- [ ] The reminder appears after the third successful eligible session, in the Now view only.
- [ ] The reminder is non-modal; the user can continue using the rest of the app.
- [ ] Maybe later hides the reminder and persists a 30-day snooze across app restarts.
- [ ] After the snooze expires, the reminder becomes eligible to appear again.
- [ ] Don't show again permanently dismisses the reminder across app restarts.
- [ ] The reminder does not appear while sharing is disabled.
- [ ] The reminder does not reappear after a successful permanent dismissal.

## Developer credits

- [ ] Settings shows João as the original creator and maintainer.
- [ ] Settings shows SoufianoDev as a contributor and Browser Mode developer.
- [ ] The repository/profile links open the intended public GitHub pages.
- [ ] No GitHub sign-in, account verification, star detection, analytics, or tracking is introduced.
