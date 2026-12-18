//! # Mountain::ApplicationState::DTO::WebviewStateDTO
//!
//! ## What this is
//!
//! Webview panel state (camelCase: `Handle`, `ViewType`, `Title`,
//! `ContentOptions`, `PanelOptions`, `SideCarIdentifier`,
//! `ExtensionIdentifier`, `IsActive`, `IsVisible`, `Ready`, `Html`) with
//! `New` (handle/view type/sidecar/extension ≤128 bytes, title ≤256),
//! `SetFocus`, `SetVisibility`, `UpdateTitle`, `UpdateHtml`, `MarkReady` and
//! `IsDisplayed`.
//!
//! ## What it refuses
//!
//! - Overlong identifiers or title: error strings.
use Common::Webview::DTO;
use serde::{Deserialize, Serialize};
// For PanelOptions, etc.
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

/// A struct that holds the complete state for a single Webview panel instance.
/// stored in `ApplicationState` to track all active Webviews managed by
/// the host.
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
	#[serde(default, skip_serializing_if = "String::is_empty")]
	pub Html:String,
}

impl WebviewStateDTO {
	/// Creates a new WebviewStateDTO with validation.
	/// # Arguments
	/// * `Handle` - Unique Webview handle
	/// * `ViewType` - Extension-defined view type
	/// * `Title` - Panel title
	/// * `ContentOptions` - Web content options
	/// * `PanelOptions` - Panel behavior options
	/// * `SideCarIdentifier` - Sidecar process ID
	/// * `ExtensionIdentifier` - Extension ID
	/// # Returns
	/// Result containing the DTO or validation error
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
			Handle,
			ViewType,
			Title,
			ContentOptions,
			PanelOptions,
			SideCarIdentifier,
			ExtensionIdentifier,
			IsActive:false,
			IsVisible:false,
			Ready:false,
			Html:String::new(),
		})
	}

	/// Updates the focus state of the Webview.
	/// # Arguments
	/// * `IsActive` - New focus state
	pub fn SetFocus(&mut self, IsActive:bool) { self.IsActive = IsActive; }

	/// Updates the visibility state of the Webview.
	/// # Arguments
	/// * `IsVisible` - New visibility state
	pub fn SetVisibility(&mut self, IsVisible:bool) {
		self.IsVisible = IsVisible;
	}

	/// Updates the Webview title with validation.
	/// # Arguments
	/// * `Title` - New title
	/// # Returns
	/// Result indicating success or error if title too long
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

	/// Checks if the Webview is currently displayed (visible and focused).
	pub fn IsDisplayed(&self) -> bool { self.IsVisible || self.IsActive }

	/// Marks the Webview as ready (the extension's content reported
	/// `WebviewReady`).
	pub fn MarkReady(&mut self) { self.Ready = true; }

	/// Stores the panel's last HTML content (re-served on reveal).
	pub fn UpdateHtml(&mut self, Html:String) { self.Html = Html; }
}
