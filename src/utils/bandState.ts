import { BrowserBridgeStatus, ConnectionInfo, PresenceState } from "../types";

export type BandState =
  | "off"
  | "paused"
  | "live"
  | "connecting"
  | "browser-waiting"
  | "browser-no-account"
  | "browser-verifying"
  | "browser-publishing"
  | "browser-publish-failed"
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
    // The Desktop account cannot be verified until its RPC READY event arrives.
    if (!connection.connected) return "connecting";
    if (browserStatus.account_matches_desktop !== true) {
      return "browser-verifying";
    }
    // The Discord desktop RPC socket is only a prerequisite. "Live" requires
    // a successful SET_ACTIVITY response from Discord for the active target.
    if (browserStatus.publish_error) return "browser-publish-failed";
    return browserStatus.activity_published ? "live" : "browser-publishing";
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