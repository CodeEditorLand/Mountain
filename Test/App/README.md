# Mountain packaged-app test harness (`Element/Mountain/Test/App`)

Mountain owns the portable test programs that drive a **built and launched**
Mountain package: the packaged-app functional smoke over the Rust DebugREPL +
WebView2 CDP and the DebugREPL line clients. They are explicit opt-in programs:
no build, package lifecycle hook, default `Maintain Build` or `cargo test`
invokes them, and they never build, launch, stop or reload the app themselves.

| File                         | Role                                                                                                                                                                                                                                                                                                                                                                |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `FunctionalSmoke.mjs`        | Thin executable entry/router for the repeatable REPL + CDP functional smoke battery for a live Full+REPL debug package (boot, workbench, commands, workspace config, extensions, icons, theme, keybindings, editor, LSP, search, terminal, tasks, notifications, console errors, cleanup). Scenario bodies, helpers and shared state live under `FunctionalSmoke/`. |
| `ReplClient.mjs`             | Line client for Mountain's in-process Rust DebugREPL over loopback TCP (`ping`, `state`, `call`, `eval`, `ui`, snapshots, `gates`, ...).                                                                                                                                                                                                                            |
| `ReplClient.ps1`             | PowerShell wrapper for the same DebugREPL wire contract.                                                                                                                                                                                                                                                                                                            |
| `TauriIPCTransport.test.mjs` | Node built-in behavior test for the vendored Tauri `ipc-protocol.js` transport lifecycle (healthy/unloading/failing/HTTPS). Mountain owns runtime IPC; static script checks stay in `Maintain Tools TauriScripts`.                                                                                                                                                  |

The functional smoke keeps `FunctionalSmoke.mjs` as its only executable entry:
the shebang and header/usage comment stream stay there, and the router imports
`FunctionalSmoke/Program/Run.mjs`. Scenario bodies, helpers, shared state and
clients are default-export leaves under `FunctionalSmoke/` (`CommandLine/`,
`Prettier/`, `Connection/`, `Page/`, `Helper/`, `Dialog/`, `State/`, `Value/`,
`Scenario/<Area>/`, `Program/`); each category has an `Index.mjs` barrel that
re-exports defaults only. `FunctionalSmoke/Scenario/Registry.mjs` lists the 50
check descriptors in the original registration order, and the run commands below
are unchanged.

## Gates (all default off)

- **DebugREPL** requires the `DebugREPL` Cargo feature at build time and
  `DebugREPL=1` (+ optional `DebugREPLPort`, default 5051) at launch. Build with
  the explicit feature list (for example
  `Maintain Build --Profile debug-bundled -- --features DebugREPL,RouteWindow,RouteIPC,RouteCocoon,DevLog --no-bundle`).
- **CDP** requires the WebView2 remote-debugging endpoint (`CdpPort`, default
  9222 - the `WebView2CDP` row of `Common::Endpoint::Table`). The functional
  smoke talks to an app that is already running; it does not launch one.
- The functional smoke does not launch the app. The in-repo packaged lifecycle
  is `Adapter::Packaged::Launch` through `Maintain Test --Scenario` (for example
  `conformance-terminal`), which leases the CDP and DebugREPL ports, spawns
  `<package>/app/Mountain.exe` on the scenario workspace, and stops only the
  process it launched. A host-local no-focus/second-monitor launcher may still
  start an app hidden for manual attachment without taking desktop focus; close
  only the process you launched.

## Running after a package exists

```powershell
# 1. Start a packaged debug build with DebugREPL + CDP enabled. The scenario
#    runner's packaged launch owner (Adapter::Packaged::Launch) leases CdpPort
#    and DebugREPLPort, launches <package>/app/Mountain.exe on the scenario
#    workspace and waits for DebugREPL + CDP before running the steps, for
#    example:
#    Maintain Test --Scenario conformance-terminal --Scenario-Argument package_directory=<package>
#    To attach to an app you launched yourself, enable DebugREPL=1 and
#    DebugREPLPort=5052 plus CdpPort=9222 (or another port with a matching
#    --cdp-port) without focusing the window, and close only the process you
#    launched.

# 2. Probe the DebugREPL.
node Element/Mountain/Test/App/ReplClient.mjs --port 5052 ping state

# 3. Functional smoke (quick subset or full battery; --JSON for a report).
node Element/Mountain/Test/App/FunctionalSmoke.mjs --port 5052 --cdp-port 9222 --quick
node Element/Mountain/Test/App/FunctionalSmoke.mjs --port 5052 --cdp-port 9222 --JSON
```

