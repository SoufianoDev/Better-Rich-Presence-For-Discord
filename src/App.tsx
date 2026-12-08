import { getCurrentWindow } from "@tauri-apps/api/window";
import { Copy, Minus, Square, X } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { StatusBand } from "./components/StatusBand";
import { FirstRunGuide } from "./components/FirstRunGuide";
import { SupportReminder } from "./components/SupportReminder";
import { ModeSelector } from "./components/ModeSelector";
import { BrowserModeActivationDialog } from "./components/BrowserModeActivationDialog";
import { getBandState } from "./utils/bandState";
import {
  getBrowserModeReadiness,
  getBrowserModeReadinessMessage,
} from "./utils/browserModeReadiness";
import { useBrowserBridgeStatus } from "./hooks/useBrowserBridgeStatus";
import { UpdateBanner } from "./components/UpdateBanner";
import { usePresence } from "./hooks/usePresence";
import { useSettings } from "./hooks/useSettings";
import { useUpdate } from "./hooks/useUpdate";
import { useWindowMaximized } from "./hooks/useWindowMaximized";
import { Apps } from "./pages/Apps";
import { Dashboard } from "./pages/Dashboard";
import { Settings } from "./pages/Settings";

const appWindow = getCurrentWindow();

type View = "now" | "apps" | "settings";

const VIEWS: { id: View; label: string }[] = [
  { id: "now", label: "Now" },
  { id: "apps", label: "Apps" },
  { id: "settings", label: "Settings" },
];

/** Content column shared by the tab bar and the views, so both line up when the window is wide. */
const COLUMN = "w-full max-w-[560px] mx-auto px-4";

const windowButton =
  "w-6 h-6 flex items-center justify-center neo-border-2 neo-press-fixed";

