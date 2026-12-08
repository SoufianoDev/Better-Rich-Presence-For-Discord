<div align="center">
  <img src="public/logo-256.png" alt="Better Rich Presence" width="112" height="112" />

  <h1>Better Rich Presence for Discord</h1>

  <p><strong>SoufianoDev fork</strong> — based on the original MIT project by <a href="https://github.com/Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord">João Camilo Mallmann</a>.</p>

  <p><strong>Automatic, ultra-lightweight Discord Rich Presence for Windows and Linux.</strong></p>

  <p><em>Open source, by coders, for coders: VS Code, language icons, and Claude Code, right on your Discord profile.</em></p>

  <p>
    <a href="https://github.com/SoufianoDev/Better-Rich-Presence-For-Discord/releases/latest">
      <img src="https://img.shields.io/github/v/release/SoufianoDev/Better-Rich-Presence-For-Discord?style=flat-square&label=Release&color=5865F2&labelColor=1E1F22&logo=github&logoColor=white" alt="Release" />
    </a>
    <a href="https://github.com/SoufianoDev/Better-Rich-Presence-For-Discord">
      <img src="https://img.shields.io/badge/Discord-Rich%20Presence-2B2D31?style=flat-square&labelColor=1E1F22&logo=discord&logoColor=5865F2" alt="Discord Rich Presence" />
    </a>
    <a href="https://github.com/SoufianoDev/Better-Rich-Presence-For-Discord/releases">
      <img src="https://img.shields.io/badge/OS-Windows%20%26%20Linux-2B2D31?style=flat-square&labelColor=1E1F22&logo=linux&logoColor=FCC624" alt="Windows and Linux" />
    </a>
    <a href="LICENSE">
      <img src="https://img.shields.io/badge/License-MIT-2B2D31?style=flat-square&labelColor=1E1F22&logo=opensourceinitiative&logoColor=3DA639" alt="MIT License" />
    </a>
    <a href="https://tauri.app/">
      <img src="https://img.shields.io/badge/Tauri-2-2B2D31?style=flat-square&labelColor=1E1F22&logo=tauri&logoColor=FFC131" alt="Tauri 2" />
    </a>
    <a href="https://www.rust-lang.org/">
      <img src="https://img.shields.io/badge/Rust-Native-2B2D31?style=flat-square&labelColor=1E1F22&logo=rust&logoColor=DEA584" alt="Rust" />
    </a>
    <a href="https://react.dev/">
      <img src="https://img.shields.io/badge/React-19-2B2D31?style=flat-square&labelColor=1E1F22&logo=react&logoColor=61DAFB" alt="React 19" />
    </a>
  </p>

  <p>
    <a href="https://github.com/SoufianoDev/Better-Rich-Presence-For-Discord/releases/latest">Download</a>
    ·
    <a href="https://better-discord-rich-presence.netlify.app/">Website</a>
    ·
    <a href="https://youtu.be/QW971RMKnO0">Trailer</a>
    ·
    <a href="#features">Features</a>
    ·
    <a href="#install">Install</a>
    ·
    <a href="#claude-code-integration">Claude Code</a>
    ·
    <a href="#linux-support">Linux Support</a>
    ·
    <a href="#guides">Guides</a>
    ·
    <a href="#faq">FAQ</a>
    ·
    <a href="#build-from-source">Build from Source</a>
    ·
    <a href="#contributing-and-open-source">Open Source</a>
  </p>

  <br />

  <a href="https://better-discord-rich-presence.netlify.app/">
    <img src="public/img/site.webp" alt="Better Rich Presence landing page: the easiest custom Discord Rich Presence, built with Rust and Tauri" width="760" />
  </a>

  <br />
  <br />

  <p>
    <img src="public/assets/icons/visualstudiocode.png" alt="VS Code" width="28" height="28" />&nbsp;&nbsp;
    <img src="public/assets/icons/claude.png" alt="Claude Code" width="28" height="28" />&nbsp;&nbsp;
    <img src="public/assets/icons/figma.png" alt="Figma" width="28" height="28" />&nbsp;&nbsp;
    <img src="public/assets/icons/blender.png" alt="Blender" width="28" height="28" />&nbsp;&nbsp;
    <img src="public/assets/icons/spotify.png" alt="Spotify" width="28" height="28" />&nbsp;&nbsp;
    <img src="public/assets/icons/firefox.png" alt="Firefox" width="28" height="28" />&nbsp;&nbsp;
    <img src="public/assets/icons/googlechrome.png" alt="Google Chrome" width="28" height="28" />&nbsp;&nbsp;
    <img src="public/assets/icons/obsidian.png" alt="Obsidian" width="28" height="28" />&nbsp;&nbsp;
    <img src="public/assets/icons/docker.png" alt="Docker" width="28" height="28" />&nbsp;&nbsp;
    <img src="public/assets/icons/discord.png" alt="Discord" width="28" height="28" />&nbsp;&nbsp;
    <img src="public/assets/icons/vlcmediaplayer.png" alt="VLC" width="28" height="28" />&nbsp;&nbsp;
    <img src="public/assets/icons/intellijidea.png" alt="IntelliJ IDEA" width="28" height="28" />&nbsp;&nbsp;
    <img src="public/assets/icons/adobephotoshop.png" alt="Adobe Photoshop" width="28" height="28" />&nbsp;&nbsp;
    <img src="public/assets/icons/youtube.png" alt="YouTube" width="28" height="28" />
    <br />
    <sub>280+ pre-configured apps · 390+ full-color icons</sub>
  </p>

  <a href="https://youtu.be/QW971RMKnO0">
    <img src="public/img/trailer.jpg" alt="Watch the Better Rich Presence trailer on YouTube: Discord's default status before, the Better Rich Presence card after" width="560" />
  </a>
  <br />
  <sub><a href="https://youtu.be/QW971RMKnO0">▶ Watch the official trailer (55 seconds)</a></sub>
