//! # LibraryMountain::Environment::Interface::WebviewProvider::Lifecycle: webview panel lifecycle
//!
//! ## Contract
//!
//! - `CreateWebviewPanelImpl(<Environment>, <ExtensionData>, <ViewType>,
//!   <Title>, <ShowOptions>, <PanelOptions>, <ContentOptions>) ->
//!   Result<String, Error_Common::Enum>`: mints a UUID handle, validates
//!   content options, stores a `WebviewStateDTO` (`SideCarIdentifier =
//!   "cocoon-main"`), builds a Tauri window at the localhost `WebviewHost` URL
//!   with an initial-state script (including the classified theme kind and any
//!   cached HTML) and a navigation policy (loopback `http`/`https`, Tauri
//!   schemes and registered custom schemes only), installs the message
//!   listener, creates the panel runtime entry, starts the 500 ms visibility
//!   monitor (pauses/resumes the content script), re-serves cached HTML through
//!   `WebviewSetHTML`, emits `WebviewCreated` and returns the handle.
//! - `DisposeWebviewPanelImpl(<Environment>, <Handle>) -> Result<(),
//!   Error_Common::Enum>`: removes the message listener, aborts the visibility
//!   monitor, removes the runtime entry, closes the window (warning on
//!   failure), removes `ActiveWebviews` state and emits `WebviewDisposed`.
//! - `RevealWebviewPanelImpl(<Environment>, <Handle>, <ShowOptions>) ->
//!   Result<(), Error_Common::Enum>`: shows and focuses the window, sets
//!   `IsVisible`, emits `WebviewRevealed` and re-emits stored HTML when
//!   non-empty.
//! - Refuses unparseable content options with
//!   `Error_Common::Enum::InvalidArgument` (mechanism: `serde_json::from_value`
//!   `Result`), window create/show/focus failure with
//!   `UserInterfaceInteraction`, and an emit failure with `IPCError`
//!   (mechanism: `map_err`); a missing window on dispose or reveal is skipped
//!   (mechanism: `match`).
//!
//! ## Limits
//!
//! - Accepts and ignores `ShowOptions` in create and reveal.
//! - Cached HTML is keyed by `(extension, view type)` and comes from the
//!   process-wide `Cache`; the initial state snapshot may be read before the
//!   page's own listener is ready, so the HTML is also emitted after the
//!   message listener is installed.
//! - Falls back to `http://localhost:15536/Mountain/WebviewHost`, then to
//!   `WebviewURL::App("WebviewHost.html")` if the URL does not parse.
//! - Dispose does not fail when closing the window fails; it only logs.
//! - The localhost port fallback is hard-coded.
//! - The navigation policy denies non-loopback `http`/`https` top-level
//!   navigation; a custom protocol scheme must be registered on the panel
//!   first, and Tauri still needs an app-level URI-scheme handler to serve it.
//! - The visibility monitor is a poll, not a native event; a hidden/shown
//!   transition shorter than 500 ms can be missed.

/// CreateWebviewPanelImpl.
#[path = "Lifecycle/CreateWebviewPanelImpl.rs"]
pub mod CreateWebviewPanelImpl;

/// CreateWebviewPanelInner.
#[path = "Lifecycle/CreateWebviewPanelInner.rs"]
pub mod CreateWebviewPanelInner;

/// DisposeWebviewPanelImpl.
#[path = "Lifecycle/DisposeWebviewPanelImpl.rs"]
pub mod DisposeWebviewPanelImpl;

/// DisposeWebviewPanelInner.
#[path = "Lifecycle/DisposeWebviewPanelInner.rs"]
pub mod DisposeWebviewPanelInner;

/// RevealWebviewPanelImpl.
#[path = "Lifecycle/RevealWebviewPanelImpl.rs"]
pub mod RevealWebviewPanelImpl;

/// RevealWebviewPanelInner.
#[path = "Lifecycle/RevealWebviewPanelInner.rs"]
pub mod RevealWebviewPanelInner;

use Common::{Error::Common as Error_Common, IPC::SkyEvent, Webview};

use serde_json::{Value, json};

use tauri::{Emitter, Manager, WebviewWindowBuilder};

use uuid::Uuid;

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};

use crate::{
	ApplicationState::DTO::Surface::WebviewStateDTO::Struct as WebviewStateDTO,
	dev_log,
};
