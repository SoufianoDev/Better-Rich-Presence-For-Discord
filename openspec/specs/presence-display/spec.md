# presence-display Specification

## Purpose
Defines what the Discord activity contains for each presence source (text layout, status text, images, activity name) and how the in-app Status Preview mirrors what Discord shows, so users see the same presence in both places.
## Requirements
### Requirement: Activity name comes from the Discord application
The system SHALL NOT send an activity name override. The bold title of the activity is the registered name of the Discord application whose client ID is in use. Every presence SHALL carry that name as its `activity_name`.

#### Scenario: Catalog app on the shared client
- **WHEN** a presence is published for any app that uses the shared default client ID
- **THEN** the activity payload has no `name` field
- **AND** the presence's `activity_name` is `Better Rich Presence`

#### Scenario: App with its own Discord application
- **WHEN** a presence is published with a client ID other than the default and Discord's application lookup returns a name
- **THEN** the presence's `activity_name` is that returned name

### Requirement: App-first text layout for generated presences
For presences the system generates (catalog apps, apps not in the catalog, IDE windows, and Claude Code live sessions), `details` SHALL be the app name (optionally paired with workspace/project) and `state` SHALL describe the activity.

#### Scenario: Browser with a page title
- **WHEN** the foreground app is the catalog app `Firefox` with window title `GitHub - Mozilla Firefox`
- **THEN** `details` is `Firefox` and `state` is `Browsing GitHub`

#### Scenario: App without a useful window title
- **WHEN** the foreground app is a catalog productivity app whose window title is empty or equals the app name
- **THEN** `details` is the app name and `state` is the category's generic activity (for example `Working`)

#### Scenario: App not in the catalog
- **WHEN** the foreground process `my-tool` is not in the catalog, matches no rule, and has window title `Report Q3`
- **THEN** `details` is `my-tool` and `state` is `Report Q3`
- **AND** when the window title is empty, `state` is `Active`

#### Scenario: IDE window
- **WHEN** the foreground window title is `main.rs - my-project - Visual Studio Code` and no rule matches
- **THEN** `details` is `Visual Studio Code · my-project` and `state` is `Editing main.rs (Rust)`

#### Scenario: Claude Code live session
- **WHEN** a Claude Code session is active in project `my-project` editing `main.rs` with chat title `Fix bug`, model `Claude Opus 4.6`, and branch `main`
- **THEN** `details` is `Claude Code · my-project`, `state` is `Editing main.rs · Fix bug`, `large_text` is `Claude Opus 4.6 · main`, and `large_image` resolves to the `claude_code` catalog icon URL (`claude.png`)

### Requirement: Rule presences keep the user's text
For a matching enabled rule, `details` and `state` SHALL be the rule's templates with `{file}` and `{title}` filled in. On the shared client, when `details` does not already contain the rule's display name, `details` SHALL be prefixed with `<display name> - `. When the rendered `details` is empty, `details` SHALL be the display name. When the matched application is an IDE or catalog editor (`category == "editor"`) with a recognizable open file, `{file}` SHALL resolve to the parsed filename and `small_image` / `small_text` SHALL carry the detected programming language icon URL and language name while preserving the user's custom `details` and `state`.

#### Scenario: Rule with templates
- **WHEN** a rule with display name `Notes`, details `Writing {title}` and state `Focus mode` matches a window titled `Plan`
- **THEN** `details` is `Notes - Writing Plan` and `state` is `Focus mode`
- **AND** `small_image` and `small_text` are empty

#### Scenario: Rule with empty details
- **WHEN** a matching rule with display name `Notes` has empty details and state `Focus mode`
- **THEN** `details` is `Notes` and `state` is `Focus mode`

#### Scenario: Rule with a legacy placeholder
- **WHEN** a matching rule with display name `Notes` has details `Using the computer` or `Usando o computador`
- **THEN** `details` is `Notes`

#### Scenario: Custom VS Code rule keeps text and shows language badge
- **WHEN** an enabled rule for `code.exe` has display name `VScode`, details `Coding`, and state `Working`, and the active window is `App.tsx - Better-Rich-Presence - Visual Studio Code`
- **THEN** `details` is `VScode - Coding`, `state` is `Working`, `large_text` is `VScode`
- **AND** `small_image` resolves to the jsDelivr `react.png` icon URL and `small_text` is `TypeScript`

