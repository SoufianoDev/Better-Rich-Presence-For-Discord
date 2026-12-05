import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen, UnlistenFn } from "@tauri-apps/api/event";
import { BrowserBridgeStatus } from "../types";

export function useBrowserBridgeStatus() {
  const [status, setStatus] = useState<BrowserBridgeStatus | null>(null);

  const refresh = async () => {
    try {
      const current = await invoke<BrowserBridgeStatus>("get_browser_bridge_status");
      setStatus(current);
      return current;
    } catch (error) {
      console.error("Failed to refresh Browser Mode status:", error);
      return null;
    }
  };

  useEffect(() => {
    let disposed = false;
    let unlisten: UnlistenFn | undefined;

    async function initialize() {
      try {
        const stop = await listen<BrowserBridgeStatus>("browser-bridge-status", (event) => {
          setStatus(event.payload);
        });
        if (disposed) {
          stop();
          return;
        }
        unlisten = stop;
        const current = await invoke<BrowserBridgeStatus>("get_browser_bridge_status");
        if (!disposed) setStatus(current);
      } catch (error) {
        console.error("Failed to read Browser Mode status:", error);
      }
    }

    void initialize();
    return () => {
      disposed = true;
      unlisten?.();
    };
  }, []);

  return { status, refresh };
}
