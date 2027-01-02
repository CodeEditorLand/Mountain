//! # LibraryMountain::ApplicationState::DTO::Extension::ProviderRegistrationDTO::New: creates a new provider registration DTO, refusing an overlong `SideCarIdentifier`

impl ExtensionProviderRegistrationDTO {
	/// Creates a new `Struct` with validation.
	///
	/// # Errors
	///
	/// Returns an error when `SideCarIdentifier` exceeds 128 bytes.
	pub fn New(
		Handle: u32,

		ProviderType: ProviderType::DTOProviderType,

		Selector: Value,

		SideCarIdentifier: String,

		ExtensionIdentifier: Value,
	) -> Result<Self, String> {
		// Validate sidecar identifier length
		if SideCarIdentifier.len() > MaxSidecarIdentifierLength {
			return Err(format!(
				"SideCarIdentifier exceeds maximum length of {} bytes",
				MaxSidecarIdentifierLength
			));
		}

		Ok(Self {
			ExtensionIdentifier,
			Handle,
			Options: None,
			ProviderType,
			Selector,
			SideCarIdentifier,
		})
	}
}

use Common::LanguageFeature::DTO::ProviderType;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ApplicationState::DTO::Extension::ProviderRegistrationDTO::{
	ExtensionProviderRegistrationDTO,
	MaxSidecarIdentifierLength::Const as MaxSidecarIdentifierLength,
};
