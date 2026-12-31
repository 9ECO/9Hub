#!/usr/bin/env node
// Runs the native 9Hub binary that npm installed for this platform as an
// optional dependency. No install scripts and no downloads at run time.
"use strict";

const { spawn } = require("node:child_process");
const os = require("node:os");

const key = `${process.platform}-${process.arch}`;
// 64-bit Intel builds run on Windows on Arm through its built-in emulation.
const name = `9hub-${key === "win32-arm64" ? "win32-x64" : key}`;
const file = process.platform === "win32" ? "9hub.exe" : "9hub";

let bin;
try {
  bin = require.resolve(`${name}/bin/${file}`);
} catch {
  const supported = Object.keys(require("../package.json").optionalDependencies);
  console.error(
    supported.includes(name)
      ? `9hub: the package ${name} is missing. Install again without --omit=optional:\n` +
          "  npm install -g 9hub\n" +
          "On Alpine and other musl systems use Docker instead: https://github.com/9eco/9hub/blob/main/docs/server-mode.md"
      : `9hub: no prebuilt binary for ${key}. Build from source: https://github.com/9eco/9hub`,
  );
  process.exit(1);
}

const child = spawn(bin, process.argv.slice(2), { stdio: "inherit" });
child.on("error", (e) => {
  console.error(`9hub: cannot run ${bin}: ${e.message}`);
  process.exit(1);
});
// Ctrl-C reaches the child from the terminal; wait for its clean shutdown.
process.on("SIGINT", () => {});
for (const s of ["SIGTERM", "SIGHUP"]) process.on(s, () => child.kill(s));
child.on("exit", (code, signal) => process.exit(signal ? 128 + (os.constants.signals[signal] ?? 0) : code));
