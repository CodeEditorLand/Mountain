//! # LibraryMountain::ApplicationState::DTO::Surface::WebviewStateDTO::New: creates a new webview state DTO, refusing overlong fields or title

impl SurfaceWebviewStateDTO {
	/// Creates a new `Struct` with validation.
	///
	/// # Errors
	///
	/// Returns an error when `Handle`, `ViewType`, `SideCarIdentifier` or
	/// `ExtensionIdentifier` exceeds 128 bytes, or `Title` exceeds 256 bytes.
	pub fn New(
		Handle: String,

		ViewType: String,

		Title: String,

		ContentOptions: DTO::WebviewDTORow,

		PanelOptions: Value,

		SideCarIdentifier: String,

		ExtensionIdentifier: String,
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
			HTML: String::new(),
			IsActive: false,
			IsVisible: false,
			PanelOptions,
			Ready: false,
			SideCarIdentifier,
			Title,
			ViewType,
		})
	}
}

use Common::Webview::DTO;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ApplicationState::DTO::Surface::WebviewStateDTO::{
	Support::{
		MaxExtensionIdentifierLength::Const as MaxExtensionIdentifierLength,
		MaxHandleLength::Const as MaxHandleLength,
		MaxSidecarIdentifierLength::Const as MaxSidecarIdentifierLength,
		MaxTitleLength::Const as MaxTitleLength,
		MaxViewTypeLength::Const as MaxViewTypeLength,
	},
	SurfaceWebviewStateDTO,
};
