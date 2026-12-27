# Mountain packaged-app test harness (`Element/Mountain/Test/App`)

Mountain owns the test programs that drive a **built and launched** Mountain
package: the packaged-app functional smoke over the Rust DebugREPL + WebView2
CDP, the DebugREPL line clients, and the no-focus launch/window helpers. They
are explicit opt-in programs: no build, package lifecycle hook, default
`Maintain Build` or `cargo test` invokes them, and they never build, launch,
stop or reload the app themselves.

| File                           | Role                                                                                                                                                                                               |
| ------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `FunctionalSmoke.mjs`          | Repeatable REPL + CDP functional smoke battery for a live Full+REPL debug package (boot, workbench, commands, workspace config, extensions, icons, theme, keybindings, editor, LSP, search, terminal, tasks, notifications, console errors, cleanup). |
| `ReplClient.mjs`               | Line client for Mountain's in-process Rust DebugREPL over loopback TCP (`ping`, `state`, `call`, `eval`, `ui`, snapshots, `gates`, ...).                                                           |
| `ReplClient.ps1`               | PowerShell wrapper for the same DebugREPL wire contract.                                                                                                                                           |
| `LaunchOnSecondMonitor.ps1`    | No-focus launcher: starts a packaged `Mountain.exe` hidden, moves its window to DISPLAY2 and shows it with `SW_SHOWNOACTIVATE`; optionally passes `DebugREPL=1`, `DebugREPLPort`, `CdpPort`.         |
| `MoveWindowToSecondMonitor.ps1`| Moves an already-running Mountain window to the non-primary display without activating it.                                                                                                          |
| `TauriIPCTransport.test.mjs`   | Node built-in behavior test for the vendored Tauri `ipc-protocol.js` transport lifecycle (healthy/unloading/failing/HTTPS). Mountain owns runtime IPC; static script checks stay in `Maintain Tools TauriScripts`. |

## Gates (all default off)

- **DebugREPL** requires the `DebugREPL` Cargo feature at build time and
  `DebugREPL=1` (+ optional `DebugREPLPort`, default 5051) at launch. Build
  with the explicit feature list (for example
  `Maintain Build --Profile debug-bundled -- --features DebugREPL,RouteWindow,RouteIPC,RouteCocoon,DevLog --no-bundle`).
- **CDP** requires the WebView2 remote-debugging endpoint (`CdpPort`, default
  9229). The functional smoke talks to an app that is already running; it does
  not launch one.
- The launcher must be used instead of `Start-Process`/foreground activation so
  the user's desktop focus is never taken. Close only the process you launched.

## Running after a package exists

```powershell
# 1. Launch hidden on the second monitor with DebugREPL + CDP (no focus change).
pwsh -NoProfile -File Element/Mountain/Test/App/LaunchOnSecondMonitor.ps1 `
  -ExePath C:\Users\Nikola\Developer\Application\CodeEditorLand\.notes\built\win-x64\Mountain\Full\debug-bundled\app\Mountain.exe `
  -CdpPort 9229 -Environment @{ DebugREPL = '1'; DebugREPLPort = '5052' }

# 2. Probe the DebugREPL.
node Element/Mountain/Test/App/ReplClient.mjs --port 5052 ping state

# 3. Functional smoke (quick subset or full battery; --json for a report).
node Element/Mountain/Test/App/FunctionalSmoke.mjs --port 5052 --cdp-port 9229 --quick
node Element/Mountain/Test/App/FunctionalSmoke.mjs --port 5052 --cdp-port 9229 --json
```

Root aliases: `pnpm Test:Mountain:App -- --port 5052 --cdp-port 9229 --quick`
runs the functional smoke. The native Rust test programs (including
`ReplSmoke`, `FeatureGates`, `RouteSmoke`, `FirstLaunch`) are driven by
`Element/Mountain/Test/Run.ps1` (`pnpm Test:Mountain -- -List`). The Tauri IPC
transport behavior test needs no package: `pnpm Test:Mountain:IPC`
(`node --test Element/Mountain/Test/App/TauriIPCTransport.test.mjs`).

## Provenance

These programs were folded in from the external `land-app-testing` skill
scripts (`functional-smoke.mjs`, `repl-client.mjs/.ps1`,
`launch-on-second-monitor.ps1`, `move-window-to-second-monitor.ps1`) so that
Mountain owns its packaged-app test harness inside the Element. The skill copy
is now a consumer/reference; the copies here are the repository-owned
programs. They are standalone Node/PowerShell programs (Node built-ins only)
that speak the DebugREPL wire protocol and raw CDP directly; the shared
`Script/Test` lane engine runs staged upstream suites and never launches the
app, so there is no duplicated lane logic here.

The legacy REPL-driven upstream test runner (`run-upstream-tests.mjs` in the
skill) is superseded by the Rest-owned `Element/Rest/Test/Upstream/Run.mjs`
(`--lane browser` with `LAND_TEST_BROWSER_MODE=tauri`, `LAND_REPL_PORT`) and
was intentionally not duplicated here.
