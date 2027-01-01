//! # LibraryMountain::ApplicationState::DTO::Surface::WebviewStateDTO: webview panel state
//!
//! ## Contract
//!
//! - `New(<Handle>, <ViewType>, <Title>, <ContentOptions>, <PanelOptions>,
//!   <SideCarIdentifier>, <ExtensionIdentifier>) -> Result<WebviewStateDTO,
//!   String>`: creates an inactive, hidden, not-ready panel with empty `HTML`.
//! - `SetFocus`, `SetVisibility`, `UpdateTitle`, `UpdateHTML`, `MarkReady`:
//!   mutate panel state; `UpdateTitle` enforces the title cap.
//! - `IsDisplayed() -> bool`: true when the panel is visible or focused.
//! - `MUST` serialise camelCase fields and keep `HTML` for re-serving on
//!   reveal.
//! - Refuses a handle, view type, sidecar or extension identifier over 128
//!   bytes and a title over 256 bytes (mechanism: `Result` with `String`).
//!
//! ## Limits
//!
//! - `UpdateHTML` does not validate or bound the HTML string.

/// Holds the complete state for a single Webview panel instance, tracked in
/// `ApplicationState`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceWebviewStateDTO {
	/// A unique UUID handle for this Webview instance.
	pub Handle: String,

	/// The view type of this Webview panel, as defined by the extension.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub ViewType: String,

	/// The current title of the Webview panel.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub Title: String,

	/// The content and security options for the Webview's content.
	pub ContentOptions: DTO::WebviewDTORow,

	/// The options controlling the behavior of the Webview panel itself.
	// DTO: WebviewPanelOptionsDTO
	pub PanelOptions: Value,

	/// The identifier of the sidecar process that owns this Webview.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub SideCarIdentifier: String,

	/// The identifier of the extension that owns this Webview.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub ExtensionIdentifier: String,

	/// A flag indicating if the Webview panel currently has focus.
	pub IsActive: bool,

	/// A flag indicating if the Webview panel is currently visible in the UI.
	pub IsVisible: bool,

	/// A flag indicating the extension's content has reported `WebviewReady`.
	#[serde(default)]
	pub Ready: bool,

	/// The last HTML set for this Webview panel; re-served on reveal so a
	/// restored panel paints its content without waiting for the extension.
	#[serde(
		default,
		skip_serializing_if = "String::is_empty",
		rename = "html",
		alias = "hTML"
	)]
	pub HTML: String,
}

mod Support;
pub mod New;
pub mod SetFocus;
pub mod SetVisibility;
pub mod UpdateTitle;
pub mod IsDisplayed;
pub mod MarkReady;
pub mod UpdateHTML;

use Common::Webview::DTO;
use serde::{Deserialize, Serialize};
use serde_json::Value;
