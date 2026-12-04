import { expect, test } from "bun:test";
import { getBandState } from "../src/utils/bandState";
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
  installed_browsers: ["chrome"],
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

test("Browser Mode connects after an account and tab are selected", () => {
  expect(getBandState(true, "Disconnected", disconnected, true, browser({
    connected_browsers: ["chrome"],
    active_browser: "chrome",
    target_tab_id: 42,
  }))).toBe("connecting");
});

test("Desktop Mode keeps its existing waiting and disconnected states", () => {
  expect(getBandState(true, "WaitingDiscord", disconnected)).toBe("connecting");
  expect(getBandState(true, "Disconnected", disconnected)).toBe("disconnected");
});