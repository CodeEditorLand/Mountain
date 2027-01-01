//! # LibraryMountain::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::CreateMinimal: CreateMinimal

impl ExtensionExtensionDescriptionStateDTO {
	/// Creates a minimal extension description for testing or placeholder use.
	///
	/// # Errors
	///
	/// Returns the validation error from `Validate` when the supplied fields
	/// exceed their caps.
	pub fn CreateMinimal(
		Identifier: Value,

		Name: String,

		Version: String,

		Publisher: String,
	) -> Result<Self, String> {
		let Description = Self {
			ActivationEvents: None,

			AIKey: None,

			API: None,

			Browser: None,

			Bugs: None,

			Capabilities: None,

			Categories: None,

			Contributes: None,

			ContributionRows: None,

			Description: None,

			DisplayName: None,

			EnabledAPIProposals: Vec::new(),

			Engines: serde_json::json!({ "vscode": "*" }),

			ExtensionDependencies: None,

			ExtensionKind: None,

			ExtensionLocation: serde_json::json!(null),

			ExtensionPack: None,

			HasPreReleaseVersion: false,

			Homepage: None,

			Icon: None,

			Identifier,

			InstalledTimestamp: None,

			IsApplicationScoped: false,

			IsBuiltin: false,

			IsMachineScoped: false,

			IsUnderDevelopment: false,

			IsWorkspaceScoped: false,

			Keywords: None,

			License: None,

			Main: None,

			ModuleType: None,

			Name: Name.clone(),

			Pinned: false,

			PreRelease: false,

			Preview: None,

			PublisherID: None,

			Publisher: Publisher.clone(),

			Repository: None,

			Source: None,

			TargetPlatform: None,

			UUID: None,

			Validations: None,

			Version: Version.clone(),
		};

		Description.Validate()?;

		Ok(Description)
	}
}

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO;