`FunctionalSmoke.mjs` resolves its CDP port from `--cdp-port`, else the
`CdpPort` override (same on/off spellings Mountain accepts), else the
`WebView2CDP` default 9222. It resolves its scratch workspace from
`--scratch <path>`, the live REPL workspace folder, or `LAND_SMOKE_SCRATCH`,
falling back to `<os.tmpdir()>/land-functional-smoke-scratch`.

Outcome-hardening options:

- `--profile default|isolated` or `--prettier-mode required|auto|absent`
  controls the Prettier expectation. The default is `required`: the versioned
  `esbenp.prettier-vscode-*` extension is resolved through its installed
  manifest, and a missing Prettier extension FAILS `statusbar.contract` and
  `extensions.user-discovery`. `isolated`/`absent` is the only way to record an
  explicit Prettier-absent skip; `auto` is diagnostic only.
- `--conformance` turns missing Git, a non-Git scratch workspace and other
  SCM/Prettier skips into FAIL instead of SKIP.
- `--extension-root <dir>` overrides `~/.fiddee/extensions` for Prettier
  discovery.
- `--package <dir> --expect-package-sha256 <hex> --expect-pid <pid>` adds the
  `package.binding` check: evidence is bound to `app/Mountain.exe` SHA-256 and
  the attached DebugREPL PID, while attach-only runs stay
  `adapterKind=attached-diagnostic` and never claim a launch.

Hardened checks include: `statusbar.contract` (exactly one `prettier.status`
item with visible text `Prettier`, `codicon-check`, aria `check Prettier`, and
no duplicate aria/title/text), `scm.provider-uniqueness` (service/context/
repository/provider-id/root/DOM-handle agreement and DOM provider rows),
`scm.changes-tree` (exact row multiset against real
`git status --porcelain=v1 -z --untracked-files=all`, Stage/Unstage/Open
outcomes), edit-once assertions in `editor.keyboard-input` and
`editor.typing-undo-save` (marker occurrence count 1, exact text, version delta,
single undo), `notifications.toast` (exactly one accessible toast per request),
`alert.native` (exactly one dialog and one ledger record per request),
`terminal.create-output` (exactly one new wrapper/xterm, exact marker occurrence
count and fresh prompt), `output.view`/`problems.view` (real text/rows),
`tasks.list`/`tasks.run-scratch` (no duplicate API labels, exact disk label set,
one fresh task terminal and strict pass text), extension/search row uniqueness,
and `package.binding`.

Root aliases: `pnpm Test:Mountain:App -- --port 5052 --cdp-port 9222 --quick`
runs the functional smoke. The native Rust test programs (including `ReplSmoke`,
`FeatureGates`, `RouteSmoke`, `FirstLaunch`) are driven by
`Element/Mountain/Test/Run.ps1` (`pnpm Test:Mountain -- -List`). The Tauri IPC
transport behavior test needs no package: `pnpm Test:Mountain:IPC`
(`node --test Element/Mountain/Test/App/TauriIPCTransport.test.mjs`). The
extension dev/test launch contract (CLI flags -> LaunchOverrides -> Cocoon init
data / sandbox window args -> Wind config -> `$extensionTestsExecute` /
`nativeHost:exit`, plus the Rest manifest launch rows and the Maintain
`extension-suite` scenario action) is owned by the Rust launch/config and
Rest/Maintain extension-suite behavior tests; the static JavaScript source
contract test was retired as meta coverage.

## Provenance

The portable programs here were folded in from the external `land-app-testing`
skill scripts (`functional-smoke.mjs`, `repl-client.mjs/.ps1`) so that Mountain
owns its packaged-app test harness inside the Element. The skill copy is now a
consumer/reference; the copies here are the repository-owned programs. They are
standalone Node/PowerShell programs (Node built-ins only) that speak the
DebugREPL wire protocol and raw CDP directly; the shared `Script/Test` lane
engine runs staged upstream suites and never launches the app, so there is no
duplicated lane logic here.

The no-focus/second-monitor launch helpers were briefly folded in the same way,
but they encode one Windows desktop's monitor layout and personal focus policy.
They are not part of Land and live with the host-local tooling; the in-repo
packaged lifecycle is `Adapter::Packaged::Launch` in Maintain's scenario runner,
which uses the shared `Hosted::Platform::Process` ownership and port lease
owners.

The legacy REPL-driven upstream test runner (`run-upstream-tests.mjs` in the
skill) is superseded by the Rest-owned `Element/Rest/Test/Upstream/Run.mjs`
(`--lane browser` with `LAND_TEST_BROWSER_MODE=tauri`, `LAND_REPL_PORT`) and was
intentionally not duplicated here.
