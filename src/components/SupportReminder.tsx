import { ExternalLink, Star } from "lucide-react";

interface SupportReminderProps {
  onMaybeLater: () => void;
  onDismiss: () => void;
}

const links = {
  originalProfile: "https://github.com/Joao-Camilo-Mallmann",
  originalRepository: "https://github.com/Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord",
  contributorProfile: "https://github.com/SoufianoDev",
  extensionRepository: "https://github.com/SoufianoDev/Discord-Web-Rich-Presence-Extension",
};

export function SupportReminder({
  onMaybeLater,
  onDismiss,
}: SupportReminderProps) {
  return (
    <aside
      aria-label="Support the developers"
      className="mb-4 flex flex-col gap-2 rounded-lg border-2 border-[var(--neo-border-color)] bg-surface-indigo p-3 neo-shadow-sm"
    >
      <div className="flex flex-col gap-1">
        <p className="text-[12px] font-extrabold uppercase tracking-wide text-ink">
          Enjoying Better Rich Presence?
        </p>
        <p className="text-[11px] leading-relaxed text-muted-ink">
          This open-source project is built by its original maintainer and
          contributors. You can support their work on GitHub.
        </p>
      </div>

      <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
        <a
          href={links.originalRepository}
          target="_blank"
          rel="noreferrer"
          className="inline-flex items-center gap-1.5 text-[11px] font-bold text-link underline underline-offset-2"
        >
          <Star size={12} aria-hidden />
          Star the original project
          <ExternalLink size={10} aria-hidden />
        </a>
        <a
          href={links.contributorProfile}
          target="_blank"
          rel="noreferrer"
          className="inline-flex items-center gap-1.5 text-[11px] font-bold text-link underline underline-offset-2"
        >
          Follow SoufianoDev
          <ExternalLink size={10} aria-hidden />
        </a>
      </div>

      <div className="flex flex-wrap items-center justify-between gap-2 border-t border-white/10 pt-2">
        <a
          href={links.originalProfile}
          target="_blank"
          rel="noreferrer"
          className="text-[10px] font-semibold text-muted-ink underline underline-offset-2"
        >
          João Camilo Mallmann · Original creator
        </a>
        <a
          href={links.extensionRepository}
          target="_blank"
          rel="noreferrer"
          className="text-[10px] font-semibold text-muted-ink underline underline-offset-2"
        >
          Browser extension repository
        </a>
        <div className="ml-auto flex items-center gap-3">
          <button
            type="button"
            className="text-[10px] font-semibold text-muted-ink underline underline-offset-2"
            onClick={onMaybeLater}
          >
            Maybe later
          </button>
          <button
            type="button"
            className="text-[10px] font-semibold text-muted-ink underline underline-offset-2"
            onClick={onDismiss}
          >
            Don't show again
          </button>
        </div>
      </div>
    </aside>
  );
}
