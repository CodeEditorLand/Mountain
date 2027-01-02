//! # LibraryMountain::Environment::Interface::WebviewProvider::WebviewLifecycleState: lifecycle state of a webview panel
//!
//! ## Contract
//!
//! - `WebviewProviderWebviewLifecycleState`: serializable webview lifecycle
//!   state with variants `Unloaded`, `Loading`, `Loaded`, `Visible`, `Hidden`
//!   and `Disposed`.
//! - `MUST` serialize variant names as written (derive, no rename).
//!
//! ## Limits
//!
//! - Declaration only: does not enforce transitions or store state.

/// Lifecycle state of a webview panel.
///
/// Mirrors the VS Code webview state machine: Unloaded → Loading →
/// Loaded → Visible / Hidden → Disposed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WebviewProviderWebviewLifecycleState {
	/// Webview has been created but no content is loaded yet.
	Unloaded,

	/// Webview content is being fetched or prepared.
	Loading,

	/// Webview has finished loading its content.
	Loaded,

	/// Webview is currently visible to the user.
	Visible,

	/// Webview exists but is hidden from view.
	Hidden,

	/// Webview has been fully torn down and disposed.
	Disposed,
}

use serde::{Deserialize, Serialize};
