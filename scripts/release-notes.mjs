/**
 * Prints the GitHub release notes for a version: its banner followed by its
 * section of CHANGELOG.md. Fails when the section or the banner is missing.
 *
 *   node scripts/release-notes.mjs 1.2.0 > notes.md
 */
import { existsSync, readFileSync } from "node:fs";

const REPO = "Joao-Camilo-Mallmann/Better-Rich-Presence-For-Discord";

const version = (process.argv[2] ?? "").replace(/^v/, "");
if (!/^\d+\.\d+\.\d+$/.test(version)) {
  console.error("Usage: node scripts/release-notes.mjs <version>");
  process.exit(1);
}

const root = new URL("../", import.meta.url);
const changelog = readFileSync(new URL("CHANGELOG.md", root), "utf8").replace(/\r\n/g, "\n");

const heading = `## ${version}\n`;
const start = changelog.indexOf(heading);
if (start === -1) {
  console.error(`CHANGELOG.md has no "## ${version}" section.`);
  process.exit(1);
}
const rest = changelog.slice(start + heading.length);
const next = rest.search(/^## /m);
const section = (next === -1 ? rest : rest.slice(0, next)).trim();

const banner = `docs/banners/v${version}.png`;
if (!existsSync(new URL(banner, root))) {
  console.error(`${banner} is missing. Render it with scripts/render-banner.mjs.`);
  process.exit(1);
}

console.log(
  `![Better Rich Presence ${version}](https://raw.githubusercontent.com/${REPO}/main/${banner})\n\n${section}`,
);
