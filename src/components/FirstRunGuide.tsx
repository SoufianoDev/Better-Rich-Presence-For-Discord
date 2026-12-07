import {
  ArrowLeft,
  ArrowRight,
  Check,
  Copy,
  ExternalLink,
  IdCard,
  Monitor,
  ShieldCheck,
  Sparkles,
} from "lucide-react";
import { useEffect, useRef, useState } from "react";

const DEVELOPER_PORTAL_URL = "https://discord.com/developers/applications";

const STEPS = ["Welcome", "Discord", "Application ID", "Ready"];

interface FirstRunGuideProps {
  onComplete: () => Promise<void>;
}

const primaryButton =
  "neo-btn inline-flex items-center justify-center gap-2 rounded-md bg-primary px-4 py-2.5 text-[12px] font-extrabold uppercase tracking-wide text-white disabled:cursor-not-allowed disabled:opacity-50";

const secondaryButton =
  "neo-btn inline-flex items-center justify-center gap-2 rounded-md bg-surface-indigo px-4 py-2.5 text-[12px] font-extrabold uppercase tracking-wide text-ink disabled:cursor-not-allowed disabled:opacity-50";

export function FirstRunGuide({ onComplete }: FirstRunGuideProps) {
  const [step, setStep] = useState(0);
  const [isSaving, setIsSaving] = useState(false);
  const [saveError, setSaveError] = useState<string | null>(null);
  const [copyMessage, setCopyMessage] = useState("Copy portal address");
  const dialogRef = useRef<HTMLElement>(null);
  const primaryActionRef = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    primaryActionRef.current?.focus();
  }, []);

  const finish = async () => {
    if (isSaving) return;

    setIsSaving(true);
    setSaveError(null);

    try {
      await onComplete();
    } catch {
      setSaveError("Could not save your setup. Please try again.");
      setIsSaving(false);
      return;
    }

    setIsSaving(false);
  };

  const goNext = () => {
    if (step === STEPS.length - 1) {
      void finish();
      return;
    }
    setStep((current) => current + 1);
  };

  const goBack = () => {
    setStep((current) => Math.max(0, current - 1));
  };

  const copyPortalAddress = async () => {
    const clipboard = navigator.clipboard;
    if (!clipboard) {
      setCopyMessage("Copy unavailable in this environment");
      return;
    }

    try {
      await clipboard.writeText(DEVELOPER_PORTAL_URL);
      setCopyMessage("Address copied");
    } catch {
      setCopyMessage("Copy failed — use the link above");
    }
  };

  const handleDialogKeyDown = (event: React.KeyboardEvent<HTMLElement>) => {
    if (event.key === "Escape") {
      event.preventDefault();
      void finish();
      return;
    }

    if (event.key !== "Tab") return;

    const focusable = dialogRef.current?.querySelectorAll<HTMLElement>(
      'button:not([disabled]), a[href]',
    );
    if (!focusable?.length) return;

    const first = focusable[0];
    const last = focusable[focusable.length - 1];

    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
  };

  return (
    <div className="fixed inset-0 z-[100] flex items-center justify-center bg-black/80 p-4">
      <section
        ref={dialogRef}
        role="dialog"
        aria-modal="true"
        aria-labelledby="first-run-title"
        aria-describedby="first-run-description"
        onKeyDown={handleDialogKeyDown}
        className="flex max-h-[calc(100vh-32px)] w-full max-w-[520px] flex-col overflow-y-auto bg-surface-indigo p-5 text-ink neo-border neo-shadow"
        style={{ borderRadius: "10px" }}
      >
        <div className="mb-4 flex items-center gap-3">
          <div
            className="flex h-11 w-11 shrink-0 items-center justify-center bg-primary text-white neo-border-2"
            style={{ borderRadius: "8px" }}
          >
            <Sparkles size={22} aria-hidden />
          </div>
          <div className="min-w-0">
            <p className="text-[11px] font-extrabold uppercase tracking-[0.16em] text-muted-ink">
              First-time setup
            </p>
            <h2 id="first-run-title" className="text-[18px] font-extrabold">
              Welcome to Better Rich Presence
            </h2>
          </div>
        </div>

        <div className="mb-5 grid grid-cols-4 gap-1.5" aria-label="Setup progress">
          {STEPS.map((label, index) => (
            <div key={label} className="flex flex-col gap-1">
              <span
                className={`h-1.5 rounded-full ${
                  index <= step ? "bg-primary" : "bg-surface-black"
                }`}
              />
              <span
                className={`text-[9px] font-bold uppercase tracking-wide ${
                  index === step ? "text-ink" : "text-muted-ink"
                }`}
              >
                {label}
              </span>
            </div>
          ))}
        </div>

        <div id="first-run-description" className="min-h-[260px]">
          {step === 0 && (
            <div className="flex flex-col gap-4">
              <div className="flex items-center gap-2 text-primary">
                <Sparkles size={18} aria-hidden />
                <span className="text-[12px] font-extrabold uppercase tracking-wider">
                  Your Discord activity, automatically
                </span>
              </div>
              <p className="text-[14px] leading-relaxed text-ink">
                Better Rich Presence detects the applications you use and
                displays your activity on your Discord profile.
              </p>
              <div className="neo-card flex items-start gap-3 bg-surface-black p-3">
                <Monitor className="mt-0.5 shrink-0 text-primary" size={20} aria-hidden />
                <div className="flex flex-col gap-1">
                  <span className="text-[13px] font-bold text-ink">
                    Desktop Mode is ready by default
                  </span>
                  <span className="text-[12px] leading-relaxed text-muted-ink">
                    You can start with the normal desktop experience. No browser
                    extension or extra setup is needed.
                  </span>
                </div>
              </div>
            </div>
          )}

          {step === 1 && (
            <div className="flex flex-col gap-4">
              <div className="flex items-center gap-2 text-primary">
                <ShieldCheck size={18} aria-hidden />
                <span className="text-[12px] font-extrabold uppercase tracking-wider">
                  Connect to Discord Desktop
                </span>
              </div>
              <p className="text-[14px] leading-relaxed text-ink">
                Keep the Discord desktop application running and signed in.
                Better Rich Presence communicates with it locally to publish
                your activity.
              </p>
              <div className="neo-card flex flex-col gap-2 bg-surface-black p-3">
                <p className="text-[12px] font-bold text-ink">
                  You do not need to:
                </p>
                <ul className="flex flex-col gap-1.5 text-[12px] leading-relaxed text-muted-ink">
                  <li>• Share your Discord password.</li>
                  <li>• Provide a Bot Token or Client Secret.</li>
                  <li>• Sign in to Discord through Better Rich Presence.</li>
                </ul>
              </div>
            </div>
          )}

          {step === 2 && (
            <div className="flex flex-col gap-3">
              <div className="flex items-center gap-2 text-primary">
                <IdCard size={18} aria-hidden />
                <span className="text-[12px] font-extrabold uppercase tracking-wider">
                  Discord Application ID
                </span>
              </div>
              <div className="neo-card flex flex-col gap-1 bg-surface-black p-3">
                <span className="text-[13px] font-bold text-green-accent">
                  No setup required
                </span>
                <p className="text-[12px] leading-relaxed text-muted-ink">
                  Official releases are configured with the Application ID
                  supplied for this build. You can start using the app without
                  creating an application or entering an ID.
                </p>
                <p className="text-[11px] leading-relaxed text-muted-ink">
                  Local development builds may not include a configured ID. If
                  you're running one and Discord cannot connect, you can use an
                  Application ID you own in Settings → Discord.
                </p>
              </div>
              <div className="flex flex-col gap-2">
                <p className="text-[13px] font-bold text-ink">
                  Prefer to use an application you control?
                </p>
                <p className="text-[11px] leading-relaxed text-muted-ink">
                  You can replace the ID configured for this build with one
                  from your own Discord application. This lets you use an
                  application identity that you manage.
                </p>
                <ol className="list-inside list-decimal space-y-1 text-[12px] leading-relaxed text-muted-ink">
                  <li>Open Discord Developer Portal.</li>
                  <li>Create an application or select one you own.</li>
                  <li>Open General Information and copy Application ID.</li>
                  <li>In Settings → Discord, enable Use my own Discord Application ID and paste it.</li>
                </ol>
                <div className="flex flex-wrap items-center gap-2">
                  <a
                    href={DEVELOPER_PORTAL_URL}
                    target="_blank"
                    rel="noreferrer"
                    className="inline-flex items-center gap-1.5 text-[12px] font-bold text-link underline underline-offset-2"
                  >
                    Open Discord Developer Portal
                    <ExternalLink size={13} aria-hidden />
                  </a>
                  <button
                    type="button"
                    className="inline-flex items-center gap-1.5 text-[11px] font-bold text-muted-ink underline underline-offset-2"
                    onClick={copyPortalAddress}
                  >
                    <Copy size={12} aria-hidden />
                    {copyMessage}
                  </button>
                </div>
                <p className="text-[11px] leading-relaxed text-muted-ink">
                  Your Application ID is saved in this installation's local
                  settings. Discord classifies Application IDs as developer
                  credentials, so keep your own ID confidential and never
                  commit it to source control. Only the numeric ID is needed;
                  never enter a Bot Token, Client Secret, or account token.
                </p>
                <a
                  href="https://support-dev.discord.com/hc/en-us/articles/8562894815383-Discord-Developer-Terms-of-Service"
                  target="_blank"
                  rel="noreferrer"
                  className="text-[11px] font-semibold text-link underline underline-offset-2"
                >
                  Read Discord's Developer Terms
                </a>
              </div>
            </div>
          )}

          {step === 3 && (
            <div className="flex flex-col gap-4">
              <div className="flex items-center gap-2 text-green-accent">
                <Check size={18} aria-hidden />
                <span className="text-[12px] font-extrabold uppercase tracking-wider">
                  You're ready
                </span>
              </div>
              <p className="text-[14px] leading-relaxed text-ink">
                That's all you need to get started with Desktop Mode. You can
                change your preferences and configure your own Application ID
                later in Settings.
              </p>
              <div className="neo-card flex flex-col gap-1 bg-surface-black p-3">
                <span className="text-[13px] font-bold text-ink">
                  Browser Mode is optional
                </span>
                <span className="text-[12px] leading-relaxed text-muted-ink">
                  It is an experimental feature and requires a separate browser
                  extension. You can explore it later; this guide does not
                  install or enable it.
                </span>
              </div>
            </div>
          )}
        </div>

        {saveError && (
          <p role="alert" className="mt-3 text-[12px] font-semibold text-danger">
            {saveError}
          </p>
        )}

        <div className="mt-5 flex flex-wrap items-center justify-between gap-2 border-t-2 border-black/40 pt-4">
          <button
            type="button"
            className="text-[11px] font-bold text-muted-ink underline underline-offset-2 disabled:opacity-50"
            onClick={() => void finish()}
            disabled={isSaving}
          >
            Skip guide
          </button>

          <div className="ml-auto flex items-center gap-2">
            {step > 0 && (
              <button
                type="button"
                className={secondaryButton}
                onClick={goBack}
                disabled={isSaving}
              >
                <ArrowLeft size={14} aria-hidden />
                Back
              </button>
            )}
            <button
              ref={primaryActionRef}
              type="button"
              className={primaryButton}
              onClick={goNext}
              disabled={isSaving}
            >
              {isSaving ? "Saving…" : step === STEPS.length - 1 ? "Get started" : "Continue"}
              {step === STEPS.length - 1 ? (
                <Check size={14} aria-hidden />
              ) : (
                <ArrowRight size={14} aria-hidden />
              )}
            </button>
          </div>
        </div>
      </section>
    </div>
  );
}
