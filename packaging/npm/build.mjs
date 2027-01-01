#!/usr/bin/env node
// Build the npm packages for a 9Hub release: `9hub` (launcher) and one package
// per platform with the release binary (see ADR-022).
//
//   node packaging/npm/build.mjs v0.4.0                  # download the published release
//   node packaging/npm/build.mjs v0.4.0 --dist dist      # use local archives + SHA256SUMS.txt
//   ... --out npm-out                                    # output folder (default npm-out)
//
// Every archive is checked against SHA256SUMS.txt.
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { chmodSync, copyFileSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const REPO = process.env.REPO ?? "9eco/9hub";
const TARGETS = [
  { target: "aarch64-apple-darwin", os: "darwin", cpu: "arm64" },
  { target: "x86_64-apple-darwin", os: "darwin", cpu: "x64" },
  { target: "aarch64-unknown-linux-gnu", os: "linux", cpu: "arm64", libc: ["glibc"] },
  { target: "x86_64-unknown-linux-gnu", os: "linux", cpu: "x64", libc: ["glibc"] },
  // No Windows arm64 build yet; that Windows runs x64 binaries.
  { target: "x86_64-pc-windows-msvc", os: "win32", cpu: "x64", cpus: ["x64", "arm64"], zip: true },
];

const { values, positionals } = parseArgs({
  allowPositionals: true,
  options: { dist: { type: "string" }, out: { type: "string", default: "npm-out" } },
});
const version = (positionals[0] ?? "").replace(/^v/, "");
if (!/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(version)) {
  console.error("usage: node packaging/npm/build.mjs vX.Y.Z [--dist DIR] [--out DIR]");
  process.exit(2);
}

const here = dirname(fileURLToPath(import.meta.url));
const tmp = mkdtempSync(join(tmpdir(), "9hub-npm-"));
process.on("exit", () => rmSync(tmp, { recursive: true, force: true }));

async function asset(name) {
  if (values.dist) return join(values.dist, name);
  const url = `https://github.com/${REPO}/releases/download/v${version}/${name}`;
  const path = join(tmp, name);
  execFileSync("curl", ["-fsSL", "--retry", "3", "-o", path, url], { stdio: "inherit" });
  return path;
}

const common = {
  version,
  license: "MIT",
  author: "9ECO team (https://github.com/9eco)",
  homepage: `https://github.com/${REPO}`,
  bugs: `https://github.com/${REPO}/issues`,
  // Must name the publishing repository exactly, or trusted publishing is refused.
  repository: { type: "git", url: `git+https://github.com/${REPO}.git` },
};
const writeJson = (dir, data) => writeFileSync(join(dir, "package.json"), `${JSON.stringify(data, null, 2)}\n`);

if (existsSync(values.out)) {
  console.error(`error: ${values.out} already exists; remove it or pass --out`);
  process.exit(1);
}
const sums = new Map(
  readFileSync(await asset("SHA256SUMS.txt"), "utf8")
    .split("\n")
    .map((l) => l.trim().split(/\s+\*?/))
    .filter((p) => p.length === 2)
    .map(([sha, file]) => [file, sha]),
);

const optionalDependencies = {};
for (const t of TARGETS) {
  const stem = `9hub-v${version}-${t.target}`;
  const archive = `${stem}.${t.zip ? "zip" : "tar.gz"}`;
  const path = await asset(archive);
  const sha = createHash("sha256").update(readFileSync(path)).digest("hex");
  if (sums.get(archive) !== sha) {
    console.error(`error: ${archive} does not match SHA256SUMS.txt`);
    process.exit(1);
  }
  const unpacked = join(tmp, t.target);
  mkdirSync(unpacked);
  // Windows has no unzip; its own tar (bsdtar) reads zip files.
  if (t.zip && process.platform === "win32") {
    execFileSync(join(process.env.SystemRoot, "System32", "tar.exe"), ["-xf", path, "-C", unpacked]);
  } else if (t.zip) execFileSync("unzip", ["-q", path, "-d", unpacked]);
  // Through stdin: GNU tar on Windows takes the drive letter of a path for a host name.
  else execFileSync("tar", ["-xz"], { cwd: unpacked, input: readFileSync(path) });

  const name = `9hub-${t.os}-${t.cpu}`;
  const file = t.zip ? "9hub.exe" : "9hub";
  const dir = join(values.out, name);
  mkdirSync(join(dir, "bin"), { recursive: true });
  copyFileSync(join(unpacked, stem, file), join(dir, "bin", file));
  chmodSync(join(dir, "bin", file), 0o755);
  copyFileSync(join(here, "../../LICENSE"), join(dir, "LICENSE"));
  writeFileSync(join(dir, "README.md"), `# ${name}\n\nThe ${t.target} binary of [9hub](https://www.npmjs.com/package/9hub). Install \`9hub\` instead.\n`);
  writeJson(dir, {
    name,
    description: `9Hub binary for ${t.os} ${t.cpu}. Install the package 9hub instead.`,
    ...common,
    os: [t.os],
    cpu: t.cpus ?? [t.cpu],
    ...(t.libc && { libc: t.libc }),
    files: ["bin"],
    preferUnplugged: true,
  });
  optionalDependencies[name] = version;
}

const main = join(values.out, "9hub");
cpSync(join(here, "9hub"), main, { recursive: true });
chmodSync(join(main, "bin/9hub.js"), 0o755);
copyFileSync(join(here, "../../LICENSE"), join(main, "LICENSE"));
writeJson(main, {
  name: "9hub",
  description: "One local endpoint for every AI coding tool: Claude Code, Codex, Cline and more, with fallback across 117 providers",
  ...common,
  keywords: ["ai", "llm", "router", "gateway", "proxy", "claude-code", "codex", "openai", "anthropic", "gemini", "openrouter", "cli"],
  bin: { "9hub": "bin/9hub.js" },
  files: ["bin"],
  engines: { node: ">=18" },
  optionalDependencies,
});
console.log(`Built ${TARGETS.length + 1} packages for ${version} in ${values.out}`);