#### Scenario: Custom Zed rule substitutes parsed filename and shows language badge
- **WHEN** an enabled rule for `zed.exe` has display name `Zed`, details `Hacking {file}`, and state `Focused`, and the active window is `Better-Rich-Presence — engine.rs`
- **THEN** `details` is `Zed - Hacking engine.rs`, `state` is `Focused`
- **AND** `small_image` resolves to the jsDelivr `rust.png` icon URL and `small_text` is `Rust`

#### Scenario: Custom editor rule without a recognized file clears badge
- **WHEN** an enabled custom rule for `code.exe` matches a workspace-only window `my-app - Visual Studio Code`
- **THEN** `small_image` and `small_text` are empty

### Requirement: Member-list status shows the details line
Every activity the system sends SHALL set the status display type to `details`, so Discord's member and friends lists show the `details` text after the activity verb instead of the application name.

#### Scenario: Status text for a catalog app
- **WHEN** the presence for `Firefox` is published on the shared client
- **THEN** the activity payload sets `status_display_type` to the value for `details`
- **AND** member lists read `Playing Firefox`

### Requirement: Only images Discord can render
On the shared client, every large image SHALL be an HTTPS URL, because that Discord application has no uploaded art assets. A non-URL value SHALL resolve to the icon of the catalog app whose id or executable matches it, else to the Better Rich Presence logo URL. Empty, `auto` and `default` SHALL resolve to the detected app's icon, else the logo URL.

#### Scenario: Catalog app with an icon
- **WHEN** the detected app has an `icon_url`
- **THEN** the large image is that URL with the jsDelivr rewrite applied

#### Scenario: Catalog app without an icon
- **WHEN** the detected app has no `icon_url`
- **THEN** the large image is the Better Rich Presence logo URL

#### Scenario: Rule with a catalog id as image
- **WHEN** a matching rule's image is the plain string `firefox`
- **THEN** the large image is the Firefox catalog icon URL

#### Scenario: Idle presence
- **WHEN** the idle presence is published
- **THEN** the large image is the Better Rich Presence logo URL

#### Scenario: Asset key on an app's own Discord application
- **WHEN** a presence uses a client ID other than the default and its image is a key that matches no catalog app
- **THEN** the key is sent unchanged, because that application may have uploaded the asset

### Requirement: Large image tooltip names the app
The large image text SHALL be the app name for generated and rule presences, and `Idle` for the idle presence.

#### Scenario: Tooltip for a catalog app
- **WHEN** the presence for `Firefox` is published
- **THEN** the large image text is `Firefox`

### Requirement: Presence updates include every visible field
The system SHALL skip a Discord update only when every presence field except the timestamp is unchanged.

#### Scenario: Only the image text changes
- **WHEN** a new presence differs from the current one only in its large image text
- **THEN** the system sends the new presence to Discord

### Requirement: Default and idle presence text is English
The presence shown before any app is detected SHALL read `Browsing the PC` / `Just chilling...`. The idle presence SHALL use `Idle` as its state and image text, and the user's idle message as `details`.

#### Scenario: Idle presence text
- **WHEN** the user goes idle with idle message `Away`
- **THEN** `details` is `Away`, `state` is `Idle` and the large image text is `Idle`

### Requirement: Status Preview mirrors the Discord activity
The Status Preview SHALL render the presence the way Discord does: the large image from the same URL (with an optional small-image corner badge and tooltip when present), `activity_name` as the bold title, then `details`, `state`, and the elapsed timer. Above the card body it SHALL show the member-list line `Playing <details>`.

#### Scenario: Preview for a catalog app
- **WHEN** the current presence is `Firefox` / `Browsing GitHub` on the shared client
- **THEN** the preview's bold title is `Better Rich Presence`
- **AND** its lines are `Firefox`, `Browsing GitHub` and the elapsed timer
- **AND** its member-list line reads `Playing Firefox`

#### Scenario: Preview with a small image badge
- **WHEN** the current presence includes a non-empty `small_image` and `small_text`
- **THEN** the preview renders the small image as a circular corner badge on the large image with `small_text` as its tooltip

### Requirement: Presence stays current while Rich Presence is off
While the global switch is off, the system SHALL keep building the presence for the foreground app and publish it to the frontend without sending it to Discord. Turning the switch on SHALL send the latest presence.