</div>

---

**Better Rich Presence** (Better RPC) is a free, open-source Discord Rich Presence app for Windows and Linux. It detects the app you are using and shows it on your Discord profile automatically. 280+ apps work out of the box, code editors such as VS Code, Cursor, JetBrains IDEs, Neovim, and Zed get a programming-language icon, and Claude Code sessions show up live. It connects to Discord Desktop through local IPC and does not request a Discord account token or login. Official releases are configured with the fork's Application ID at build time. Users can instead choose an Application ID they own in Settings; that choice is saved in their local app settings. See [SECURITY.md](SECURITY.md) for the remaining release blockers.

## Features

| Feature | Description |
| --- | --- |
| **280+ Pre-Configured Apps & 390+ Icons** | Out-of-the-box catalog (`apps.json`) with full-color brand icons sourced from theSVG ([`docs/Icons.md`](docs/Icons.md)). |
| **Claude Code Integration** | Live coding status via local HTTP lifecycle hooks with one-click setup in Settings. |
| **Windows & Linux Support** | Native Win32 detection on Windows; X11, GNOME Wayland, Hyprland, Sway, and process-scan fallback on Linux. |
| **Browser Mode (In Development)** | An experimental mode that uses the companion extension to read the selected Discord Web tab and account context. Activity is still published through Discord Desktop RPC, so Discord Desktop must remain open and both clients must use the same account. The extension does not read tokens, cookies, messages, or browsing history. Real browser end-to-end testing is still required. |
| **Dynamic & Priority List Modes** | Follow the app in focus as you switch windows, or keep your highest-ranked app shown in Discord. Pick the mode at the top of the Apps tab; a tooltip explains each one. |
| **Anti-Flicker & Idle Detection** | Smooth debounced transitions and automatic idle status when you step away. |
| **In-App Updates** | Tells you when a new version is out and installs it, signature-checked, when you ask. Can be turned off in Settings. |
| **Lightweight Native Core** | Built with Rust, Tauri 2, React 19, and the React Compiler for minimal CPU and memory overhead. |

---

## Screenshots

What your friends see on your Discord profile:

| VS Code with a language icon | Live Claude Code session |
| --- | --- |
| <img src="public/img/app/card-vscode.webp" alt="Discord Rich Presence card showing VS Code with a Rust language icon and elapsed time" width="400" /> | <img src="public/img/app/card-claude.webp" alt="Discord Rich Presence card showing a live Claude Code session with the project name and current action" width="400" /> |

The app itself:

