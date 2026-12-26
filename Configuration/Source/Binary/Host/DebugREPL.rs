//! # LibraryMountain::Binary::Host::DebugREPL: in-process debug REPL and control plane
//!
//! ## Contract
//!
//! - `Watch::Fn(<Line>)`: appends one watcher line to the bounded in-memory
//!   ring (capacity `Capacity::Const` = 256, oldest dropped).
//! - `Install::Fn()`: when `DebugREPL` is `1`, `on`, `true` or `yes`, binds
//!   `127.0.0.1:<DebugREPLPort|5051>`, primes the boot clock, records the bound
//!   port and a listening line, and serves clients line-by-line on one thread
//!   per client.
//! - `Handles::Attach::Fn(<AppHandle>)`: captures the live Tauri handle once
//!   (called from `AppLifecycle::Window::Fn`), giving the control forms the
//!   managed `ApplicationState` and `ApplicationRunTime`.
//! - `Answer::Fn(<Line>)`: one request line -> exactly one reply line, blank
//!   lines ignored, pipelined lines answered in order.
//!   - Legacy plain forms keep their frozen wire shape: `ping` -> `ok pong`;
//!     `state` -> `ok pid=... uptime_ms=... watches=... debugserver=...
//!     route=... features=... ready=...`; `where`; `log [n]`; `watch`; `source
//!     [model|app|both]`; `live <form>`.
//!   - Structured forms answer `ok <compact JSON>` or `err <compact JSON>`:
//!     `help [form]`, `call <method> [params-json]`, `alert <message...>`,
//!     `alerts`, `last-alert`, `eval <js>`, `ui <command>`, `gates` /
//!     `features`, `app`, `window`, `workspace`, `dto`, `extensions`, `icons`,
//!     `config` / `configuration`, `commands`. A line starting with `{` is a
//!     JSON request carrying `form` and form-specific fields.
//!   - Unknown forms return `refused: unknown form \`<form>\``; unknown
//!     `source` names return `refused: unknown source \`<name>\``.
//! - `MUST` never panic on request input: malformed requests become `err`
//!   replies, watcher locks recover from poisoning, oversized lines are
//!   discarded with `err {"kind":"limit"}` (mechanism: `Result` throughout
//!   `Request`/`Reply`, `unwrap_or_else` on locks, bounded `Serve::ReadLine`).
//! - `MUST` keep the listener on the `127.0.0.1` loopback literal and read only
//!   the allow-listed environment flags (`gates`); no form is compiled outside
//!   the `DebugREPL` Cargo feature (mechanism: `#[cfg(feature = "DebugREPL")]`
//!   on `Binary/Host.rs`'s module declaration).
//!
//! ## Limits
//!
//! - Compiled only with the `DebugREPL` Cargo feature and started only when the
//!   environment flag is on; no product/release build carries it.
//! - No authentication, persistence or concurrency limit beyond one thread per
//!   client; the alert ledger and watcher ring are lost on process exit.
//! - `source` only echoes the selected source name; it does not inspect source
//!   files.
//! - `eval` relies on Tauri's fire-and-forget `WebviewWindow::eval` plus a
//!   result transport: the CSP-safe `DebugREPLResult` Tauri relay command
//!   (`ResultCommand`, registered in `Entry/Window/Build.rs` only under
//!   `#[cfg(feature = "DebugREPL")]`) called through
//!   `window.__TAURI_INTERNALS__.invoke` / `__LAND_HOST__.Invoke`, then the
//!   localhost HTTP callback on the REPL port. A page that exposes neither
//!   (stock VS Code workbench CSP and no relay registration) yields `err
//!   {"kind":"timeout"}`.
//! - `ui` runs workbench commands in the live WebView through
//!   `__CEL_WORKBENCH__.commands.executeCommand` / `__CEL_SERVICES__.Commands.
//!   executeCommand`; a succeeded command with a non-JSON-serialisable result
//!   is still `ok` (`result:null, serialized:false, note:"non-serializable
//!   result: ..."`), while a throwing command is `command_error`. `icons`
//!   collects codicon font/DOM/asset facts and extension icon paths; `commands`
//!   enumerates `__CEL_SERVICES__.CommandRegistry.getCommands()` / `_commands`
//!   first (`via:"command-registry"`), then workbench/services
//!   `getCommands(false)`, with a registry fallback.
//! - `app`, `workspace` and `dto` prefer live renderer documents
//!   (`Models.getModels()`, `EditorGroups`, `CodeEditorService` via eval,
//!   bounded 2000 ms) and fall back to `ApplicationState.Feature.Documents` /
//!   `Workspace.ActiveDocumentURI` with explicit `*_source` / `*_unavailable`
//!   markers, because the Rust document state is only fed by `model:open` /
//!   `sky:editor:*` events the live workbench does not emit for ordinary opens.
//!   `config` / `workspace` / `dto` report the real workspace configuration
//!   layer via `Snapshot::Configuration::Resolve`: the
//!   `GetWorkSpaceConfiguration()` slot when populated, else the workspace
//!   settings file, else `{}` with an explicit reason.
//! - Each eval-backed form answers `err {"kind":"unavailable"}` with the exact
//!   reason when the page exposes no command service / no WebView window; see
//!   the leaves.
//!
//! Because: the WebKit debug server evaluates page JavaScript but cannot
//! report Mountain's own lifecycle state, dispatch its IPC methods or open a
//! native dialog on its own.
//!
//! ## Categories
//!
//! - `Config` groups the flag, port, bound-port record and boot clock:
//!   `Booted`, `BoundPort`, `Enabled` and `Port`.
//! - `Runtime` groups the watcher ring, protocol, handles, ledger, callbacks
//!   and REPL server: `Watch`, `Buffer`, `Capacity`, `Reply`, `Request`,
//!   `Handles`, `Alerts`, `Callbacks`, `Outcome`, `ResultCommand`, `Http`,
//!   `Forms`, `Answer`, `Serve` and `Install`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`DebugREPL::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

pub mod Config;

pub mod Runtime;

#[cfg(test)]
mod Test;

pub use Config::*;

pub use Runtime::*;
