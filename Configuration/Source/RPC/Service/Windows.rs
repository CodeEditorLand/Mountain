//! # LibraryMountain::RPC::Service::Windows: window-management service
//!
//! ## Contract
//!
//! - `WindowRecord::Struct`: one tracked window's metadata (`Label`, `Title`,
//!   `Visible`, `Focused`).
//! - `Struct::Struct`: window-management service handle; `Struct::New::Fn() ->
//!   Self` constructs it with an empty window registry and
//!   `Struct::ImplDefault` delegates to it.
//! - `Struct::Upsert::Fn(WindowRecord)`: inserts or replaces one window by
//!   `Label`.
//! - `Struct::Remove::Fn(&str) -> bool`, `Struct::SetTitle::Fn(&str, String) ->
//!   bool`, `Struct::SetVisible::Fn(&str, bool) -> bool` and
//!   `Struct::SetFocused::Fn(&str, bool) -> bool`: mutate one registered window
//!   and report whether the label was present.
//! - `Struct::List::Fn() -> Vec<WindowRecord>`, `Struct::Focused::Fn() ->
//!   Option<WindowRecord>` and `Struct::Count::Fn() -> usize`: read the
//!   registry.
//! - `MUST` be absent unless the `grove` or `cocoon` feature is enabled
//!   (mechanism: `#[cfg(any(feature = "grove", feature = "cocoon"))]` on the
//!   child modules).
//! - Refuses an unknown window label with `false` / `None` (mechanism:
//!   `Option`).
//!
//! ## Limits
//!
//! - Tracks window metadata only; it does not create, close or focus a Tauri
//!   webview window (the Tauri window manager owns those). Callers that need
//!   OS-level effects must pair a registry update with the Tauri window API.
//! - Recovers a poisoned registry lock by taking the inner guard.
//! - Nothing at this level when `grove` and `cocoon` are disabled: the modules
//!   do not exist.

/// One tracked window's metadata.
#[cfg(any(feature = "grove", feature = "cocoon"))]
pub mod WindowRecord;

/// Window-management service handle.
#[cfg(any(feature = "grove", feature = "cocoon"))]
pub mod Struct;