| Now | Apps | Settings |
| --- | --- | --- |
| <img src="public/img/app/now.webp" alt="Better Rich Presence Now tab previewing the Discord status card and the active Claude Code chat" width="250" /> | <img src="public/img/app/apps.webp" alt="Better Rich Presence Apps tab with the Dynamic and Priority List modes and a ranked list of apps" width="250" /> | <img src="public/img/app/settings.webp" alt="Better Rich Presence Settings tab with start on login and the one-click Claude Code hooks connection" width="250" /> |

---

## Install

1. **Download** the [latest release](https://github.com/SoufianoDev/Better-Rich-Presence-For-Discord/releases/latest).
   - **Windows:** get the `.exe` file and run it.
   - **Linux:** use a `.deb`, `.rpm`, or `.AppImage` package when the release includes one. Otherwise [build from source](#build-from-source).
2. **Keep the Discord desktop app running.** Better Rich Presence talks to it locally over Discord IPC.
3. **Open any supported app.** It appears on your Discord profile within moments. The **Now** tab previews exactly what your friends see.

To show an app that is not in the catalog, add its executable in the **Apps** tab.

### Browser Mode (In Development)

Browser Mode uses Discord Web to provide the selected tab and account context. The desktop application still publishes activity through Discord Desktop RPC; this is not a standalone Discord Web publisher.

Before using it:

1. Download the companion extension from its [GitHub Releases](https://github.com/SoufianoDev/Discord-Web-Rich-Presence-Extension/releases) page when a package is available. Until the first tagged release is published, use the latest successful [Verify workflow](https://github.com/SoufianoDev/Discord-Web-Rich-Presence-Extension/actions/workflows/verify.yml) run and download the Chromium or Firefox artifact. Follow the extension repository's browser-specific installation guide.
2. Open Discord Web and sign in to the account you want to use.
3. Open the extension popup, select the Discord Web tab, and choose **Use this account**.
4. In Better Rich Presence, select **Browser** in the mode selector. The first activation explains the experimental status and checks for a live extension connection.
5. Continue only after the desktop app confirms a live extension connection, a selected Discord Web tab, and a matching account in Discord Desktop.

Discord Desktop must remain running, and the Discord account signed in to the browser must match the desktop account. The extension relies on undocumented Discord Web internals and may stop working after Discord updates its web client.

Native Messaging registration is currently implemented on Windows and Linux. macOS is not supported yet; Firefox Snap/Flatpak may require Mozilla's Native Messaging portal or proxy.

Browser Mode remains **In Development** until the core workflow has passed real end-to-end tests on supported browsers and platforms. See the [manual verification checklist](docs/BrowserModeManualVerification.md) for the required browser and platform tests.

### Discord Application ID

Official releases are configured with the fork's Application ID at build time, so users do not need to create an application or enter an ID. The source repository does not contain the release ID.

Prefer to use an application you control? Turn on **Use my own Discord Application ID** in **Settings → Discord**, then paste the ID from your application's [General Information page in Discord Developer Portal](https://discord.com/developers/applications). Better RPC saves your choice in this installation's local settings and uses it instead of the ID configured for the build. Turning the option off switches back to the build's ID without deleting your saved custom ID. Local development builds may not have a configured ID, so entering your own may be required.

Discord classifies Application IDs as developer credentials. Keep an ID you own confidential and never commit it to source control; see [Discord's Developer Terms](https://support-dev.discord.com/hc/en-us/articles/8562894815383-Discord-Developer-Terms-of-Service). Better RPC only asks for the numeric Application ID, never a Bot Token, Client Secret, password, or Discord account token.

You can also override the saved value for a launch with the same environment variable on Linux and Windows:

```bash
# Linux
BETTER_RICH_PRESENCE_DISCORD_APPLICATION_ID=123456789012345678 ./better-rich-presence

# Windows PowerShell
$env:BETTER_RICH_PRESENCE_DISCORD_APPLICATION_ID = "123456789012345678"
& "C:\\path\\to\\better-rich-presence.exe"
```

The environment variable takes precedence over Settings and automatically selects custom-ID mode at startup. Restart the app after changing it.

---

## <img src="public/assets/icons/visualstudiocode.png" alt="VS Code" width="22" height="22" align="absmiddle" /> Supported Editors and Language Icons

For code editors, Better Rich Presence reads the open filename from the window title and shows the matching programming-language icon on your Discord status.

- **Editors and IDEs:** VS Code, Cursor, JetBrains IDEs (IntelliJ IDEA, PyCharm, WebStorm, CLion), Neovim, Zed, and Sublime Text.
- **Languages:** 90+ languages, plus special files such as `Cargo.toml` and `Dockerfile`.
- **No extension to install:** detection happens in the desktop app, so the editor needs no plugin.

---

## <img src="public/assets/icons/claude.png" alt="Claude Code" width="22" height="22" align="absmiddle" /> Claude Code Integration

Better Rich Presence integrates directly with Claude Code using native HTTP lifecycle hooks:

- **One-click setup:** Connect or disconnect directly from **Settings**, which non-destructively updates `~/.claude/settings.json` (or `$CLAUDE_CONFIG_DIR/settings.json`).
- **Local HTTP receiver:** Listens strictly on `127.0.0.1:47892` for hook events without blocking Claude Code.
- **Privacy-safe formatting:** Displays only the active action, filename, and project folder name—never full paths, shell arguments, or prompt text.

---

## <img src="public/assets/icons/linux.png" alt="Linux" width="22" height="22" align="absmiddle" /> Linux Support

| Environment | Detection & Idle Backend |
| --- | --- |
| **X11** | Active window hints (`_NET_ACTIVE_WINDOW`), idle via Mutter or `xprintidle`. |
| **GNOME Wayland** | *Focused Window D-Bus* (preferred) or *Window Calls* GNOME Shell extension; idle via Mutter `IdleMonitor`. |
| **Hyprland / Sway** | Native compositor IPC (`hyprctl` / `swaymsg`). |
| **Fallback** | Automatic process-scan mode matching enabled rules by priority when no focused-window backend is available. |

Linux builds also include a system tray menu to reopen or quit the app and XDG login autostart support (`--minimized`).

---

## Guides

Step-by-step guides on the [Better Rich Presence website](https://better-discord-rich-presence.netlify.app/guides/):

- [What Is Discord Rich Presence? How to Get It (Free)](https://better-discord-rich-presence.netlify.app/guides/what-is-discord-rich-presence/)
- [VS Code Discord Rich Presence with Language Icons](https://better-discord-rich-presence.netlify.app/guides/vscode-discord-rich-presence/)
- [Claude Code Discord Status: Show Your Live Session](https://better-discord-rich-presence.netlify.app/guides/claude-code-discord-status/)
- [Discord Rich Presence on Linux: X11, Wayland, Sway](https://better-discord-rich-presence.netlify.app/guides/discord-rich-presence-linux/)
- [Custom RPC for Discord: Rich Presence for Any App](https://better-discord-rich-presence.netlify.app/guides/custom-discord-rich-presence-any-app/)
- [JetBrains, Neovim, Zed, and Sublime Discord Presence](https://better-discord-rich-presence.netlify.app/guides/jetbrains-neovim-discord-presence/)
- [Lightweight Discord Rich Presence: Under 20 MB RAM](https://better-discord-rich-presence.netlify.app/guides/lightweight-discord-rich-presence/)

---

## FAQ

### What is Better Rich Presence?

A free, MIT-licensed desktop app that sets your Discord Rich Presence automatically. It watches the active window, matches it against a catalog of 280+ apps, and shows the app name, icon, and elapsed time on your Discord profile.

### Do I need a Discord Developer Portal application or a token?

No. Official releases are configured with the fork's Application ID, so no Developer Portal setup is needed. You can optionally use an ID you own instead; Better RPC saves it in your local app settings. Discord treats Application IDs as developer credentials, so keep your own ID confidential. No Bot Token, Client Secret, password, or Discord account login is requested.

### Does it work on both Windows and Linux?

Yes. Windows uses native Win32 window and idle APIs. Linux supports X11, GNOME Wayland, Hyprland, and Sway, with a process-scan fallback, a system tray menu, and XDG login autostart. See [Linux Support](#linux-support).

### How does it show VS Code and the language I am coding in?

It parses the open filename from the editor's window title and shows the matching language icon. This works for VS Code, Cursor, JetBrains IDEs, Neovim, Zed, and Sublime Text, with no editor extension. See [Supported Editors and Language Icons](#supported-editors-and-language-icons).

### Is the Claude Code integration private?

Yes. The hooks post only to `127.0.0.1:47892` on your own machine. Discord shows the current action, the filename, the project folder name, and (optionally) the chat title. Full paths, shell arguments, and prompt text are never shown. See [Claude Code Integration](#claude-code-integration).

### How do updates work?

The app reads the latest GitHub release shortly after it starts and once a day. The request carries no user data, and you can turn it off in **Settings → Updates**. When a newer version exists, it shows **Update now**; nothing is installed until you choose it, and only packages signed by the project are accepted. Version 1.0.0 has no update check, so install a newer version by hand once. See [docs/Releasing.md](docs/Releasing.md).

### How much RAM and CPU does it use?

The background core is written in Rust with Tauri 2 instead of Electron. It typically runs under 20 MB of RAM and under 0.2% CPU when idle.

### Can I add an app that is not in the catalog?

Yes. Add any executable in the **Apps** tab for yourself, or open a pull request with one entry in [`apps.json`](apps.json) so everyone gets it. See [CONTRIBUTING.md](CONTRIBUTING.md#add-an-app-to-appsjson).

---

## Build from Source

### Prerequisites

- [Bun](https://bun.sh/) (or Node.js 18+)
- [Rust](https://www.rust-lang.org/tools/install)
- **Windows:** [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) with **Desktop development with C++**
- **Linux:** Tauri v2 system libraries (`libwebkit2gtk-4.1-dev`, `libayatana-appindicator3-dev`, etc., per the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/))

### Development

```bash
git clone https://github.com/SoufianoDev/Better-Rich-Presence-For-Discord.git
cd Better-Rich-Presence-For-Discord
bun install
bun run tauri dev
```

### Production Build

<img src="public/assets/icons/windows.png" alt="Windows" width="16" height="16" align="absmiddle" /> **Windows** (outputs NSIS installer to `src-tauri/target/release/bundle/nsis/`):

```bash
bun run tauri build
```

<img src="public/assets/icons/linux.png" alt="Linux" width="16" height="16" align="absmiddle" /> **Linux** (outputs `.deb`, `.rpm`, and `.AppImage` via [`src-tauri/tauri.linux.conf.json`](src-tauri/tauri.linux.conf.json)):

```bash
bun run tauri build --config src-tauri/tauri.linux.conf.json
```

---

## Contributing and Open Source

Better Rich Presence is open source under the [MIT License](LICENSE), built by coders, for coders, and open to contributions from the community. You can:

- **Add an app:** one entry in [`apps.json`](apps.json) lets the app detect it.
- **Add an icon:** add the logo to [`scripts/icon-sources.json`](scripts/icon-sources.json) and run `npm run assets:generate` ([docs/Icons.md](docs/Icons.md)).
- **Fix a bug or improve detection** on Windows and Linux.
- **Propose or build a feature.** Bigger changes are planned with [OpenSpec](openspec/) first.

Start with [CONTRIBUTING.md](CONTRIBUTING.md) for the build steps, the checklist for each kind of contribution, and the architecture rules. Issues and pull requests are welcome.

---

## Documentation

- [docs/DESIGN.md](docs/DESIGN.md) — Visual design system tokens and Neo-Brutalist Arcade UI guidelines.
- [docs/Icons.md](docs/Icons.md) — Single-source icon architecture and `thesvg` generation pipeline.
- [docs/SettingRichPresence.md](docs/SettingRichPresence.md) — Discord Rich Presence setup and configuration reference.
- [docs/Releasing.md](docs/Releasing.md) — Signing key, release workflow, and how in-app updates work.
- [CONTRIBUTING.md](CONTRIBUTING.md) — How to build, add an app or icon, and use the OpenSpec workflow.
- [LICENSE](LICENSE) — MIT License.

---

<div align="center">
  <sub>
    Built with Rust, Tauri, and React.
    <a href="https://better-discord-rich-presence.netlify.app/">Website</a>
    ·
    <a href="https://better-discord-rich-presence.netlify.app/guides/">Guides</a>
    ·
    <a href="https://github.com/SoufianoDev/Better-Rich-Presence-For-Discord/releases/latest">Download</a>
  </sub>
</div>
