import { BrowserBridgeStatus, ConnectionInfo, PresenceState } from "../types";

export type BandState =
  | "off"
  | "paused"
  | "live"
  | "connecting"
  | "browser-waiting"
  | "browser-no-account"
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
  if (
    connection.connected ||
    presenceState === "Connected" ||
    presenceState === "Updating"
  ) {
    return "live";
  }
  if (browserModeEnabled) {
    if (!browserStatus || browserStatus.connected_browsers.length === 0) {
      return "browser-waiting";
    }
    if (browserStatus.active_browser === null || browserStatus.target_tab_id === null) {
      return "browser-no-account";
    }
    return "connecting";
  }
  if (presenceState === "WaitingDiscord") return "connecting";
  return "disconnected";
}