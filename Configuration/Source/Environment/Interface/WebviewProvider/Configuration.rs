//! # LibraryMountain::Environment::Interface::WebviewProvider::Configuration: webview options and HTML
//!
//! ## Contract
//!
//! - `SetWebviewOptionsImpl(<Environment>, <Handle>, <Options>) -> Result<(),
//!   Error_Common::Enum>`: applies the `title` option to the webview window and
//!   `ActiveWebviews` state, emits `WebviewOptionsChanged` with `{Handle,
//!   Options}` and records a `webview.setOptions` span.
//! - `SetWebviewHTMLImpl(<Environment>, <Handle>, <HTML>) -> Result<(),
//!   Error_Common::Enum>`: stores `HTML` via `Webviews.SetHTML`, emits
//!   `WebviewSetHTML` with `{handle, html}` on the window, refreshes the
//!   process-wide `(extension, view type)` content cache and records a
//!   `webview.setHtml` span. When the HTML has no `Content-Security-Policy`
//!   meta tag it also sends the best-effort
//!   `ExtHostWebviews$onMissingCsp(handle, extensionId)` notification (matching
//!   `mainThreadWebviews.ts`'s `webview.onMissingCsp` wiring).
//! - `MUST` emit `WebviewOptionsChanged` even when the window is missing.
//! - Refuses unparseable options with `Error_Common::Enum::SerializationError`
//!   (mechanism: `serde_json::from_value` `Result`), a title set failure with
//!   `UserInterfaceInteraction`, a missing window for HTML with
//!   `WebviewNotFound`, and an emit failure with `IPCError` (mechanism:
//!   `map_err`).
//!
//! ## Limits
//!
//! - Applies only the `title` option; icon and other options are passed to the
//!   event but not stored or applied.
//! - `SetWebviewHTMLImpl` stores the HTML before checking the window, so a
//!   missing window still updates the stored HTML before returning
//!   `WebviewNotFound`.
//! - The CSP check is a case-insensitive substring scan for
//!   `content-security-policy` in the HTML, not an HTML parser: a comment or
//!   attribute mentioning the token suppresses the warning, and a webview whose
//!   CSP is injected only by the renderer is still reported as missing. The
//!   notification is best-effort (a failed send is ignored) and is sent for
//!   every `SetWebviewHTMLImpl` call whose HTML lacks the token, not only the
//!   first.

/// SetWebviewOptionsImpl.
#[path = "Configuration/SetWebviewOptionsImpl.rs"]
pub mod SetWebviewOptionsImpl;

/// SetWebviewOptionsInner.
#[path = "Configuration/SetWebviewOptionsInner.rs"]
pub mod SetWebviewOptionsInner;

/// SetWebviewHTMLImpl.
#[path = "Configuration/SetWebviewHTMLImpl.rs"]
pub mod SetWebviewHTMLImpl;

/// SetWebviewHTMLInner.
#[path = "Configuration/SetWebviewHTMLInner.rs"]
pub mod SetWebviewHTMLInner;

/// HasContentSecurityPolicy.
#[path = "Configuration/HasContentSecurityPolicy.rs"]
pub mod HasContentSecurityPolicy;

use std::{collections::HashMap, sync::Arc};

use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
};

use serde_json::{Value, json};

use tauri::{Emitter, Manager};

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};

use crate::dev_log;
