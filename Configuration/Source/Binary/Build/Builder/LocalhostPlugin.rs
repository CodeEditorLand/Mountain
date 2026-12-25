//! # LibraryMountain::Binary::Build::Builder::LocalhostPlugin: localhost asset plugin
//!
//! ## Contract
//!
//! - `LocalhostPlugin::Fn(<ServerPort>) -> TauriPlugin<R>`: builds the
//!   localhost plugin on `ServerPort` and registers an `on_request` hook that
//!   adds CORS headers and a `Content-Type` override for known asset
//!   extensions. The upstream plugin serves only Tauri's embedded asset map
//!   (`asset_resolver().get()`), so the active `Store::Interface::Host` row
//!   MUST embed `../Sky/Target` (`frontendDist` directory) for this plugin to
//!   resolve `index.html` and `Static/Application/*`; a URL `frontendDist`
//!   leaves the map empty (`asset not found: index.html`).
//! - `MUST` add `Access-Control-Allow-Origin: *`,
//!   `Access-Control-Allow-Methods: GET, POST, OPTIONS, HEAD` and
//!   `Access-Control-Allow-Headers: Content-Type, Authorization, Origin,
//!   Accept` to every request.
//! - Refuses unknown extensions by returning `None` from `MIMEFromURL::Fn`, so
//!   the plugin's own MIME fallback applies (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not proxy OTLP (`/v1/traces` is not forwarded); the upstream
//!   `tauri-plugin-localhost` response/request types expose no status override
//!   or body access.
//! - Does not install extension-root or static-root allowlists: the upstream
//!   plugin exposes no setters.
//! - Does not authenticate requests; CORS allows all origins.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Resolve the correct `Content-Type` for a request URL by its file extension.
pub mod MIMEFromURL;

/// Creates and configures the localhost plugin.
pub mod LocalhostPlugin;
