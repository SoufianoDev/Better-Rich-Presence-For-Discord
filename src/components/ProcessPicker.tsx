import { Search } from "lucide-react";
import { useState } from "react";
import APP_CATALOG_JSON from "../../apps.json";
import { AppDefinition } from "../apps/app-types";
import { AppRule } from "../types";
import { AppIcon } from "./AppIcon";

const appCatalog = APP_CATALOG_JSON as AppDefinition[];

const categories: Record<string, string> = {
  editor: "IDEs & Editors",
  developer: "Developer Tools",
  browser: "Browsers",
  communication: "Communication",
  design: "Design",
  productivity: "Productivity",
  database: "Database",
  security: "Security",
  media: "Media",
  data: "Data & Analytics",
};

const categoryOrder = [
  "editor",
  "developer",
  "browser",
  "communication",
  "design",
  "productivity",
  "database",
  "security",
  "media",
  "data",
];

function normalizeExecutable(value: string) {
  return value.trim().toLowerCase().replace(/\.exe$/, "");
}

function appExecutables(app: AppDefinition) {
  return [...new Set([
    ...app.executables,
    ...(app.linux_executables ?? []),
  ])].filter(Boolean);
}

function preferredExecutable(app: AppDefinition) {
  const executables = appExecutables(app);
  const isWindows = /Windows/i.test(navigator.userAgent);
  if (isWindows) {
    return executables.find((exe) => exe.toLowerCase().endsWith(".exe")) ?? executables[0] ?? app.id;
  }
  return app.linux_executables?.[0]
    ?? executables.find((exe) => !exe.toLowerCase().endsWith(".exe"))
    ?? executables[0]
    ?? app.id;
}

function alreadyAdded(app: AppDefinition, rules: AppRule[]) {
  const aliases = new Set(appExecutables(app).map(normalizeExecutable));
  aliases.add(normalizeExecutable(app.id));
  return rules.some((rule) => aliases.has(normalizeExecutable(rule.process_name)));
}

interface ProcessPickerProps {
  onClose: () => void;
  onSelect: (app: { process_name: string; display_name: string }) => void;
  existingRules: AppRule[];
}

export function ProcessPicker({
  onClose,
  onSelect,
  existingRules,
}: ProcessPickerProps) {
  const [search, setSearch] = useState("");
  const query = search.trim().toLowerCase();
  const filteredApps = appCatalog.filter((app) => {
    if (!query) return true;
    return [
      app.name,
      app.id,
      ...appExecutables(app),
    ].some((value) => value.toLowerCase().includes(query));
  });
  const groupedApps = categoryOrder
    .map((category) => ({
      category,
      apps: filteredApps.filter((app) => app.category === category),
    }))
    .filter((group) => group.apps.length > 0);

  return (
    <div
      className="fixed inset-0 bg-black/70 flex items-start justify-center pt-[10vh] px-4 z-50"
      style={{ animation: "neo-bounce-in 0.15s ease-out" }}
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
      onKeyDown={(event) => {
        if (event.key === "Escape") onClose();
      }}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-label="Add a supported app"
        className="bg-surface-indigo w-full max-w-[560px] flex flex-col overflow-hidden neo-card neo-shadow-heavy"
        style={{ borderRadius: "12px" }}
      >
        <div
          className="relative bg-primary"
          style={{ borderBottom: "3px solid var(--neo-border-color)" }}
        >
          <span className="absolute left-4 top-1/2 -translate-y-1/2 text-white/70 flex items-center pointer-events-none">
            <Search size={20} />
          </span>
          <input
            type="search"
            aria-label="Search supported apps"
            placeholder="Search supported apps"
            autoFocus
            value={search}
            onChange={(event) => setSearch(event.target.value)}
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
        <div className="max-h-[430px] overflow-y-auto flex flex-col p-3 gap-3">
          {groupedApps.length > 0 ? groupedApps.map(({ category, apps }) => (
            <section key={category} className="flex flex-col gap-1.5">
              <h3 className="px-1 text-[11px] font-extrabold uppercase tracking-wider text-muted-ink font-display">
                {categories[category] ?? category}
              </h3>
              <div className="grid grid-cols-1 sm:grid-cols-2 gap-1.5">
                {apps.map((app) => {
                  const added = alreadyAdded(app, existingRules);
                  const executable = preferredExecutable(app);
                  return (
                    <button
                      key={app.id}
                      onClick={() => !added && onSelect({
                        process_name: executable,
                        display_name: app.name,
                      })}
                      disabled={added}
                      className={`flex min-w-0 items-center gap-3 px-3 py-2.5 text-left transition-all group neo-border-2 ${
                        added
                          ? "opacity-40 cursor-not-allowed bg-transparent"
                          : "hover:bg-primary/15 cursor-pointer neo-press bg-surface-onyx/30"
                      }`}
                      style={{
                        borderRadius: "6px",
                        boxShadow: added ? "none" : "3px 3px 0 var(--neo-shadow-color)",
                      }}
                    >
                      <AppIcon
                        name={app.id}
                        className="w-8 h-8 object-contain neo-border-2 shrink-0"
                        size={32}
                      />
                      <span className="flex-1 min-w-0">
                        <span className="block font-bold text-ink text-sm truncate font-display">
                          {app.name}
                        </span>
                        <span className="block text-[10px] text-muted-ink font-mono truncate">
                          {executable}
                        </span>
                      </span>
                      <span className="text-[10px] font-extrabold uppercase text-muted-ink">
                        {added ? "Added" : "Add"}
                      </span>
                    </button>
                  );
                })}
              </div>
            </section>
          )) : (
            <div className="text-center py-10 px-4 flex flex-col items-center">
              <Search size={32} className="mb-2 text-muted-ink" />
              <p className="text-[13px] text-muted-ink">No supported app matches your search.</p>
            </div>
          )}
        </div>
        <div
          className="px-4 py-2 flex justify-between items-center text-[11px] text-muted-ink font-display font-bold uppercase bg-surface-black"
          style={{ borderTop: "3px solid var(--neo-border-color)" }}
        >
          <span>{appCatalog.length} supported apps</span>
          <span>{filteredApps.length} shown</span>
        </div>
      </div>
    </div>
  );
}
