import { expect, test } from "bun:test";
import { getBandState } from "../src/utils/bandState";
import { getBrowserModeReadiness } from "../src/utils/browserModeReadiness";
import type { BrowserBridgeStatus, ConnectionInfo } from "../src/types";

const disconnected: ConnectionInfo = {
  connected: false,
  state: "Disconnected",
  last_error: null,
  reconnect_attempts: 0,
};

const connected: ConnectionInfo = {
  ...disconnected,
  connected: true,
  state: "Connected",
};

const browser = (overrides: Partial<BrowserBridgeStatus> = {}): BrowserBridgeStatus => ({
  enabled: true,
  connected_browsers: [],
  active_browser: null,
  target_tab_id: null,
  account_name: null,
  account_username: null,
  account_avatar_url: null,
  account_matches_desktop: null,
  tab_title: null,
  tab_visible: null,
  tab_focused: null,
  selected_at: null,
  last_error: null,
  activity_published: false,
  publish_error: null,
  protocol_version: 2,
  installed_browsers: ["chrome"],
  ...overrides,
});

const selected = (overrides: Partial<BrowserBridgeStatus> = {}) =>
  browser({
    connected_browsers: ["chrome"],
    active_browser: "chrome",
    target_tab_id: 42,
    account_name: "Soufiano",
    account_username: "soufiano_dev",
    account_avatar_url: "https://cdn.discordapp.com/avatars/1/hash.png",
    ...overrides,
  });

test("sharing off wins over every other state", () => {
  expect(getBandState(false, "Connected", connected)).toBe("off");
});

test("a game pause wins over a live connection", () => {
  expect(getBandState(true, "PausedByGame", connected)).toBe("paused");
});

test("a connected transport shows live", () => {
  expect(getBandState(true, "Disconnected", connected)).toBe("live");
  expect(getBandState(true, "Connected", disconnected)).toBe("live");
});

test("Browser Mode waits for the extension when no browser is connected", () => {
  expect(getBandState(true, "Disconnected", disconnected, true, null)).toBe("browser-waiting");
  expect(getBandState(true, "Disconnected", disconnected, true, browser())).toBe("browser-waiting");
});

test("Browser Mode asks for an account when the extension is connected without a target", () => {
  expect(getBandState(true, "Disconnected", disconnected, true, browser({
    connected_browsers: ["chrome"],
  }))).toBe("browser-no-account");
});

test("Browser Mode waits for Desktop RPC before trying to verify account identity", () => {
  expect(getBandState(true, "Disconnected", disconnected, true, selected())).toBe(
    "connecting",
  );
});

test("Browser Mode verifies the account after Desktop RPC is ready", () => {
  expect(getBandState(true, "Connected", connected, true, selected())).toBe(
    "browser-verifying",
  );
});

test("Browser Mode blocks publishing when the Web and Desktop accounts differ", () => {
  expect(
    getBandState(true, "Disconnected", connected, true, selected({
      account_matches_desktop: false,
    })),
  ).toBe("account-mismatch");
});

test("Browser Mode waits for the RPC connection before publishing", () => {
  expect(
    getBandState(true, "Disconnected", disconnected, true, selected({
      account_matches_desktop: true,
      activity_published: true,
    })),
  ).toBe("connecting");
});

test("Browser Mode shows publishing until Discord acknowledges SET_ACTIVITY", () => {
  expect(
    getBandState(true, "Disconnected", connected, true, selected({
      account_matches_desktop: true,
    })),
  ).toBe("browser-publishing");
  expect(
    getBandState(true, "Connected", connected, true, selected({
      account_matches_desktop: true,
      activity_published: false,
    })),
  ).toBe("browser-publishing");
});

test("Browser Mode shows live only after Discord RPC acknowledges the activity", () => {
  expect(
    getBandState(true, "Disconnected", connected, true, selected({
      account_matches_desktop: true,
      activity_published: true,
    })),
  ).toBe("live");
});

test("Browser Mode exposes a failed Discord activity response instead of claiming live", () => {
  expect(
    getBandState(true, "Disconnected", connected, true, selected({
      account_matches_desktop: true,
      activity_published: false,
      publish_error: "Invalid application",
    })),
  ).toBe("browser-publish-failed");
});

test("Desktop Mode ignores Browser Mode state", () => {
  expect(
    getBandState(true, "Disconnected", disconnected, false, selected({
      account_matches_desktop: true,
    })),
  ).toBe("disconnected");
});

test("Desktop Mode keeps its existing waiting and disconnected states", () => {
  expect(getBandState(true, "WaitingDiscord", disconnected)).toBe("connecting");
  expect(getBandState(true, "Disconnected", disconnected)).toBe("disconnected");
});


test("Browser Mode activation requires a live extension connection", () => {
  expect(getBrowserModeReadiness(null, false)).toBe("connection-missing");
  expect(getBrowserModeReadiness(browser(), true)).toBe("connection-missing");
});

test("Browser Mode activation requires a selected Discord Web account", () => {
  expect(getBrowserModeReadiness(browser({
    connected_browsers: ["chrome"],
  }), true)).toBe("target-missing");
});

test("Browser Mode activation blocks a different Discord account", () => {
  expect(getBrowserModeReadiness(selected({
    account_matches_desktop: false,
  }), true)).toBe("account-mismatch");
});

test("Browser Mode activation waits until the Desktop account can be verified", () => {
  expect(getBrowserModeReadiness(selected({
    account_matches_desktop: null,
  }), true)).toBe("account-unverified");
});

test("Browser Mode activation is ready only for a selected matching account", () => {
  expect(getBrowserModeReadiness(selected({
    account_matches_desktop: true,
  }), true)).toBe("ready");
});


test("Browser Mode activation waits for a live Discord Desktop connection", () => {
  expect(getBrowserModeReadiness(selected({
    account_matches_desktop: true,
  }), false)).toBe("desktop-disconnected");
});
