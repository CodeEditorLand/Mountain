//! # LibraryMountain::ApplicationState::DTO::WebviewStateDTO: webview panel state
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

use Common::Webview::DTO;

use serde::{Deserialize, Serialize};

use serde_json::Value;

/// Maximum handle length (UUID string)
const MaxHandleLength:usize = 128;

/// Maximum view type length
const MaxViewTypeLength:usize = 128;

/// Maximum sidecar identifier length
const MaxSidecarIdentifierLength:usize = 128;

/// Maximum extension identifier length
const MaxExtensionIdentifierLength:usize = 128;

/// Maximum title length
const MaxTitleLength:usize = 256;

/// Holds the complete state for a single Webview panel instance, tracked in
/// `ApplicationState`.
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WebviewStateDTO {

	/// A unique UUID handle for this Webview instance.
	pub Handle:String,

	/// The view type of this Webview panel, as defined by the extension.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub ViewType:String,

	/// The current title of the Webview panel.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub Title:String,

	/// The content and security options for the Webview's content.
	pub ContentOptions:DTO::Struct,

	/// The options controlling the behavior of the Webview panel itself.
	// DTO: WebviewPanelOptionsDTO
	pub PanelOptions: Value,

	/// The identifier of the sidecar process that owns this Webview.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub SideCarIdentifier:String,

	/// The identifier of the extension that owns this Webview.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub ExtensionIdentifier:String,

	/// A flag indicating if the Webview panel currently has focus.
	pub IsActive:bool,

	/// A flag indicating if the Webview panel is currently visible in the UI.
	pub IsVisible:bool,

	/// A flag indicating the extension's content has reported `WebviewReady`.
	#[serde(default)]
	pub Ready:bool,

	/// The last HTML set for this Webview panel; re-served on reveal so a
	/// restored panel paints its content without waiting for the extension.
	#[serde(
		default,
		skip_serializing_if = "String::is_empty",
		rename = "html"
	)]
	pub HTML:String,
}

impl WebviewStateDTO {
	/// Creates a new `WebviewStateDTO` with validation.
	///
	/// # Errors
	///
	/// Returns an error when `Handle`, `ViewType`, `SideCarIdentifier` or
	/// `ExtensionIdentifier` exceeds 128 bytes, or `Title` exceeds 256 bytes.
	pub fn New(
		Handle:String,

		ViewType:String,

		Title:String,

		ContentOptions:DTO::Struct,

		PanelOptions:Value,

		SideCarIdentifier:String,

		ExtensionIdentifier:String,
	) -> Result<Self, String> {
		// Validate handle length
		if Handle.len() > MaxHandleLength {
			return Err(format!(
				"Handle exceeds maximum length of {} bytes",
				MaxHandleLength
			));
		}

		// Validate view type length
		if ViewType.len() > MaxViewTypeLength {
			return Err(format!(
				"ViewType exceeds maximum length of {} bytes",
				MaxViewTypeLength
			));
		}

		// Validate title length
		if Title.len() > MaxTitleLength {
			return Err(format!(
				"Title exceeds maximum length of {} bytes",
				MaxTitleLength
			));
		}

		// Validate sidecar identifier length
		if SideCarIdentifier.len() > MaxSidecarIdentifierLength {
			return Err(format!(
				"SideCar identifier exceeds maximum length of {} bytes",
				MaxSidecarIdentifierLength
			));
		}

		// Validate extension identifier length
		if ExtensionIdentifier.len() > MaxExtensionIdentifierLength {
			return Err(format!(
				"Extension identifier exceeds maximum length of {} bytes",
				MaxExtensionIdentifierLength
			));
		}

		Ok(Self {
			ContentOptions,
			ExtensionIdentifier,
			Handle,
			HTML:String::new(),
			IsActive:false,
			IsVisible:false,
			PanelOptions,
			Ready:false,
			SideCarIdentifier,
			Title,
			ViewType,
		})
	}

	/// Updates the focus state of the Webview.
	pub fn SetFocus(&mut self, IsActive:bool) { self.IsActive = IsActive; }

	/// Updates the visibility state of the Webview.
	pub fn SetVisibility(&mut self, IsVisible:bool) {
		self.IsVisible = IsVisible;
	}

	/// Updates the Webview title with validation.
	///
	/// # Errors
	///
	/// Returns an error when `Title` exceeds 256 bytes.
	pub fn UpdateTitle(&mut self, Title:String) -> Result<(), String> {
		if Title.len() > MaxTitleLength {
			return Err(format!(
				"Title exceeds maximum length of {} bytes",
				MaxTitleLength
			));
		}

		self.Title = Title;

		Ok(())
	}

	/// Checks if the Webview is currently displayed (visible or focused).
	pub fn IsDisplayed(&self) -> bool { self.IsVisible || self.IsActive }

	/// Marks the Webview as ready (the extension's content reported
	/// `WebviewReady`).
	pub fn MarkReady(&mut self) { self.Ready = true; }

	/// Stores the panel's last HTML content (re-served on reveal).
	pub fn UpdateHTML(&mut self, HTML:String) { self.HTML = HTML; }
}
