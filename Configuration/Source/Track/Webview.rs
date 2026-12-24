//! # LibraryMountain::Track::Webview: guest webview message forwarding
//!
//! ## Contract
//!
//! - Declares `MountainWebviewPostMessageFromGuest`: the Tauri command handler
//!   `MountainWebviewPostMessageFromGuest(AppHandle, String, Value) ->
//!   Result<(), String>` sends `$onDidReceiveMessage` with `[Handle, Message]`
//!   to `cocoon-main` through the IPC provider.
//! - `MUST` keep the double-segment path
//!   `Track::Webview::MountainWebviewPostMessageFromGuest::MountainWebviewPostMessageFromGuest`:
//!   `tauri::generate_handler!` finds the
//!   `__cmd__MountainWebviewPostMessageFromGuest` companion beside the
//!   function, and the function name is the command wire name.
//! - Refuses a provider or IPC error by logging it and returning `Err(String)`
//!   (mechanism: `match` on the notification `Result`).
//!
//! ## Limits
//!
//! - Sends a fire-and-forget notification; it does not await a reply.
//! - Does not validate `Handle` or `Message`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// The `MountainWebviewPostMessageFromGuest` Tauri command handler.
pub mod MountainWebviewPostMessageFromGuest;
