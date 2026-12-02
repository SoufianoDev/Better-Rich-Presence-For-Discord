/**
 * Renders a release banner from its HTML source to a 1280x640 PNG with a
 * headless Chrome or Edge. The PNG is written next to the HTML file.
 *
 *   node scripts/render-banner.mjs docs/banners/v1.2.0.html
 *
 * Set CHROME_PATH when the browser is not in a default location.
 */
import { spawnSync } from "node:child_process";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import sharp from "sharp";

const WIDTH = 1280;
const HEIGHT = 640;

const source = process.argv[2];
if (!source || !source.endsWith(".html") || !existsSync(source)) {
  console.error("Usage: node scripts/render-banner.mjs docs/banners/v<version>.html");
  process.exit(1);
}

const candidates = [
  process.env.CHROME_PATH,
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
  "C:/Program Files (x86)/Google/Chrome/Application/chrome.exe",
  "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
  "C:/Program Files/Microsoft/Edge/Application/msedge.exe",
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome",
  "/usr/bin/chromium",
  "/usr/bin/chromium-browser",
];
const browser = candidates.find((path) => path && existsSync(path));
if (!browser) {
  console.error("No Chrome or Edge found. Set CHROME_PATH to the browser executable.");
  process.exit(1);
}

const output = resolve(source.replace(/\.html$/, ".png"));
const profile = mkdtempSync(join(tmpdir(), "banner-"));

const result = spawnSync(
  browser,
  [
    "--headless=new",
    "--disable-gpu",
    "--hide-scrollbars",
    "--allow-file-access-from-files",
    `--user-data-dir=${profile}`,
    `--window-size=${WIDTH},${HEIGHT}`,
    // Gives web fonts and images time to load before the screenshot.
    "--virtual-time-budget=6000",
    `--screenshot=${output}`,
    pathToFileURL(resolve(source)).href,
  ],
  { stdio: "ignore" },
);

try {
  rmSync(profile, { recursive: true, force: true });
} catch {
  // The browser can still hold the profile for a moment on Windows.
}

if (result.status !== 0 || !existsSync(output)) {
  console.error(`The browser did not produce ${output}.`);
  process.exit(1);
}

const { width, height } = await sharp(output).metadata();
if (width !== WIDTH || height !== HEIGHT) {
  console.error(`${output} is ${width}x${height}, expected ${WIDTH}x${HEIGHT}.`);
  process.exit(1);
}
console.log(`Rendered ${output} (${WIDTH}x${HEIGHT}).`);
