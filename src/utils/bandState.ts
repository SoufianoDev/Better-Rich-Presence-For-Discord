import { BrowserBridgeStatus, ConnectionInfo, PresenceState } from "../types";

export type BandState =
  | "off"
  | "paused"
  | "live"
  | "connecting"
  | "browser-waiting"
  | "browser-no-account"
  | "browser-verifying"
  | "account-mismatch"
  | "disconnected";

/** Reduces sharing, engine, connection, and Browser Mode state to the one state the band shows. */
export function getBandState(
  sharing: boolean,
  presenceState: PresenceState,
  connection: ConnectionInfo,
  browserModeEnabled = false,
  browserStatus: BrowserBridgeStatus | null = null,
): BandState {
  if (!sharing) return "off";
  if (presenceState === "PausedByGame") return "paused";

  if (browserModeEnabled) {
    if (!browserStatus || browserStatus.connected_browsers.length === 0) {
      return "browser-waiting";
    }
    if (browserStatus.active_browser === null || browserStatus.target_tab_id === null) {
      return "browser-no-account";
    }
    if (browserStatus.account_matches_desktop === false) {
      return "account-mismatch";
    }
    if (browserStatus.account_matches_desktop !== true) {
      return "browser-verifying";
    }
    // Connected to the extension is not enough: the activity itself must have
    // reached the Discord desktop client over RPC.
    return connection.connected ? "live" : "connecting";
  }

  if (
    connection.connected ||
    presenceState === "Connected" ||
    presenceState === "Updating"
  ) {
    return "live";
  }
  if (presenceState === "WaitingDiscord") return "connecting";
  return "disconnected";
}