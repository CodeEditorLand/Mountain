#!/usr/bin/env node
// Element/Mountain/Test/App/FunctionalSmoke.mjs - repeatable REPL-driven
// functional smoke suite for a live Land Mountain Full+REPL debug build
// (Mountain.exe with DebugREPL feature + CDP). Mountain owns this packaged-app
// harness; it is an explicit opt-in program (never a build step or lifecycle
// hook). It is standalone (Node built-ins only) and does not duplicate the
// shared Script/Test lane engine, which runs staged upstream suites instead.
//
// It NEVER launches, stops, reloads or rebuilds the app. It talks to:
//   * the in-process Rust DebugREPL over loopback TCP (default 127.0.0.1:5052)
//   * the WebView2 CDP endpoint (default 127.0.0.1:9222, `CdpPort` override; the
//     Common::Endpoint::Table WebView2CDP row) for DOM/keyboard assertions
//
// Safety:
//   * only scratch temp files named .land-smoke-<pid>-<stamp>.* are written and
//     they are deleted again in cleanup (no existing workspace file is modified);
//   * the terminal test kills its own terminal and force-reaps the pty process it
//     spawned if the app leaks it; the task-execution test only runs the read-only
//     "Scratch: run JS tests" task and only when the task list resolves;
//   * the native alert test opens one REPL alert and dismisses it with Win32
//     BM_CLICK through a temporary PowerShell helper (disable with --no-alert);
//   * all editors/views/quick inputs/menus opened by the suite are closed again.
//
// Usage:
//   node Element/Mountain/Test/App/FunctionalSmoke.mjs [options]
//
// Options:
//   --port <n>         Rust REPL port (default: LAND_REPL_PORT or 5052)
//   --cdp-port <n>     WebView2 CDP port (default: CdpPort or 9222; 0 disables CDP)
//   --timeout <ms>     per-REPL-request timeout (default 15000)
//   --quick            fast read-only subset (snapshots, catalogs, icons, theme,
//                      keybinding labels, menu ticks, console errors); no typing,
//                      no temp files, no terminal/tasks/alert
//   --JSON             print one JSON report object to stdout (nothing else)
//   --no-alert         skip the native alert dialog check
//   --only <list>      comma-separated check ids/prefixes or areas to run
//   --list             list checks and exit
//   --scratch <path>   scratch workspace root (default: folder[0] from REPL
//                      workspace; fallback: LAND_SMOKE_SCRATCH or
//                      <os.tmpdir()>/land-functional-smoke-scratch)
//   --profile <name>   default (Prettier extension required) | isolated
//                      (explicit isolated profile: Prettier absent is a SKIP,
//                      never a vacuous PASS)
//   --prettier-mode <m> required | auto | absent (overrides --profile; default
//                      required, so missing Prettier FAILS)
//   --extension-root <dir> Extension directory (default ~/.fiddee/extensions)
//   --conformance      Packaged conformance mode: missing Git, non-Git scratch
//                      workspace and missing Prettier FAIL instead of SKIP
//   --expect-package-sha256 <hex>  Bind evidence to the packaged Mountain.exe
//   --expect-pid <pid> Bind evidence to the attached DebugREPL process
//   --package <dir>    Packaged app directory (contains app/Mountain.exe) for
//                      package-hash binding evidence
//   --help, -h         this help
//
// Exit codes: 0 no FAIL, 1 at least one FAIL, 2 REPL/CDP unreachable or not ready, 3 usage.
//
// Check statuses: PASS, FAIL, WARN (passed with a caveat), SKIP (not applicable /
// blocked by another failed check). Only FAIL makes the exit code nonzero.
// ---------------------------------------------------------------------------
// CLI
// ---------------------------------------------------------------------------
// WebView2 CDP endpoint (Common::Endpoint::Table `WebView2CDP` row, generated
// `Common::Generated::Endpoint::WebView2CDP_DefaultPort`): default 9222,
// overridden by `CdpPort` with the same spellings Mountain accepts
// (0/off/false/disabled/no disable; 1/on/true/yes select the default; a
// positive integer selects that port). `--cdp-port` overrides this.
// ---------------------------------------------------------------------------
// Prettier extension discovery and canonical status-bar contract
// ---------------------------------------------------------------------------
// The real extension root contains versioned directories such as
// `esbenp.prettier-vscode-12.4.0`; an unversioned path check misses them and
// turns the expectation into a vacuous "expect 0". Resolve through the installed
// manifest instead.
// ---------------------------------------------------------------------------
// Rust DebugREPL TCP client (one request line -> one reply line)
// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------
// CDP client (Node 24 global WebSocket/fetch)
// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------
// Page-side helpers (serialized into Runtime.evaluate; must be self-contained)
// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------
// Shared state / helpers
// ---------------------------------------------------------------------------
// Normalize xterm hard-wrapped buffer rows into one logical text stream, then
// distinguish the typed `echo <marker>` command from the executed output
// (the marker printed again after the command). A wrapped typed echo alone
// must not satisfy the check: shell output or an output line plus fresh prompt is required.
// ---------------------------------------------------------------------------
// Native dialog helper (temporary PowerShell + Win32 BM_CLICK)
// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------
// Check definitions
// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------
// Cleanup + residual verification
// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------
// Main
// ---------------------------------------------------------------------------

/*
 * The comment stream above includes the original script's top-level comments in
 * their original order. The CLI usage printer filters every line that starts
 * with `//` from this entry, so keeping them here preserves `--help` output
 * byte for byte. Their owning docs moved into the FunctionalSmoke/ hierarchy.
 *
 * Runtime-registry anchor: the SCM DOM handle orphan audit probe
 * (`orphanDomSCMHandles`) moved to FunctionalSmoke/Scenario/SCM/ProviderUniqueness.mjs.
 * The ObjectOwnership Runtime_Registries row still names this entry path.
 */

import Run from "./FunctionalSmoke/Program/Run.mjs";

Run();
