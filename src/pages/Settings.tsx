import { ChevronDown, ChevronUp } from "lucide-react";
import { useEffect, useState } from "react";
import { ClaudeCodeSection } from "../components/ClaudeCodeSection";
import { DetectionDetails, DetectionHint } from "../components/DetectionStatus";
import { Toggle } from "../components/Toggle";
import { describeUpdate, isInstalling } from "../components/UpdateBanner";
import { usePlatformStatus } from "../hooks/usePlatformStatus";
import { useBrowserBridgeStatus } from "../hooks/useBrowserBridgeStatus";
import { Settings as SettingsType, UpdateStatus } from "../types";
import {
  getNumberInputDisplayLength,
  resolveNumberInputDraft,
  stepNumberInputValue,
} from "../utils/numberInput";

const BROWSER_NAMES: Record<string, string> = {
  chrome: "Chrome",
  edge: "Microsoft Edge",
  brave: "Brave",
  vivaldi: "Vivaldi",
  firefox: "Firefox",
};

const browserNames = (browsers: string[]) =>
  browsers.map((browser) => BROWSER_NAMES[browser] ?? browser).join(", ");

/**
 * Settings edited on this view. Share and presence source are controlled outside
 * Settings, so saving this form must never overwrite their current values.
 */
const EDITABLE_KEYS: (keyof SettingsType)[] = [
  "discord_application_id",
  "use_custom_discord_application_id",
  "autostart_enabled",
  "claude_code_enabled",
  "claude_code_timeout_minutes",
  "claude_code_show_chat_title",
  "idle_enabled",
  "idle_threshold_minutes",
  "idle_message",
  "debounce_seconds",
  "settle_delay_seconds",
  "update_check_enabled",
];

const NumberInput = ({
  label,
  value,
  onChange,
  min,
  max,
  unit,
}: {
  label: string;
  value: number;
  onChange: (v: number) => void;
  min: number;
  max: number;
  unit: "sec" | "min";
}) => {
  const [draftValue, setDraftValue] = useState(String(value));

  useEffect(() => {
    setDraftValue(String(value));
  }, [value]);

  const currentValue = resolveNumberInputDraft(draftValue, value, min, max);

  const commitDraft = () => {
    const nextValue = resolveNumberInputDraft(draftValue, value, min, max);
    setDraftValue(String(nextValue));
    onChange(nextValue);
  };

  const stepValue = (direction: -1 | 1) => {
    const nextValue = stepNumberInputValue(
      draftValue,
      value,
      direction,
      min,
      max,
    );
    setDraftValue(String(nextValue));
    onChange(nextValue);
  };

  const displayLength = getNumberInputDisplayLength(min, max);

  return (
    <div className="flex shrink-0 items-center gap-1.5">
      <div
        className="neo-number-control"
        style={{ width: `calc(4rem + ${displayLength}ch)` }}
      >
        <input
          aria-label={label}
          className="neo-number-input"
          type="number"
          min={min}
          max={max}
          step={1}
          value={draftValue}
          onChange={(event) => setDraftValue(event.target.value)}
          onBlur={commitDraft}
          onKeyDown={(event) => {
            if (event.key === "ArrowUp" || event.key === "ArrowDown") {
              event.preventDefault();
              stepValue(event.key === "ArrowUp" ? 1 : -1);
            }
          }}
        />
        <div className="neo-number-stepper" role="group" aria-label={`${label} controls`}>
          <button
            type="button"
            className="neo-number-stepper-button"
            aria-label={`Increase ${label}`}
            disabled={currentValue >= max}
            onClick={() => stepValue(1)}
          >
            <span className="neo-number-stepper-content">
              <ChevronUp size={11} strokeWidth={2.75} />
            </span>
          </button>
          <button
            type="button"
            className="neo-number-stepper-button"
            aria-label={`Decrease ${label}`}
            disabled={currentValue <= min}
            onClick={() => stepValue(-1)}
          >
            <span className="neo-number-stepper-content">
              <ChevronDown size={11} strokeWidth={2.75} />
            </span>
          </button>
        </div>
      </div>
      <span aria-hidden="true" className="w-7 text-[12px] font-bold text-muted-ink">
        {unit}
      </span>
    </div>
  );
};

