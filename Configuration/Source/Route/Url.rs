//! # LibraryMountain::Route::Url: webview URLs and dev-server URL sources
//!
//! ## Contract
//!
//! - `Dev_URL::Fn() -> String`: reads `LandDevURL` (trimmed, empty when unset),
//!   falling back to the Tauri `build.devUrl` captured by `Set_Dev_URL`.
//! - `Set_Dev_URL::Fn(Value)`: publishes the Tauri dev URL fallback.
//! - `Remote_URL::Fn() -> String`: `LandRemoteURL` (trimmed, empty when unset).
//! - `Initial_URL::Fn(Route, LocalhostURL, ServerURL, Query)`: returns
//!   `<LandDevURL>/` (or `<LandDevURL>/?<Query>`) before delegating to
//!   `Initial_URL_With::Fn` whenever `LandDevURL` is set.
//! - `Initial_URL_With::Fn` and `Initial_URL_With_Dev::Fn`: build the webview
//!   URL per workbench (`Server`, `RemoteWeb`, `Embedded`, localhost/dev).
//!
//! ## Limits
//!
//! - Does not spawn processes or read files.
//! - Nothing at this level: declaration file; the children own each URL helper.

pub mod Dev_URL;

pub mod Dev_URL_Fallback;

pub mod Initial_URL;

pub mod Initial_URL_With;

pub mod Initial_URL_With_Dev;

pub mod Remote_URL;

pub mod Set_Dev_URL;
