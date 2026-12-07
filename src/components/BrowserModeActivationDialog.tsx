import {
  AlertTriangle,
  ArrowLeft,
  ArrowRight,
  CheckCircle2,
  Download,
  ExternalLink,
  Puzzle,
  RefreshCw,
  ShieldAlert,
} from "lucide-react";
import { useEffect, useRef } from "react";
import { BrowserBridgeStatus } from "../types";
import { getBrowserModeReadiness } from "../utils/browserModeReadiness";

const EXTENSION_REPOSITORY =
  "https://github.com/SoufianoDev/Discord-Web-Rich-Presence-Extension";
const EXTENSION_RELEASES = `${EXTENSION_REPOSITORY}/releases`;

const BROWSER_NAMES: Record<string, string> = {
  chrome: "Chrome",
  edge: "Microsoft Edge",
  brave: "Brave",
  vivaldi: "Vivaldi",
  firefox: "Firefox",
};

interface BrowserModeActivationDialogProps {
  step: "warning" | "extension";
  status: BrowserBridgeStatus | null;
  discordConnected: boolean;
  isRefreshing: boolean;
  error: string | null;
  onBack: () => void;
  onAccept: () => void;
  onRefresh: () => void;
  onContinue: () => void;
}

const buttonPrimary =
  "neo-btn inline-flex items-center justify-center gap-2 rounded-md bg-primary px-4 py-2.5 text-[12px] font-extrabold uppercase tracking-wide text-white disabled:cursor-not-allowed disabled:opacity-50";

const buttonSecondary =
  "neo-btn inline-flex items-center justify-center gap-2 rounded-md bg-surface-indigo px-4 py-2.5 text-[12px] font-extrabold uppercase tracking-wide text-ink disabled:cursor-not-allowed disabled:opacity-50";

function browserNames(values: string[]) {
  return values.map((value) => BROWSER_NAMES[value] ?? value).join(", ");
}

