# Releases are intentionally blocked

Do not publish a `v*` tag or distribute binaries from this fork until every item below is resolved.

- **Discord policy:** obtain a clear answer for the fork's Rich Presence use case and Application ID flow. The upstream maintainer has not answered [Issue #5](https://github.com/Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord/issues/5). Never bundle the upstream Application ID or use another developer's ID.
- **Updater trust:** replace the inherited updater public key with a key controlled by this fork, configure the matching private key only as a GitHub Actions secret, and verify a signed update end to end.
- **Local hook integrity:** add per-install authentication to the Claude Code localhost hook or disable that integration in release builds. The current Origin and JSON checks mitigate browser CSRF but do not authenticate local processes.

The release workflow fails while this file exists. Remove it only after the blockers are closed and the security review is updated.
