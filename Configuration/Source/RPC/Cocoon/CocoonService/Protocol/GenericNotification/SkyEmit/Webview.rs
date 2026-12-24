//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericNotification::SkyEmit::Webview: webview emits
//!
//! ## Contract
//!
//! - Declares the four webview sky-emit handler modules:
//!   `OnDidReceiveMessage`, `WebviewDispose`, `WebviewLifecycle` and
//!   `WebviewPostMessage`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each emit.

/// Emits `sky://webview/postMessage` with the panel handle and message.
pub mod OnDidReceiveMessage;

/// Emits `sky://webview/dispose` with the panel id.
pub mod WebviewDispose;

/// Emits `sky://webview/<suffix>` for webview lifecycle notifications.
pub mod WebviewLifecycle;

/// Emits `sky://webview/message` with the panel id, method and params.
pub mod WebviewPostMessage;
