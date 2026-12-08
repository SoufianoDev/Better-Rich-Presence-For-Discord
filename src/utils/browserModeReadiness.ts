import type { BrowserBridgeStatus } from "../types";

export type BrowserModeReadiness =
  | "connection-missing"
  | "desktop-disconnected"
  | "target-missing"
  | "account-mismatch"
  | "account-unverified"
  | "ready";

/**
 * Browser Mode must not activate until the extension has a live connection,
 * a selected Discord Web tab, and a verified match with the Desktop account.
 */
export function getBrowserModeReadiness(
  status: BrowserBridgeStatus | null,
  desktopConnected: boolean,
): BrowserModeReadiness {
  if (!status || status.connected_browsers.length === 0) {
    return "connection-missing";
  }

  if (!status.active_browser || status.target_tab_id === null) {
    return "target-missing";
  }

  if (!desktopConnected) {
    return "desktop-disconnected";
  }

  if (status.account_matches_desktop === false) {
    return "account-mismatch";
  }

  if (status.account_matches_desktop !== true) {
    return "account-unverified";
  }

  return "ready";
}

export function getBrowserModeReadinessMessage(
  readiness: BrowserModeReadiness,
): string {
  switch (readiness) {
    case "connection-missing":
      return "The extension is not connected. Open the supported browser, enable the extension, and check again.";
    case "desktop-disconnected":
      return "Discord Desktop is not connected yet. Open Discord Desktop, sign in to the account you want to use, and check again.";
    case "target-missing":
      return "The extension is connected, but no Discord Web account is selected. Choose the intended Discord Web tab in the extension popup, select Use this account, and check again.";
    case "account-mismatch":
      return "The selected Discord Web account does not match the account signed in to Discord Desktop. Sign in to the same account in both, select the browser tab again, and check again.";
    case "account-unverified":
      return "The Discord Desktop account is not verified yet. Keep Discord Desktop open and signed in, then check again.";
    case "ready":
      return "";
  }
}
