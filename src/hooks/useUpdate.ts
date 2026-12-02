import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { UpdateStatus } from "../types";

async function run(command: string) {
  try {
    await invoke(command);
  } catch (error) {
    console.error(`Update command ${command} failed:`, error);
  }
}

/** Update state from the backend, and the actions the user can take on it. */
export function useUpdate() {
  const [status, setStatus] = useState<UpdateStatus | null>(null);

  useEffect(() => {
    let mounted = true;
    const show = (next: UpdateStatus) => {
      if (mounted) setStatus(next);
    };

    // Listen first, so a change during the initial fetch is not missed.
    const unlistenPromise = listen<UpdateStatus>("update-status-changed", (event) =>
      show(event.payload),
    );
    unlistenPromise
      .then(() => invoke<UpdateStatus>("get_update_status"))
      .then(show)
      .catch((error) => console.error("Failed to load update status:", error));

    return () => {
      mounted = false;
      unlistenPromise.then((unlisten) => unlisten());
    };
  }, []);

  return {
    status,
    check: () => run("check_for_updates"),
    install: () => run("install_update"),
    dismiss: () => run("dismiss_update"),
  };
}
