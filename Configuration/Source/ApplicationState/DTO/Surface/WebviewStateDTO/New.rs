//! # LibraryMountain::ApplicationState::DTO::Surface::WebviewStateDTO::New: New

impl Struct {
	/// Creates a new `Struct` with validation.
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
}

use Common::Webview::DTO;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Struct;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Support::MaxHandleLength::Const as MaxHandleLength;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Support::MaxViewTypeLength::Const as MaxViewTypeLength;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Support::MaxSidecarIdentifierLength::Const as MaxSidecarIdentifierLength;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Support::MaxExtensionIdentifierLength::Const as MaxExtensionIdentifierLength;
use crate::ApplicationState::DTO::Surface::WebviewStateDTO::Support::MaxTitleLength::Const as MaxTitleLength;
