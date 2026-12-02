import { CircleArrowUp } from "lucide-react";
import { UpdateStatus } from "../types";

/** Whether a download or install is running, so nothing else can be started. */
export function isInstalling(status: UpdateStatus): boolean {
  return status.phase === "downloading" || status.phase === "installing";
}

/** One line telling the user where the update stands. */
export function describeUpdate(status: UpdateStatus): string {
  switch (status.phase) {
    case "checking":
      return "Checking for updates…";
    case "up_to_date":
      return "You have the latest version.";
    case "available":
      return `Version ${status.available_version} is available.`;
    case "downloading":
      return status.progress_percent === null
        ? "Downloading the update…"
        : `Downloading the update: ${status.progress_percent}%`;
    case "installing":
      return "Installing. The app will restart.";
    case "check_failed":
      return "Could not check for updates. Try again later.";
    case "install_failed":
      return `Could not install version ${status.available_version}. Try again, or download it from GitHub.`;
    default:
      return "Not checked yet.";
  }
}

interface UpdateBannerProps {
  status: UpdateStatus | null;
  onInstall: () => void;
  onDismiss: () => void;
}

/** Band under the status band, shown while a newer version is on offer. */
export function UpdateBanner({ status, onInstall, onDismiss }: UpdateBannerProps) {
  if (!status || !status.available_version || status.dismissed) return null;

  const installing = isInstalling(status);
  // A failed re-check does not take the known update away.
  const text =
    status.phase === "check_failed" || status.phase === "checking"
      ? `Version ${status.available_version} is available.`
      : describeUpdate(status);

  return (
    <div
      className="shrink-0 flex flex-wrap items-center justify-between gap-x-3 gap-y-2 px-4 py-2.5 bg-green-accent text-ink-dark"
      style={{ borderBottom: "3px solid var(--neo-border-color)" }}
    >
      <div className="flex items-center gap-2 min-w-0 text-[13px] font-bold">
        <CircleArrowUp size={18} strokeWidth={2.75} className="shrink-0" aria-hidden />
        <span role="status">{text}</span>
      </div>
      {!installing && (
        <div className="flex gap-2 shrink-0 ml-auto">
          <button
            className="px-2.5 py-1 neo-border-2 neo-press bg-primary text-white text-[12px] font-extrabold font-display uppercase disabled:opacity-50"
            style={{ borderRadius: "4px" }}
            onClick={onInstall}
            disabled={status.phase === "checking"}
          >
            Update now
          </button>
          <button
            className="px-2.5 py-1 neo-border-2 neo-press bg-surface-black text-ink text-[12px] font-extrabold font-display uppercase disabled:opacity-50"
            style={{ borderRadius: "4px" }}
            onClick={onDismiss}
            disabled={status.phase === "checking"}
          >
            Later
          </button>
        </div>
      )}
    </div>
  );
}