function App() {
  const { settings, updateSettings } = useSettings();
  const [isFirstRunGuideOpen, setIsFirstRunGuideOpen] = useState(false);
  const { presenceState, connectionInfo } = usePresence();
  const { status: browserStatus, refresh: refreshBrowserStatus } = useBrowserBridgeStatus();
  const update = useUpdate();
  const isMaximized = useWindowMaximized();
  const [view, setViewState] = useState<View>("now");
  const [browserDialog, setBrowserDialog] = useState<"warning" | "extension" | null>(null);
  const [isCheckingBrowserConnection, setIsCheckingBrowserConnection] = useState(false);
  const [browserActivationError, setBrowserActivationError] = useState<string | null>(null);
  const tabRefs = useRef<(HTMLButtonElement | null)[]>([]);
  const mainRef = useRef<HTMLElement>(null);
  const previousCountableSessionRef = useRef(false);
  const supportSessionCountAttemptedRef = useRef(false);

  // The views share one scroll area, so each view opens at its top.
  const setView = (next: View) => {
    if (next === view) return;
    setViewState(next);
    mainRef.current?.scrollTo({ top: 0 });
  };

  const sharing = settings?.global_enabled ?? true;
  const bandState = getBandState(
    sharing,
    presenceState,
    connectionInfo,
    settings?.browser_mode_enabled ?? false,
    browserStatus,
  );

  const handleSharingChange = async (checked: boolean) => {
    if (settings) {
      await updateSettings({ ...settings, global_enabled: checked });
    }
  };

  const handleOnboardingComplete = async () => {
    if (!settings) return;
    setIsFirstRunGuideOpen(true);
    if (!settings.onboarding_completed) {
      await updateSettings({ ...settings, onboarding_completed: true });
    }
    setIsFirstRunGuideOpen(false);
  };

  const handlePriorityModeChange = async (priorityMode: boolean) => {
    if (!settings || settings.priority_mode_enabled === priorityMode) return;
    try {
      await updateSettings({ ...settings, priority_mode_enabled: priorityMode });
    } catch {
      // `updateSettings` already logged it and restored the previous mode.
    }
  };

  const activateBrowserMode = async (sourceSettings: NonNullable<typeof settings>) => {
    setIsCheckingBrowserConnection(true);
    setBrowserActivationError(null);

    const currentStatus = await refreshBrowserStatus();
    if (!currentStatus) {
      setBrowserDialog("extension");
      setBrowserActivationError("Could not check the extension connection. Try again.");
      setIsCheckingBrowserConnection(false);
      return;
    }

    const readiness = getBrowserModeReadiness(currentStatus, connectionInfo.connected);
    if (readiness !== "ready") {
      setBrowserDialog("extension");
      setBrowserActivationError(getBrowserModeReadinessMessage(readiness));
      setIsCheckingBrowserConnection(false);
      return;
    }

    try {
      await updateSettings({ ...sourceSettings, browser_mode_enabled: true });
      setBrowserDialog(null);
      setBrowserActivationError(null);
    } catch {
      setBrowserActivationError("Could not enable Browser Mode. Desktop Mode is still active.");
      setBrowserDialog("extension");
    }
    setIsCheckingBrowserConnection(false);
  };

  const handleBrowserModeChange = async (browserMode: boolean) => {
    if (!settings || settings.browser_mode_enabled === browserMode) return;

    if (!browserMode) {
      try {
        await updateSettings({ ...settings, browser_mode_enabled: false });
        setBrowserDialog(null);
        setBrowserActivationError(null);
      } catch {
        // `updateSettings` already logged it and restored the previous mode.
      }
      return;
    }

    if (!settings.browser_mode_warning_acknowledged) {
      setBrowserActivationError(null);
      setBrowserDialog("warning");
      return;
    }

    await activateBrowserMode(settings);
  };

  const handleBrowserWarningContinue = async () => {
    if (!settings || isCheckingBrowserConnection) return;
    setIsCheckingBrowserConnection(true);
    const acknowledgedSettings = {
      ...settings,
      browser_mode_warning_acknowledged: true,
    };

    try {
      await updateSettings(acknowledgedSettings);
      await activateBrowserMode(acknowledgedSettings);
    } catch {
      setBrowserActivationError("Could not save your choice. Please try again.");
      setIsCheckingBrowserConnection(false);
    }
  };

  const handleBrowserExtensionRetry = async () => {
    if (isCheckingBrowserConnection) return;
    setIsCheckingBrowserConnection(true);
    setBrowserActivationError(null);
    const currentStatus = await refreshBrowserStatus();
    if (!currentStatus) {
      setBrowserActivationError("Could not read the extension connection status. Try again.");
    }
    setIsCheckingBrowserConnection(false);
  };

  const handleBrowserExtensionContinue = async () => {
    if (!settings || isCheckingBrowserConnection) return;
    setIsCheckingBrowserConnection(true);
    setBrowserActivationError(null);

    const currentStatus = await refreshBrowserStatus();
    const readiness = getBrowserModeReadiness(currentStatus, connectionInfo.connected);
    if (readiness !== "ready") {
      setBrowserActivationError(getBrowserModeReadinessMessage(readiness));
      setIsCheckingBrowserConnection(false);
      return;
    }

    try {
      await updateSettings({
        ...settings,
        browser_mode_warning_acknowledged: true,
        browser_mode_enabled: true,
      });
      setBrowserDialog(null);
      setBrowserActivationError(null);
    } catch {
      setBrowserActivationError("Could not enable Browser Mode. Desktop Mode is still active.");
    }
    setIsCheckingBrowserConnection(false);
  };

  const handleBrowserDialogBack = () => {
    setBrowserDialog(null);
    setBrowserActivationError(null);
  };

  const selectViewAt = (index: number) => {
    const next = (index + VIEWS.length) % VIEWS.length;
    setView(VIEWS[next].id);
    tabRefs.current[next]?.focus();
  };

  const handleTabKeyDown = (e: React.KeyboardEvent, index: number) => {
    if (e.key === "ArrowRight") selectViewAt(index + 1);
    else if (e.key === "ArrowLeft") selectViewAt(index - 1);
    else if (e.key === "Home") selectViewAt(0);
    else if (e.key === "End") selectViewAt(VIEWS.length - 1);
    else return;
    e.preventDefault();
  };

  useEffect(() => {
    if (!settings) return;

    const countableSession = settings.global_enabled && connectionInfo.connected;

    if (!countableSession) {
      previousCountableSessionRef.current = false;
      return;
    }

    const becameCountableSession = !previousCountableSessionRef.current;
    previousCountableSessionRef.current = true;

    if (!becameCountableSession || supportSessionCountAttemptedRef.current) {
      return;
    }

    // Lock the single per-process attempt before starting the asynchronous save.
    supportSessionCountAttemptedRef.current = true;
    const nextSessionCount = Math.min(settings.support_successful_sessions + 1, 1000);
    void updateSettings({
      ...settings,
      support_successful_sessions: nextSessionCount,
    }).catch((error) => {
      console.error("Failed to record a successful Discord session:", error);
    });
  }, [settings, connectionInfo.connected, updateSettings]);

  const showSupportReminder = Boolean(
    settings &&
      view === "now" &&
      settings.global_enabled &&
      settings.support_successful_sessions >= 3 &&
      !settings.support_prompt_dismissed &&
      settings.support_prompt_snoozed_until <= Date.now()
  );

  const handleSupportMaybeLater = async () => {
    if (!settings) return;
    try {
      await updateSettings({
        ...settings,
        support_prompt_snoozed_until: Date.now() + 30 * 24 * 60 * 60 * 1000,
      });
    } catch {
      console.error("Failed to snooze the developer support reminder.");
    }
  };

  const handleSupportDismiss = async () => {
    if (!settings) return;
    try {
      await updateSettings({ ...settings, support_prompt_dismissed: true });
    } catch {
      console.error("Failed to dismiss the developer support reminder.");
    }
  };

  useEffect(() => {
    document.title = "Better Rich Presence";
  }, []);

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", "dark");
  }, []);

  return (
    <div className="w-full h-screen flex flex-col bg-canvas text-ink overflow-hidden">
      {settings && (!settings.onboarding_completed || isFirstRunGuideOpen) && (
        <FirstRunGuide onComplete={handleOnboardingComplete} />
      )}
      {/* ── Title bar: one row at every width ── */}
      <header
        data-tauri-drag-region
        className="shrink-0 flex items-center justify-between gap-3 px-4 py-2.5 bg-surface-indigo select-none cursor-default"
        style={{ borderBottom: "3px solid var(--neo-border-color)" }}
      >
        <div data-tauri-drag-region className="flex items-center gap-2 min-w-0">
          <img
            data-tauri-drag-region
            src="/logo.png"
            alt=""
            className="w-6 h-6 object-contain shrink-0"
          />
          <h1
            data-tauri-drag-region
            className="text-[15px] font-extrabold tracking-tight text-ink font-display uppercase truncate"
          >
            Better RPC
          </h1>
        </div>

        <div className="flex gap-2 shrink-0">
          <button
            type="button"
            onClick={() => appWindow.minimize()}
            className={`${windowButton} bg-yellow-accent text-ink-dark`}
            style={{ borderRadius: "4px" }}
            title="Minimize"
            aria-label="Minimize"
          >
            <span className="neo-press-fixed__content">
              <Minus size={12} strokeWidth={3.5} />
            </span>
          </button>
          <button
            type="button"
            onClick={() => appWindow.toggleMaximize()}
            className={`${windowButton} bg-green-accent text-ink-dark`}
            style={{ borderRadius: "4px" }}
            title={isMaximized ? "Restore" : "Maximize"}
            aria-label={isMaximized ? "Restore" : "Maximize"}
          >
            <span className="neo-press-fixed__content">
              {isMaximized ? (
                <Copy size={11} strokeWidth={3} className="-scale-x-100" />
              ) : (
                <Square size={11} strokeWidth={3} />
              )}
            </span>
          </button>
          <button
            type="button"
            onClick={() => appWindow.close()}
            className={`${windowButton} bg-danger text-white`}
            style={{ borderRadius: "4px" }}
            title="Close"
            aria-label="Close"
          >
            <span className="neo-press-fixed__content">
              <X size={13} strokeWidth={3.5} />
            </span>
          </button>
        </div>
      </header>

      {/* ── Status band: what Discord shows right now ── */}
      <StatusBand
        state={bandState}
        sharing={sharing}
        onSharingChange={handleSharingChange}
      />

      <ModeSelector
        browserMode={settings?.browser_mode_enabled ?? false}
        onChange={handleBrowserModeChange}
        browserStatus={browserStatus}
        discordConnected={connectionInfo.connected}
        disabled={browserDialog !== null || isCheckingBrowserConnection}
      />

      {/* ── Update banner: only while a newer version is on offer ── */}
      <UpdateBanner
        status={update.status}
        onInstall={update.install}
        onDismiss={update.dismiss}
      />

      <div className="flex-1 min-h-0 flex flex-col dot-grid">
        {/* ── View tabs ── */}
        <div className={`${COLUMN} shrink-0 pt-4 pb-3`}>
          <div
            role="tablist"
            aria-label="Views"
            className="grid grid-cols-3 gap-3 pr-1"
          >
            {VIEWS.map((v, i) => (
              <button
                key={v.id}
                ref={(el) => {
                  tabRefs.current[i] = el;
                }}
                id={`tab-${v.id}`}
                role="tab"
                aria-selected={view === v.id}
                aria-controls={`panel-${v.id}`}
                tabIndex={view === v.id ? 0 : -1}
                onClick={() => setView(v.id)}
                onKeyDown={(e) => handleTabKeyDown(e, i)}
                className="neo-tab"
              >
                {v.label}
              </button>
            ))}
          </div>
        </div>

        {/* ── Views: all mounted, only the selected one visible ── */}
        <main ref={mainRef} className="flex-1 overflow-y-auto">
          <div className={`${COLUMN} pt-2 pb-6`}>
            {showSupportReminder && (
              <SupportReminder
                onMaybeLater={handleSupportMaybeLater}
                onDismiss={handleSupportDismiss}
              />
            )}
            <section
              id="panel-now"
              role="tabpanel"
              aria-labelledby="tab-now"
              hidden={view !== "now"}
            >
              <Dashboard
                bandState={bandState}
                browserMode={settings?.browser_mode_enabled ?? false}
                browserStatus={browserStatus}
              />
            </section>
            <section
              id="panel-apps"
              role="tabpanel"
              aria-labelledby="tab-apps"
              hidden={view !== "apps"}
            >
              <Apps
                priorityMode={settings?.priority_mode_enabled ?? true}
                onPriorityModeChange={handlePriorityModeChange}
              />
            </section>
            <section
              id="panel-settings"
              role="tabpanel"
              aria-labelledby="tab-settings"
              hidden={view !== "settings"}
            >
              <Settings
                settings={settings}
                onSave={updateSettings}
                update={update}
                onOpenFirstRunGuide={() => setIsFirstRunGuideOpen(true)}
              />
            </section>
          </div>
        </main>
      </div>
      {browserDialog && (
        <BrowserModeActivationDialog
          step={browserDialog}
          status={browserStatus}
          discordConnected={connectionInfo.connected}
          isRefreshing={isCheckingBrowserConnection}
          error={browserActivationError}
          onBack={handleBrowserDialogBack}
          onAccept={handleBrowserWarningContinue}
          onRefresh={handleBrowserExtensionRetry}
          onContinue={handleBrowserExtensionContinue}
        />
      )}
    </div>
  );
}

export default App;