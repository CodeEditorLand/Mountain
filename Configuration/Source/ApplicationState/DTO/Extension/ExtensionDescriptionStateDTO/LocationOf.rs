//! # LibraryMountain::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::LocationOf: LocationOf

/// Reads the extension-location value from a serialized extension object,
/// accepting both the camelCase DTO key and the PascalCase key `GetExtension`
/// builds.
pub fn Fn(Extension:&Value) -> Option<&Value> {
	Extension
		.get("extensionLocation")
		.or_else(|| Extension.get("ExtensionLocation"))
}

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
