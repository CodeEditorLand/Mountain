//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Overlay::Apply_With_Profile: Apply_With_Profile

/// Overlays the persisted metadata fields for one profile onto a scanned
/// description; the profile-scoped entry wins over the base entry when both
/// exist.
pub fn Fn(
	Description: &mut ExtensionDescriptionStateDTO,

	Persisted: &Map<String, Value>,

	ProfileLocation: Option<&str>,
) {
	let ID = Identifier_String::Fn(Description);

	let Base = ID.to_lowercase();

	let Scoped = ProfileLocation
		.filter(|Each| !Each.is_empty())
		.map(|Location| Profile_Key::Fn(&Base, Location));

	let Some(Value::Object(Fields)) = Scoped
		.as_ref()
		.and_then(|Key| Persisted.get(Key))
		.or_else(|| Persisted.get(&Base))
	else {
		return;
	};

	if let Some(Flag) = M!(Fields |> Key("pinned") |> Flagged) {
		Description.Pinned = Flag;
	}

	if let Some(Flag) = M!(Fields |> Key("preRelease") |> Flagged) {
		Description.PreRelease = Flag;
	}

	if let Some(Flag) = M!(Fields |> Key("isApplicationScoped") |> Flagged) {
		Description.IsApplicationScoped = Flag;
	}

	if let Some(Flag) = M!(Fields |> Key("isMachineScoped") |> Flagged) {
		Description.IsMachineScoped = Flag;
	}

	if let Some(Flag) = M!(Fields |> Key("isWorkspaceScoped") |> Flagged) {
		Description.IsWorkspaceScoped = Flag;
	}

	if let Some(Flag) = M!(Fields |> Key("hasPreReleaseVersion") |> Flagged) {
		Description.HasPreReleaseVersion = Flag;
	}

	if let Some(Text) = M!(Fields |> Key("publisherId") |> Texted) {
		Description.PublisherID = Some(Text.to_string());
	}

	if let Some(Text) = M!(Fields |> Key("uuid") |> Texted) {
		Description.UUID = Some(Text.to_string());
	}

	if let Some(Number) = M!(Fields |> Key("installedTimestamp") |> Numbered) {
		Description.InstalledTimestamp = Some(Number);
	}

	if let Some(Text) = M!(Fields |> Key("source") |> Texted) {
		Description.Source = Some(Text.to_string());
	}

	if let Some(Validations) = Fields.get("validations") {
		if !Validations.is_null() {
			Description.Validations = Some(Validations.clone());
		}
	}
}

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;
use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	ExtensionManagement::Enablement::Metadata::{
		Overlay::Identifier_String,
		Store::Profile_Key,
	},
	dev_log,
};