const Group = ({
  title,
  children,
}: {
  title: string;
  children: React.ReactNode;
}) => (
  <section className="flex flex-col gap-2">
    <h3 className="text-[12px] font-extrabold font-display uppercase tracking-wider text-muted-ink">
      {title}
    </h3>
    <div
      className="flex flex-col px-4 bg-surface-indigo neo-border neo-shadow-sm divide-y-2 divide-[var(--neo-border-color)]"
      style={{ borderRadius: "8px" }}
    >
      {children}
    </div>
  </section>
);

const SettingRow = ({
  label,
  description,
  children,
}: {
  label: string;
  description?: string;
  children: React.ReactNode;
}) => (
  <div className="flex justify-between items-center gap-4 py-3">
    <div className="flex flex-col gap-0.5 min-w-0">
      <span className="text-[13px] font-semibold text-ink">{label}</span>
      {description && (
        <span className="text-[12px] leading-snug text-muted-ink">
          {description}
        </span>
      )}
    </div>
    {children}
  </div>
);

/** The running version, where the update stands, and the one action that applies. */
const UpdateRow = ({
  status,
  check,
  install,
}: {
  status: UpdateStatus;
  check: () => void;
  install: () => void;
}) => {
  const canInstall = status.available_version !== null;
  return (
    <SettingRow
      label={`Version ${status.current_version}`}
      description={describeUpdate(status)}
    >
      <button
        type="button"
        className="shrink-0 px-2.5 py-1 neo-border-2 neo-press-fixed bg-primary text-white text-[12px] font-extrabold font-display uppercase disabled:opacity-50 disabled:cursor-not-allowed"
        style={{ borderRadius: "4px" }}
        onClick={canInstall ? install : check}
        disabled={status.phase === "checking" || isInstalling(status)}
      >
        <span className="neo-press-fixed__content">
          {canInstall ? "Update now" : "Check now"}
        </span>
      </button>
    </SettingRow>
  );
};

interface SettingsProps {
  settings: SettingsType | null;
  onSave: (settings: SettingsType) => Promise<void>;
  onOpenFirstRunGuide: () => void;
  update: {
    status: UpdateStatus | null;
    check: () => void;
    install: () => void;
  };
}

