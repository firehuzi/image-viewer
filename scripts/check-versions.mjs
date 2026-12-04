#!/usr/bin/env node
// SPEC §12 requires one version across the workspace and the desktop shell.
// Fail loudly if any declaration drifts; CI runs this on every push.

import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");

function cargoVersion(rel) {
  const text = readFileSync(resolve(root, rel), "utf8");
  const match = text.match(/^\s*version\s*=\s*"([^"]+)"/m);
  if (!match) throw new Error('no version = "..." declaration found');
  return match[1];
}

function jsonVersion(rel) {
  const data = JSON.parse(readFileSync(resolve(root, rel), "utf8"));
  if (typeof data.version !== "string") {
    throw new Error('no string "version" field found');
  }
  return data.version;
}

const sources = [
  ["Cargo.toml", () => cargoVersion("Cargo.toml")],
  ["apps/desktop/package.json", () => jsonVersion("apps/desktop/package.json")],
  ["apps/desktop/src-tauri/tauri.conf.json", () => jsonVersion("apps/desktop/src-tauri/tauri.conf.json")],
  ["apps/desktop/src-tauri/Cargo.toml", () => cargoVersion("apps/desktop/src-tauri/Cargo.toml")],
];

const versions = new Map();

for (const [label, read] of sources) {
  let version;
  try {
    version = read();
  } catch (err) {
    console.error(`FAIL ${label}: ${err.message}`);
    process.exit(1);
  }
  console.log(`${label}: ${version}`);
  if (!versions.has(version)) versions.set(version, []);
  versions.get(version).push(label);
}

if (versions.size !== 1) {
  console.error("\nVersion mismatch:");
  for (const [version, labels] of versions) {
    console.error(`  ${version}: ${labels.join(", ")}`);
  }
  process.exit(1);
}

console.log(`\nOK: ${sources.length} declarations agree on ${[...versions.keys()][0]}.`);
