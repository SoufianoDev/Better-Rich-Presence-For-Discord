import { useRef } from "react";
import { BrowserBridgeStatus } from "../types";

interface ModeSelectorProps {
  browserMode: boolean;
  onChange: (browserMode: boolean) => void;
  browserStatus: BrowserBridgeStatus | null;
  discordConnected: boolean;
  disabled?: boolean;
}

/** Central Desktop/Browser switch. The mode itself is never buried in Settings. */
export function ModeSelector({
  browserMode,
  onChange,
  browserStatus,
  discordConnected,
  disabled = false,
}: ModeSelectorProps) {
  const desktopRef = useRef<HTMLButtonElement>(null);
  const browserRef = useRef<HTMLButtonElement>(null);

  const choose = (browser: boolean) => {
    if (!disabled && browser !== browserMode) onChange(browser);
  };

  const onKeyDown = (event: React.KeyboardEvent) => {
    if (
      !["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown"].includes(event.key)
    ) {
      return;
    }
    event.preventDefault();
    const next = !browserMode;
    choose(next);
    (next ? browserRef : desktopRef).current?.focus();
  };

  const mismatch = browserStatus?.account_matches_desktop === false;
  const hasTarget =
    browserStatus?.active_browser != null &&
    browserStatus.target_tab_id !== null;
  const accountName =
    browserStatus?.account_name ||
    browserStatus?.account_username ||
    "Discord Web account";

  let hint = "Publishing the foreground app from this PC.";
  if (browserMode) {
    if (mismatch) {
      hint =
        "The Discord Web account differs from the Discord Desktop account. Publishing is blocked because Rich Presence goes through the desktop client.";
    } else if (!hasTarget) {
      hint =
        "Open Discord Web and select the signed-in account in the extension popup.";
    } else if (!discordConnected) {
      hint = "Waiting for Discord Desktop to connect. Account matching starts when its RPC connection is ready.";
    } else if (browserStatus?.account_matches_desktop === null) {
      hint = "Checking that the Discord Web account matches Discord Desktop…";
    } else if (browserStatus?.publish_error) {
      hint = `Discord rejected the activity: ${browserStatus.publish_error}`;
    } else if (browserStatus?.account_matches_desktop === true && !browserStatus.activity_published) {
      hint = "The accounts match. Sending the activity to Discord…";
    } else {
      hint = `${accountName}${
        browserStatus?.tab_title ? ` · ${browserStatus.tab_title}` : ""
      }`;
    }
  }

  return (
    <div
      className="shrink-0 px-4 py-2.5 bg-surface-black"
      style={{ borderBottom: "3px solid var(--neo-border-color)" }}
    >
      <div
        role="radiogroup"
        aria-label="Presence source"
        className="relative grid grid-cols-2 bg-surface-indigo p-1 neo-border-2"
        style={{ borderRadius: "6px" }}
      >
        <span
          aria-hidden
          className="absolute inset-y-1 left-1 w-[calc(50%-4px)] bg-primary transition-transform duration-200 motion-reduce:transition-none"
          style={{
            borderRadius: "4px",
            transform: browserMode ? "translateX(100%)" : "none",
          }}
        />
        <button
          ref={desktopRef}
          role="radio"
          aria-checked={!browserMode}
          tabIndex={browserMode ? -1 : 0}
          disabled={disabled}
          onClick={() => choose(false)}
          onKeyDown={onKeyDown}
          className={`relative z-10 py-1.5 text-[13px] font-extrabold font-display uppercase tracking-wide disabled:opacity-60 ${
            browserMode ? "text-ink" : "text-white"
          }`}
        >
          Desktop
        </button>
        <button
          ref={browserRef}
          role="radio"
          aria-checked={browserMode}
          tabIndex={browserMode ? 0 : -1}
          disabled={disabled}
          onClick={() => choose(true)}
          onKeyDown={onKeyDown}
          className={`relative z-10 py-1.5 text-[13px] font-extrabold font-display uppercase tracking-wide disabled:opacity-60 ${
            browserMode ? "text-white" : "text-ink"
          }`}
        >
          Browser
        </button>
      </div>

      <p
        role={mismatch ? "alert" : undefined}
        className={`mt-1.5 text-[12px] leading-snug ${
          mismatch ? "text-danger font-semibold" : "text-muted-ink"
        }`}
      >
        {hint}
      </p>
    </div>
  );
}