#### Scenario: App changes while switched off
- **WHEN** the global switch is off and the foreground app changes to `Firefox`
- **THEN** the frontend receives the `Firefox` presence and Discord receives nothing
- **AND** when the switch is turned on, Discord receives the `Firefox` presence

### Requirement: Explicit session timestamps are preserved on the shared client
When a presence source supplies a non-zero start timestamp (such as a Claude Code session start time or an IDE workspace start time), the engine SHALL preserve that timestamp instead of replacing it with the previous app's timestamp on the shared client.

#### Scenario: Switching from a browser to a Claude Code session
- **WHEN** the current presence is `Firefox` on the shared client with an earlier timestamp
- **AND** a Claude Code session starts at timestamp `T`
- **THEN** the published Claude Code presence uses timestamp `T`

#### Scenario: Tool changes within the same Claude Code session
- **WHEN** the same Claude Code session moves from `Thinking` to `Editing main.rs`
- **THEN** the session's start timestamp `T` is preserved

### Requirement: Small image resolution on the shared client
On the shared client, `small_image` SHALL resolve HTTP(S) URLs via `discord_image_url`, resolve catalog IDs or executables to their catalog icon URL, and resolve empty, placeholder, or unknown values to an empty string (never falling back to the Better Rich Presence logo).

#### Scenario: Language icon URL in small_image
- **WHEN** an IDE presence sets `small_image` to the Rust language icon URL (GitHub Raw form) on the shared client
- **THEN** `small_image` resolves to the jsDelivr `rust.png` URL

#### Scenario: Unknown small_image on the shared client
- **WHEN** a presence sets `small_image` to `"unknown-key"` on the shared client
- **THEN** `small_image` resolves to an empty string

### Requirement: Presence is kept while the app's own window has focus
The app SHALL keep the current presence and Status Preview unchanged while its own window has focus. Focusing the app's window SHALL NOT clear the presence or restart the settle delay for the application shown before.

#### Scenario: Opening the app while an editor is shown
- **WHEN** the presence shows Visual Studio Code and the user focuses the Better Rich Presence window
- **THEN** the presence and the Status Preview keep showing Visual Studio Code

#### Scenario: Returning to the same application
- **WHEN** the user goes from Visual Studio Code to the Better Rich Presence window and back to the same Visual Studio Code window
- **THEN** no presence update is sent and the elapsed time keeps counting

#### Scenario: Max Priority Mode with the rule app running
- **WHEN** Max Priority Mode shows a rule app with its file and workspace and the user focuses the Better Rich Presence window
- **THEN** the presence keeps the file and workspace instead of falling back to the app name alone

#### Scenario: Switching to another application afterwards
- **WHEN** the user goes from the Better Rich Presence window to a different application
- **THEN** the presence switches to that application as usual

#### Scenario: Focus is really lost
- **WHEN** no window has focus and the focused window is not the app's own
- **THEN** the presence is cleared as before

### Requirement: Titles that repeat the process name are ignored
When the detected window title is only the detected process name (compared case-insensitively, ignoring surrounding whitespace and a trailing `.exe` on either side), the system SHALL build the presence as if the window had no title. A title that contains anything beyond the process name SHALL be used unchanged.

#### Scenario: Editor detected without a real title
- **WHEN** the detected process is `code`, the detected title is `code`, and no rule with custom text matches
- **THEN** `details` is `Visual Studio Code` and `state` is `Active`
- **AND** `small_image` and `small_text` are empty

#### Scenario: Windows executable name as title
- **WHEN** the detected process is `Code.exe` and the detected title is `code.exe`
- **THEN** the presence is built as if the window had no title

#### Scenario: App not in the catalog without a real title
- **WHEN** the detected process `my-tool` is not in the catalog, matches no rule, and the detected title is `my-tool`
- **THEN** `state` is `Active`

#### Scenario: Rule template with a title placeholder
- **WHEN** a rule with details `Writing {title}` matches process `notes` and the detected title is `notes`
- **THEN** `{title}` renders as empty text

#### Scenario: Browser fork without a real title
- **WHEN** the detected process is `chromium`, its executable path is `/opt/helium/chromium`, and the detected title is `chromium`
- **THEN** the app is identified as Helium from the executable path

#### Scenario: Real title is kept
- **WHEN** the detected process is `code` and the detected title is `main.rs - code - Visual Studio Code`
- **THEN** the title is used unchanged and the presence shows the file, workspace, and language badge

