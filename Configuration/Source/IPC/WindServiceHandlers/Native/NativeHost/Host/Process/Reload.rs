//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::Reload: snapshots panels and reloads
//!
//! ## Contract
//!
//! - `Fn::Fn(ApplicationHandle, _Arguments) -> Result<Value, String>`: when
//!   `cocoon-main` is connected, requests
//!   `ExtHostWebviewPanels$serializeAllWebviewPanels` (1500 ms request, 1700 ms
//!   outer timeout), stores a non-null result under `PanelStateKey::Const`
//!   (`__webview_panel_state__`), then evaluates `location.reload()` in the
//!   `main` window and returns `null`.
//! - `MUST` treat the snapshot as best-effort: RPC errors, timeouts, a null
//!   snapshot and storage failures are logged and the reload still runs
//!   (mechanism: `match` arms with `dev_log!` and ignored results).
//! - Refuses a failed `eval` when `Err` carries `"reload eval failed: ..."`
//!   (mechanism: `Result` and `map_err`).
//!
//! ## Limits
//!
//! - Does not wait for the renderer to finish reloading.
//! - A missing `main` window skips the reload and still returns `null`.
//! - The stored snapshot is not restored by this module.
//!
//! Implementation detail: `PanelStateKey::Const` is read only by `Fn::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod PanelStateKey;

pub mod Fn;
