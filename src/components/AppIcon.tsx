import { Monitor } from "lucide-react";
import { useState } from "react";
import APP_CATALOG_JSON from "../../apps.json";
import { AppDefinition } from "../apps/app-types";

const appCatalog = APP_CATALOG_JSON as AppDefinition[];
const PUBLIC_ICONS_MARKER = "/public/assets/icons/";
const SAFE_ICON_FILE_RE = /^[a-z0-9_-]+\.png$/;

function localIconPath(url: string): string | null {
  const cleanUrl = url.split(/[?#]/)[0];
  if (cleanUrl.endsWith("/public/logo-256.png")) {
    return "/logo-256.png";
  }
  const markerIndex = cleanUrl.indexOf(PUBLIC_ICONS_MARKER);
  if (markerIndex === -1) {
    return null;
  }
  const file = cleanUrl.slice(markerIndex + PUBLIC_ICONS_MARKER.length);
  if (!SAFE_ICON_FILE_RE.test(file)) {
    return null;
  }
  return `/assets/icons/${file}`;
}

interface AppIconProps {
  name: string;
  className?: string;
  size?: number;
}

export function AppIcon({ name, className = "", size = 24 }: AppIconProps) {
  const [errorState, setErrorState] = useState<{
    forName: string;
    stage: "remote" | "failed";
  } | null>(null);

  const activeError =
    errorState && errorState.forName === name ? errorState.stage : null;
  const trimmed = name ? name.trim() : "";

  if (!trimmed || activeError === "failed") {
    return (
      <Monitor
        className={className}
        style={{ width: size, height: size, flexShrink: 0 }}
      />
    );
  }

  let resolvedUrl = trimmed;
  const isHttp = trimmed.startsWith("http://");
  const isSafeUrl = trimmed.startsWith("https://") || trimmed.startsWith("/");

  if (isHttp) {
    return (
      <Monitor
        className={className}
        style={{ width: size, height: size, flexShrink: 0 }}
      />
    );
  }

  if (!isSafeUrl) {
    const app = appCatalog.find(
      (a) => a.id === trimmed || a.executables.includes(trimmed.toLowerCase()) || (a.linux_executables?.includes(trimmed.toLowerCase()) ?? false),
    );
    if (app && app.icon_url) {
      resolvedUrl = app.icon_url;
    } else {
      return (
        <Monitor
          className={className}
          style={{ width: size, height: size, flexShrink: 0 }}
        />
      );
    }
  }

  const localPath = localIconPath(resolvedUrl);
  const hasRemoteFallback =
    resolvedUrl.startsWith("https://") && resolvedUrl !== localPath;

  let imgSrc = resolvedUrl;
  if (localPath && activeError !== "remote") {
    imgSrc = localPath;
  } else if (!localPath && !resolvedUrl.startsWith("https://") && !resolvedUrl.startsWith("/")) {
    return (
      <Monitor
        className={className}
        style={{ width: size, height: size, flexShrink: 0 }}
      />
    );
  }

  const handleError = () => {
    if (localPath && activeError !== "remote" && hasRemoteFallback) {
      setErrorState({ forName: name, stage: "remote" });
    } else {
      setErrorState({ forName: name, stage: "failed" });
    }
  };

  return (
    <img
      src={imgSrc}
      alt=""
      className={className}
      style={{ width: size, height: size, objectFit: "contain", flexShrink: 0 }}
      onError={handleError}
    />
  );
}