/** The "Settings" view: grouped behavior settings with one explicit save. */
export function Settings({ settings, onSave, onOpenFirstRunGuide, update }: SettingsProps) {
  const [draft, setDraft] = useState<SettingsType | null>(settings);
  const [isSaving, setIsSaving] = useState(false);
  const [justSaved, setJustSaved] = useState(false);
  const platformStatus = usePlatformStatus();
  const { status: browserBridge } = useBrowserBridgeStatus();

  useEffect(() => {
    if (settings && !draft) setDraft(settings);
  }, [settings, draft]);

  if (!settings || !draft) {
    return (
      <div className="text-muted-ink py-16 text-center text-[13px] font-display font-bold uppercase">
        Loading settings…
      </div>
    );
  }

  const set = <K extends keyof SettingsType>(key: K, value: SettingsType[K]) =>
    setDraft({ ...draft, [key]: value });

  const isDirty = EDITABLE_KEYS.some((key) => draft[key] !== settings[key]);
  const applicationIdInvalid =
    draft.use_custom_discord_application_id &&
    !/^\d{17,20}$/.test(draft.discord_application_id.trim());

  const handleSave = async () => {
    // Only the keys edited here come from the draft; the rest (Share switch,
    // presence mode) keep whatever they are right now.
    const edited = Object.fromEntries(EDITABLE_KEYS.map((key) => [key, draft[key]]));
    const next: SettingsType = { ...settings, ...edited };
    setIsSaving(true);
    try {
      await onSave(next);
      setJustSaved(true);
      setTimeout(() => setJustSaved(false), 1500);
    } catch (e) {
      console.error("Failed to save settings:", e);
    }
    setIsSaving(false);
  };

  let saveLabel = "Save changes";
  if (isSaving) saveLabel = "Saving…";
  else if (justSaved && !isDirty) saveLabel = "Saved";

  return (
    <div className="flex flex-col gap-5">
      {platformStatus?.hint && <DetectionHint hint={platformStatus.hint} />}

      <Group title="Startup">
        <SettingRow
          label="Start on login"
          description="Open Better RPC in the background when you sign in."
        >
          <Toggle
            label="Start on login"
            checked={draft.autostart_enabled}
            onChange={(v) => set("autostart_enabled", v)}
          />
        </SettingRow>
      </Group>

      <Group title="Discord">
        <SettingRow
          label="Use my own Discord Application ID"
          description="Off: use the ID configured for this build. On: use an Application ID you own instead."
        >
          <Toggle
            label="Use my own Discord Application ID"
            checked={draft.use_custom_discord_application_id}
            onChange={(v) => set("use_custom_discord_application_id", v)}
          />
        </SettingRow>
        {draft.use_custom_discord_application_id && (
          <SettingRow
            label="Custom Application ID"
            description="Copy the Application ID from your app's General Information page. Saved in this installation's local settings."
          >
            <input
              aria-label="Custom Discord Application ID"
              className="w-36 text-right neo-input text-[13px] py-1 pl-2 pr-1"
              style={{ borderRadius: "6px" }}
              type="text"
              inputMode="numeric"
              autoComplete="off"
              maxLength={20}
              placeholder="17–20 digits"
              value={draft.discord_application_id}
              onChange={(e) =>
                set("discord_application_id", e.target.value.replace(/\D/g, "").slice(0, 20))
              }
            />
          </SettingRow>
        )}
        {applicationIdInvalid && (
          <p className="pb-3 text-[12px] font-semibold text-red-600">
            Enter a valid 17–20 digit Application ID.
          </p>
        )}
        {draft.use_custom_discord_application_id ? (
          <p className="pb-3 text-[12px] leading-snug text-muted-ink">
            Use an application identity you manage instead of the ID configured
            for this build. Discord classifies Application IDs as developer
            credentials, so keep your ID confidential and do not commit it to
            source control. Only the numeric ID is required; never enter a Bot
            Token or Client Secret. See{" "}
            <a
              href="https://support-dev.discord.com/hc/en-us/articles/8562894815383-Discord-Developer-Terms-of-Service"
              target="_blank"
              rel="noreferrer"
              className="font-semibold text-link underline underline-offset-2"
            >
              Discord's Developer Terms
            </a>.
          </p>
        ) : (
          <p className="pb-3 text-[12px] leading-snug text-muted-ink">
            Official releases use the Application ID configured for this build.
            Some local development builds do not include one; enable this
            option and enter an ID you own to connect. Your custom ID remains
            saved when this switch is off.
          </p>
        )}
        <p className="pb-3 text-[12px] leading-snug text-muted-ink">
          Choose Desktop or Browser with the selector at the top of the main screen.
          Browser Mode publishes the selected Discord Web tab through the
          Discord desktop client, so the Web account must match the desktop
          account. The desktop app registers its Native Messaging host for
          supported browsers automatically.
        </p>
        <div className="pb-3 flex flex-col gap-1 text-[12px] leading-snug text-muted-ink">
          <p>
            <span className="font-semibold text-ink">Registered browsers:</span>{" "}
            {browserBridge
              ? browserBridge.installed_browsers.length
                ? browserNames(browserBridge.installed_browsers)
                : "No supported browser profile detected"
              : "Checking…"}
          </p>
          <p>
            <span className="font-semibold text-ink">Extension connection:</span>{" "}
            {browserBridge?.connected_browsers.length
              ? `Connected to ${browserNames(browserBridge.connected_browsers)}`
              : "Waiting for the extension"}
          </p>
          <p>
            <span className="font-semibold text-ink">Selected target:</span>{" "}
            {browserBridge?.active_browser && browserBridge.target_tab_id !== null
              ? `${BROWSER_NAMES[browserBridge.active_browser] ?? browserBridge.active_browser} · tab ${browserBridge.target_tab_id}`
              : "No Discord Web tab selected"}
          </p>
          {browserBridge?.active_browser && (
            <p>
              <span className="font-semibold text-ink">Discord account:</span>{" "}
              {browserBridge.account_name || "Account identity unavailable"}
              {browserBridge.account_matches_desktop === false
                ? " (does not match Desktop)"
                : browserBridge.account_matches_desktop === true
                  ? " (matches Desktop)"
                  : " (not verified yet)"}
            </p>
          )}
          <p>Install the extension in a registered browser, open Discord Web, then select the signed-in account from the extension popup. Matching and failover use Discord’s numeric user ID; the displayed name is for identification only.</p>
        </div>
      </Group>

      <Group title="Claude Code">
        <ClaudeCodeSection />
        <SettingRow
          label="Show active sessions"
          description="Show your live Claude Code session on Discord. In Dynamic mode it shows while the Claude app or a terminal is in focus."
        >
          <Toggle
            label="Show active sessions"
            checked={draft.claude_code_enabled}
            onChange={(v) => set("claude_code_enabled", v)}
          />
        </SettingRow>
        {draft.claude_code_enabled && (
          <SettingRow
            label="Show chat title on Discord"
            description="Include the active chat title in your Discord status."
          >
            <Toggle
              label="Show chat title on Discord"
              checked={draft.claude_code_show_chat_title}
              onChange={(v) => set("claude_code_show_chat_title", v)}
            />
          </SettingRow>
        )}
        {draft.claude_code_enabled && (
          <SettingRow
            label="Minutes before timeout"
            description="Switch back to normal app detection after Claude Code is inactive."
          >
            <NumberInput
              label="Minutes before Claude Code session timeout"
              value={draft.claude_code_timeout_minutes}
              onChange={(v) => set("claude_code_timeout_minutes", v)}
              min={1}
              max={60}
              unit="min"
            />
          </SettingRow>
        )}
      </Group>

      <Group title="When you're away">
        <SettingRow
          label="Away status"
          description="Switch to an away message when you stop using the computer."
        >
          <Toggle
            label="Away status"
            checked={draft.idle_enabled}
            onChange={(v) => set("idle_enabled", v)}
          />
        </SettingRow>

        {draft.idle_enabled && (
          <SettingRow label="Minutes before away">
            <NumberInput
              label="Minutes before away"
              value={draft.idle_threshold_minutes}
              onChange={(v) => set("idle_threshold_minutes", v)}
              min={1}
              max={60}
              unit="min"
            />
          </SettingRow>
        )}

        {draft.idle_enabled && (
          <label className="flex flex-col gap-1.5 py-3">
            <span className="text-[13px] font-semibold text-ink">
              Away message
            </span>
            <input
              className="neo-input text-[13px] py-1.5"
              style={{ borderRadius: "6px" }}
              type="text"
              value={draft.idle_message}
              onChange={(e) => set("idle_message", e.target.value)}
            />
          </label>
        )}
      </Group>

      <Group title="Timing">
        <SettingRow
          label="Time between updates"
          description="How long to wait between Discord updates, in seconds (15–60). Discord accepts at most one update every 15 seconds."
        >
          <NumberInput
            label="Time between updates in seconds"
            value={draft.debounce_seconds}
            onChange={(v) => set("debounce_seconds", v)}
            min={15}
            max={60}
            unit="sec"
          />
        </SettingRow>
        <SettingRow
          label="Delay before switching"
          description="How long an app must stay in focus before Discord shows it, in seconds (1–10), so quick switches don't flicker."
        >
          <NumberInput
            label="Delay before switching in seconds"
            value={draft.settle_delay_seconds}
            onChange={(v) => set("settle_delay_seconds", v)}
            min={1}
            max={10}
            unit="sec"
          />
        </SettingRow>
      </Group>

      <Group title="Updates">
        {update.status && (
          <UpdateRow
            status={update.status}
            check={update.check}
            install={update.install}
          />
        )}
        <SettingRow
          label="Check for updates"
          description="Look for a new version on GitHub when the app starts and once a day."
        >
          <Toggle
            label="Check for updates"
            checked={draft.update_check_enabled}
            onChange={(v) => set("update_check_enabled", v)}
          />
        </SettingRow>
      </Group>

      <Group title="Help">
        <SettingRow
          label="First-run guide"
          description="Reopen the welcome guide and review the Discord connection and Application ID setup."
        >
          <button
            type="button"
            className="shrink-0 px-2.5 py-1 neo-border-2 neo-press-fixed bg-primary text-white text-[12px] font-extrabold font-display uppercase"
            style={{ borderRadius: "4px" }}
            onClick={onOpenFirstRunGuide}
          >
            <span className="neo-press-fixed__content">Open guide</span>
          </button>
        </SettingRow>
      </Group>

      <Group title="Activity detection">
        <DetectionDetails status={platformStatus} />
      </Group>

      <Group title="Support the Developers">
        <p className="py-3 text-[12px] leading-relaxed text-muted-ink">
          Better Rich Presence is an open-source project built by its original
          maintainer and contributors. Supporting either repository is optional.
        </p>
        <SettingRow
          label="João Camilo Mallmann"
          description="Original creator and maintainer"
        >
          <div className="flex shrink-0 flex-col items-end gap-1">
            <a
              href="https://github.com/Joao-Camilo-Mallmann"
              target="_blank"
              rel="noreferrer"
              className="text-[11px] font-bold text-link underline underline-offset-2"
            >
              Follow on GitHub
            </a>
            <a
              href="https://github.com/Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord"
              target="_blank"
              rel="noreferrer"
              className="text-[11px] font-bold text-link underline underline-offset-2"
            >
              Star the original project
            </a>
          </div>
        </SettingRow>
        <SettingRow
          label="SoufianoDev"
          description="Contributor and Browser Mode developer"
        >
          <div className="flex shrink-0 flex-col items-end gap-1">
            <a
              href="https://github.com/SoufianoDev"
              target="_blank"
              rel="noreferrer"
              className="text-[11px] font-bold text-link underline underline-offset-2"
            >
              Follow on GitHub
            </a>
            <a
              href="https://github.com/SoufianoDev/Discord-Web-Rich-Presence-Extension"
              target="_blank"
              rel="noreferrer"
              className="text-[11px] font-bold text-link underline underline-offset-2"
            >
              Star the browser extension
            </a>
          </div>
        </SettingRow>
      </Group>

      {/* Save bar stays at the bottom of the view while scrolling */}
      <div
        className="sticky bottom-0 -mx-4 px-4 pt-3 pb-4 bg-canvas"
        style={{ borderTop: "3px solid var(--neo-border-color)" }}
      >
        <button
          className="w-full neo-btn bg-primary text-white text-[13px] py-2.5 disabled:opacity-50 disabled:cursor-not-allowed"
          style={{ borderRadius: "6px" }}
          onClick={handleSave}
          disabled={!isDirty || isSaving || applicationIdInvalid}
        >
          {saveLabel}
        </button>
      </div>
    </div>
  );
}
