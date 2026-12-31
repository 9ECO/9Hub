# ADR-022: Web app first, installed with one command

- Status: accepted
- Date: 2026-12-31

## Context

The owner wants the browser web app to be the main way to use 9Hub, and people to get it by typing
one command. Until now the README led with `cargo install` (which cannot include the web UI) and the
unsigned desktop app, the hub blocked a terminal, and the local browser needed a pasted admin token.

## Decision

1. **`9hub` opens the web app.** In a terminal, `9hub` (or `9hub open`) starts `9hub serve` detached
   if no hub answers, then opens the browser signed in. `9hub stop` ends it. Without a terminal, and in
   server mode, plain `9hub` still means `9hub serve`, so services, containers and scripts keep working.
2. **One-time sign-in links.** The CLI gets a random code with the admin token
   (`POST /api/signin-code`), opens `/#/?signin=<code>`, and the page swaps it for the token
   (`POST /auth/local`). Codes are single use, last 5 minutes, are stored hashed in memory, and are
   refused through proxies, tunnels, public hosts and from other machines. The admin token itself never
   appears in a URL or a process list. Only the admin token can create codes: an owner session (which
   may be remote) cannot.
3. **npm is the main install path**: `npx 9hub`, `npm install -g 9hub`. Most users of coding agents
   have Node. Binaries ship as per-platform optional dependencies, not through a `postinstall`
   download, because npm 12 does not run install scripts by default.
4. **`install.sh` and `install.ps1`** cover machines without Node: per-user, no sudo or administrator
   rights, SHA-256 checked, safe to run again to update.
5. **npm publishing uses trusted publishing (OIDC)**, so no npm token is stored in the repository.
6. The desktop app stays available and unchanged. `9hub stop` refuses to stop a hub it runs.

## Consequences

- People who ran plain `9hub` in a terminal to watch the router now use `9hub serve`.
- The hub does not start at login by itself; after a restart, run `9hub` (or use `brew services`).
- Six npm names must be claimed by hand once (`packaging/npm/MAINTAINERS.md`).
- Alpine/musl and Windows arm64 have no native build (Windows on Arm runs the x64 one).
