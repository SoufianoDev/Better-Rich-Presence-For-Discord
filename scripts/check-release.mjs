/**
 * Checks that a release can be built: every file holds the same version, the
 * tag (optional argument, e.g. `v1.2.0`) matches it, and the updater public key
 * is set. Run by `.github/workflows/release.yml` before building.
 *
 *   node scripts/check-release.mjs [tag]
 */
import { readFileSync } from "node:fs";

const read = (path) => readFileSync(new URL(`../${path}`, import.meta.url), "utf8");

const tauriConfig = JSON.parse(read("src-tauri/tauri.conf.json"));
const cargoVersion = /^\[package\][^[]*?^version\s*=\s*"([^"]+)"/m.exec(
  read("src-tauri/Cargo.toml"),
)?.[1];

const version = tauriConfig.version;
const errors = [];

const expectVersion = (source, found) => {
  if (found !== version) {
    errors.push(`${source} is ${found}, but src-tauri/tauri.conf.json is ${version}.`);
  }
};

expectVersion("package.json", JSON.parse(read("package.json")).version);
expectVersion("src-tauri/Cargo.toml", cargoVersion);

const tag = process.argv[2];
if (tag !== undefined) expectVersion(`Tag ${tag}`, tag.replace(/^v/, ""));

const pubkey = tauriConfig.plugins?.updater?.pubkey ?? "";
if (!Buffer.from(pubkey, "base64").toString("utf8").includes("minisign public key")) {
  errors.push(
    "plugins.updater.pubkey in src-tauri/tauri.conf.json is missing or malformed. See docs/Releasing.md.",
  );
}

if (errors.length > 0) {
  for (const error of errors) console.error(`- ${error}`);
  process.exit(1);
}
console.log(`Release checks passed for ${version}.`);