export function BrowserModeActivationDialog({
  step,
  status,
  discordConnected,
  isRefreshing,
  error,
  onBack,
  onAccept,
  onRefresh,
  onContinue,
}: BrowserModeActivationDialogProps) {
  const dialogRef = useRef<HTMLElement>(null);
  const firstActionRef = useRef<HTMLButtonElement>(null);
  const connectedBrowsers = status?.connected_browsers ?? [];
  const registeredBrowsers = status?.installed_browsers ?? [];
  const hasLiveConnection = connectedBrowsers.length > 0;
  const readiness = getBrowserModeReadiness(status, discordConnected);
  const dialogHeading =
    readiness === "ready"
      ? "Browser Mode is ready"
      : readiness === "desktop-disconnected"
        ? "Connect Discord Desktop"
        : readiness === "account-mismatch"
          ? "Use the same Discord account"
          : readiness === "account-unverified"
            ? "Waiting for Desktop account verification"
            : readiness === "target-missing"
              ? "Select a Discord Web account"
              : "Connect the companion extension";
  const canContinue = readiness === "ready";

  useEffect(() => {
    firstActionRef.current?.focus();
  }, [step]);

  const handleKeyDown = (event: React.KeyboardEvent<HTMLElement>) => {
    if (event.key === "Escape") {
      event.preventDefault();
      if (!isRefreshing) onBack();
      return;
    }

    if (event.key !== "Tab") return;
    const elements = dialogRef.current?.querySelectorAll<HTMLElement>(
      'button:not([disabled]), a[href]',
    );
    if (!elements?.length) return;

    const first = elements[0];
    const last = elements[elements.length - 1];
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
  };

  return (
    <div className="fixed inset-0 z-[90] flex items-center justify-center bg-black/80 p-4">
      <section
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby="browser-mode-dialog-title"
        aria-describedby="browser-mode-dialog-description"
        onKeyDown={handleKeyDown}
        className="flex max-h-[calc(100vh-32px)] w-full max-w-[560px] flex-col overflow-y-auto bg-surface-indigo p-5 text-ink neo-border neo-shadow"
        style={{ borderRadius: "10px" }}
      >
        {step === "warning" ? (
          <>
            <div className="mb-4 flex items-center gap-3">
              <div
                className="flex h-11 w-11 shrink-0 items-center justify-center bg-yellow-accent text-ink-dark neo-border-2"
                style={{ borderRadius: "8px" }}
              >
                <ShieldAlert size={22} aria-hidden />
              </div>
              <div className="min-w-0">
                <p className="text-[11px] font-extrabold uppercase tracking-[0.16em] text-muted-ink">
                  Experimental feature
                </p>
                <h2 id="browser-mode-dialog-title" className="text-[18px] font-extrabold">
                  Browser Mode is in development
                </h2>
              </div>
            </div>

            <div id="browser-mode-dialog-description" className="flex flex-col gap-3">
              <p className="text-[13px] leading-relaxed text-ink">
                Browser Mode is still under development. It may be unstable,
                stop working after Discord Web updates, or have incomplete
                behavior.
              </p>
              <div className="neo-card flex items-start gap-2.5 bg-surface-black p-3">
                <AlertTriangle size={17} className="mt-0.5 shrink-0 text-yellow-accent" aria-hidden />
                <p className="text-[12px] leading-relaxed text-muted-ink">
                  The current implementation still publishes through the
                  Discord desktop app. Discord Desktop must remain open, and
                  the account signed into Discord Web must match the desktop
                  account.
                </p>
              </div>
              <p className="text-[12px] leading-relaxed text-muted-ink">
                Desktop Mode will remain available and unchanged. You can
                return to it at any time.
              </p>
            </div>

            {error && (
              <p role="alert" className="mt-3 text-[12px] font-semibold text-danger">
                {error}
              </p>
            )}

            <div className="mt-5 flex items-center justify-between gap-2 border-t-2 border-black/40 pt-4">
              <button
                ref={firstActionRef}
                type="button"
                className={buttonSecondary}
                onClick={onBack}
                disabled={isRefreshing}
              >
                <ArrowLeft size={14} aria-hidden />
                Go back
              </button>
              <button
                type="button"
                className={buttonPrimary}
                onClick={onAccept}
                disabled={isRefreshing}
              >
                Continue
                <ArrowRight size={14} aria-hidden />
              </button>
            </div>
          </>
        ) : (
          <>
            <div className="mb-4 flex items-center gap-3">
              <div
                className="flex h-11 w-11 shrink-0 items-center justify-center bg-primary text-white neo-border-2"
                style={{ borderRadius: "8px" }}
              >
                <Puzzle size={22} aria-hidden />
              </div>
              <div className="min-w-0">
                <p className="text-[11px] font-extrabold uppercase tracking-[0.16em] text-muted-ink">
                  Browser Mode setup
                </p>
                <h2 id="browser-mode-dialog-title" className="text-[18px] font-extrabold">
                  {dialogHeading}
                </h2>
              </div>
            </div>

            <div id="browser-mode-dialog-description" className="flex flex-col gap-3">
              <p className="text-[12px] leading-relaxed text-muted-ink">
                Browser Mode is enabled only when the extension is connected,
                a Discord Web tab is selected, and that account matches the
                one signed in to Discord Desktop.
              </p>

              <div className="neo-card flex flex-col gap-2 bg-surface-black p-3">
                <div className="flex items-center justify-between gap-2">
                  <span className="text-[12px] font-bold text-ink">
                    Connection status
                  </span>
                  <button
                    type="button"
                    className="inline-flex items-center gap-1.5 text-[11px] font-bold text-link underline underline-offset-2 disabled:opacity-50"
                    onClick={onRefresh}
                    disabled={isRefreshing}
                  >
                    <RefreshCw size={12} className={isRefreshing ? "animate-spin" : ""} aria-hidden />
                    Check again
                  </button>
                </div>

                {readiness === "ready" ? (
                  <p className="flex items-center gap-2 text-[12px] font-semibold text-green-accent">
                    <CheckCircle2 size={15} aria-hidden />
                    Connected to {browserNames(connectedBrowsers)}. The selected
                    Discord Web account matches Discord Desktop.
                  </p>
                ) : readiness === "desktop-disconnected" ? (
                  <p className="text-[12px] leading-relaxed text-yellow-accent">
                    Discord Desktop is not connected yet. Open it and sign in
                    to the account you intend to use in both Discord clients,
                    then check again.
                  </p>
                ) : readiness === "account-mismatch" ? (
                  <p role="alert" className="text-[12px] leading-relaxed text-danger">
                    The selected Discord Web account does not match the account
                    signed in to Discord Desktop. Sign in to the same account
                    in both, select the browser tab again, and check again.
                  </p>
                ) : readiness === "account-unverified" ? (
                  <p className="text-[12px] leading-relaxed text-yellow-accent">
                    The extension is connected and a tab is selected, but
                    Discord Desktop has not reported an account to compare yet.
                    Keep Discord Desktop open and signed in, then check again.
                  </p>
                ) : readiness === "target-missing" ? (
                  <p className="text-[12px] leading-relaxed text-yellow-accent">
                    The extension is connected, but no Discord Web account is
                    selected. Open Discord Web, use the extension popup to
                    select the intended tab, choose Use this account, and check again.
                  </p>
                ) : registeredBrowsers.length > 0 ? (
                  <>
                    <p className="text-[12px] font-semibold text-yellow-accent">
                      Native Messaging host registered for: {browserNames(registeredBrowsers)}
                    </p>
                    <p className="text-[11px] leading-relaxed text-muted-ink">
                      The desktop app registered its connection host for these
                      browsers, but no extension is connected right now. Open
                      one of them, enable the extension, then check again.
                    </p>
                  </>
                ) : (
                  <p className="text-[12px] leading-relaxed text-muted-ink">
                    No supported browser registration or active extension
                    connection was detected. Install or open a supported browser,
                    restart Better Rich Presence so it can register Native
                    Messaging, then install or enable the extension and check again.
                  </p>
                )}
              </div>

              {!hasLiveConnection && (
                <div className="flex flex-col gap-2">
                  <div className="flex items-center gap-2">
                    <Download size={16} className="text-primary" aria-hidden />
                    <h3 className="text-[13px] font-bold">Install the companion extension</h3>
                  </div>
                  <ol className="list-inside list-decimal space-y-1.5 text-[11px] leading-relaxed text-muted-ink">
                    <li>
                      Open the extension's{" "}
                      <a
                        href={EXTENSION_RELEASES}
                        target="_blank"
                        rel="noreferrer"
                        className="font-semibold text-link underline underline-offset-2"
                      >
                        GitHub Releases
                      </a>{" "}
                      page and download the package for your browser.
                    </li>
                    <li>
                      For Chrome, Chromium, Edge, Brave, or Vivaldi: extract the
                      package, open the browser's extensions page, enable
                      Developer mode, choose Load unpacked, and select the
                      directory that directly contains manifest.json. For a
                      Releases ZIP this is the chromium folder; for a Verify
                      artifact it is the artifact extraction directory.
                    </li>
                    <li>
                      For Firefox: follow the repository's Firefox instructions
                      and select manifest.json from the extracted firefox folder
                      or artifact directory. Unsigned builds load temporarily
                      and are removed when Firefox restarts.
                    </li>
                    <li>
                      Open Discord Web, sign in, open the extension popup, select
                      the Discord tab, and choose Use this account.
                    </li>
                    <li>Return here and select Check again.</li>
                  </ol>
                  <a
                    href={EXTENSION_REPOSITORY}
                    target="_blank"
                    rel="noreferrer"
                    className="inline-flex items-center gap-1.5 text-[11px] font-bold text-link underline underline-offset-2"
                  >
                    Extension repository and installation guide
                    <ExternalLink size={12} aria-hidden />
                  </a>
                  <a
                    href={`${EXTENSION_REPOSITORY}/actions/workflows/verify.yml`}
                    target="_blank"
                    rel="noreferrer"
                    className="inline-flex items-center gap-1.5 text-[11px] font-bold text-link underline underline-offset-2"
                  >
                    Download experimental packages from GitHub Actions
                    <ExternalLink size={12} aria-hidden />
                  </a>
                  <p className="text-[10px] leading-relaxed text-muted-ink">
                    For a temporary build before the first release, open the
                    Verify workflow, select its latest successful run, and
                    download the Chromium or Firefox artifact.
                  </p>                </div>
              )}
            </div>

            {error && (
              <p role="alert" className="mt-3 text-[12px] font-semibold text-danger">
                {error}
              </p>
            )}

            <div className="mt-5 flex flex-wrap items-center justify-between gap-2 border-t-2 border-black/40 pt-4">
              <button
                ref={firstActionRef}
                type="button"
                className={buttonSecondary}
                onClick={onBack}
                disabled={isRefreshing}
              >
                <ArrowLeft size={14} aria-hidden />
                Back to Desktop Mode
              </button>
              <button
                type="button"
                className={buttonPrimary}
                onClick={onContinue}
                disabled={!canContinue || isRefreshing}
                title={
                  canContinue
                    ? "Continue to Browser Mode"
                    : "Connect the extension, select a Discord Web tab, and verify that both accounts match"
                }
              >
                Continue
                <ArrowRight size={14} aria-hidden />
              </button>
            </div>
          </>
        )}
      </section>
    </div>
  );
}
