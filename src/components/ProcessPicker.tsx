import { invoke } from "@tauri-apps/api/core";
import { Search } from "lucide-react";
import { useEffect, useState } from "react";
import APP_CATALOG_JSON from "../../apps.json";
import { AppDefinition } from "../apps/app-types";
import { AppRule } from "../types";
import { AppIcon } from "./AppIcon";

const appCatalog = APP_CATALOG_JSON as AppDefinition[];

/** The catalog name for a known executable (e.g. `code` → `Visual Studio Code`). */
function catalogName(processName: string): string | undefined {
  const exe = processName.toLowerCase();
  return appCatalog.find(
    (app) =>
      app.executables.includes(exe) || (app.linux_executables?.includes(exe) ?? false),
  )?.name;
}

/** Names a running process after its catalog app so it can be found by that name. */
function withCatalogName(proc: { process_name: string; display_name: string }) {
  return { ...proc, display_name: catalogName(proc.process_name) ?? proc.display_name };
}

interface ProcessPickerProps {
  onClose: () => void;
  onSelect: (proc: { process_name: string; display_name: string }) => void;
  existingRules: AppRule[];
}

export function ProcessPicker({
  onClose,
  onSelect,
  existingRules,
}: ProcessPickerProps) {
  const [pickerSearch, setPickerSearch] = useState("");
  const [systemProcesses, setSystemProcesses] = useState<
    { process_name: string; display_name: string }[]
  >([]);
  const [loadingProcesses, setLoadingProcesses] = useState(false);

  useEffect(() => {
    let mounted = true;
    (async () => {
      try {
        setLoadingProcesses(true);
        const procs = await invoke<
          { process_name: string; display_name: string }[]
        >("get_running_processes");
        if (!mounted) return;
        const unique = Array.from(
          new Map(procs.map((p) => [p.process_name, withCatalogName(p)])).values(),
        );
        unique.sort((a, b) => a.display_name.localeCompare(b.display_name));
        setSystemProcesses(unique);
      } catch (err) {
        console.error("Failed to load running processes:", err);
        if (mounted) setSystemProcesses([]);
      }
      // No `finally`: the React Compiler cannot compile try/finally yet.
      if (mounted) setLoadingProcesses(false);
    })();
    return () => {
      mounted = false;
    };
  }, []);

  const filteredProcesses = systemProcesses.filter(
    (p) =>
      p.display_name.toLowerCase().includes(pickerSearch.toLowerCase()) ||
      p.process_name.toLowerCase().includes(pickerSearch.toLowerCase()),
  );

  return (
    <div
      className="fixed inset-0 bg-black/70 flex items-start justify-center pt-[10vh] px-4 z-50"
      style={{ animation: "neo-bounce-in 0.15s ease-out" }}
      onMouseDown={(e) => {
        // Close only on a click on the backdrop itself, not inside the dialog.
        if (e.target === e.currentTarget) onClose();
      }}
      onKeyDown={(e) => {
        if (e.key === "Escape") onClose();
      }}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-label="Add an app"
        className="bg-surface-indigo w-full max-w-[500px] flex flex-col overflow-hidden neo-card neo-shadow-heavy"
        style={{ borderRadius: "12px" }}
      >
        {/* Search Header */}
        <div
          className="relative bg-primary"
          style={{ borderBottom: "3px solid var(--neo-border-color)" }}
        >
          <span className="absolute left-4 top-1/2 -translate-y-1/2 text-white/70 flex items-center pointer-events-none">
            <Search size={20} />
          </span>
          <input
            type="text"
            aria-label="Search running apps"
            placeholder="Search running apps"
            autoFocus
            value={pickerSearch}
            onChange={(e) => setPickerSearch(e.target.value)}
            className="w-full bg-transparent text-white text-base pl-12 pr-14 py-4 focus:outline-none placeholder:text-white/60 font-display font-bold"
          />
          <button
            onClick={onClose}
            className="absolute right-3 top-1/2 -translate-y-1/2 neo-btn bg-surface-black text-white px-2 py-1 text-[11px]"
            style={{ borderRadius: "4px" }}
            title="Close (Esc)"
            aria-label="Close"
          >
            Esc
          </button>
        </div>
        {/* Process List */}
        <div className="max-h-[350px] overflow-y-auto flex flex-col">
          {loadingProcesses ? (
            <div className="flex flex-col items-center justify-center py-10 gap-3">
              {/* Chunky spinning square */}
              <div
                className="w-6 h-6 neo-border-2 bg-primary"
                style={{ animation: "neo-spin 0.8s linear infinite" }}
              />
              <span className="text-[12px] text-muted-ink font-display font-bold uppercase">
                Looking for running apps…
              </span>
            </div>
          ) : filteredProcesses.length > 0 ? (
            <div className="p-2 flex flex-col gap-1">
              {filteredProcesses.map((p) => {
                const isAlreadyAdded = existingRules.some(
                  (r) => r.process_name === p.process_name,
                );
                return (
                  <button
                    key={p.process_name}
                    onClick={() => !isAlreadyAdded && onSelect(p)}
                    disabled={isAlreadyAdded}
                    className={`flex items-center gap-3 px-3 py-2.5 text-left transition-all group neo-border-2 ${
                      isAlreadyAdded
                        ? "opacity-40 cursor-not-allowed bg-transparent"
                        : "hover:bg-primary/15 cursor-pointer neo-press bg-surface-onyx/30"
                    }`}
                    style={{
                      borderRadius: "6px",
                      boxShadow: isAlreadyAdded
                        ? "none"
                        : "3px 3px 0 var(--neo-shadow-color)",
                    }}
                  >
                    <AppIcon
                      name={p.process_name}
                      className="w-8 h-8 object-contain neo-border-2"
                      size={32}
                    />
                    <div className="flex-1 min-w-0">
                      <div className="font-bold text-ink text-sm truncate font-display">
                        {p.display_name}
                      </div>
                      <div className="text-[10px] text-muted-ink font-mono truncate">
                        {p.process_name}
                      </div>
                    </div>
                    <div>
                      {isAlreadyAdded ? (
                        <span className="text-[11px] font-extrabold text-green-accent flex items-center gap-1 font-display uppercase">
                          <span aria-hidden>✓</span> Added
                        </span>
                      ) : (
                        <span
                          className="text-[11px] font-extrabold text-ink opacity-0 group-hover:opacity-100 group-focus-visible:opacity-100 transition-opacity px-2 py-1 neo-border-2 bg-primary font-display uppercase"
                          style={{ borderRadius: "4px" }}
                        >
                          Add
                        </span>
                      )}
                    </div>
                  </button>
                );
              })}
            </div>
          ) : (
            <div className="text-center py-10 px-4 flex flex-col items-center">
              <Search size={32} className="mb-2 text-muted-ink" />
              <p className="text-[13px] text-muted-ink">
                No running app matches your search.
              </p>
            </div>
          )}
        </div>
        {/* Footer */}
        <div
          className="px-4 py-2 flex justify-between items-center text-[11px] text-muted-ink font-display font-bold uppercase bg-surface-black"
          style={{ borderTop: "3px solid var(--neo-border-color)" }}
        >
          <span>Apps running now</span>
          <span>{systemProcesses.length} found</span>
        </div>
      </div>
    </div>
  );
}
