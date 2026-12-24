//! # LibraryMountain::ExtensionManagement::Enablement::Metadata::Overlay::Apply_With_Profile: Apply_With_Profile

/// Overlays the persisted metadata fields for one profile onto a scanned
/// description; the profile-scoped entry wins over the base entry when both
/// exist.
pub fn Fn(
	Description:&mut ExtensionDescriptionStateDTO,

	Persisted:&Map<String, Value>,

	ProfileLocation:Option<&str>,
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

	if let Some(Flag) = Fields.get("pinned").and_then(Value::as_bool) {
		Description.Pinned = Flag;
	}

	if let Some(Flag) = Fields.get("preRelease").and_then(Value::as_bool) {
		Description.PreRelease = Flag;
	}

	if let Some(Flag) =
		Fields.get("isApplicationScoped").and_then(Value::as_bool)
	{
		Description.IsApplicationScoped = Flag;
	}

	if let Some(Flag) = Fields.get("isMachineScoped").and_then(Value::as_bool) {
		Description.IsMachineScoped = Flag;
	}

	if let Some(Flag) = Fields.get("isWorkspaceScoped").and_then(Value::as_bool)
	{
		Description.IsWorkspaceScoped = Flag;
	}

	if let Some(Flag) =
		Fields.get("hasPreReleaseVersion").and_then(Value::as_bool)
	{
		Description.HasPreReleaseVersion = Flag;
	}

	if let Some(Text) = Fields.get("publisherId").and_then(Value::as_str) {
		Description.PublisherId = Some(Text.to_string());
	}

	if let Some(Text) = Fields.get("uuid").and_then(Value::as_str) {
		Description.UUID = Some(Text.to_string());
	}

	if let Some(Number) =
		Fields.get("installedTimestamp").and_then(Value::as_u64)
	{
		Description.InstalledTimestamp = Some(Number);
	}

	if let Some(Text) = Fields.get("source").and_then(Value::as_str) {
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
	ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
	dev_log,
};

use crate::ExtensionManagement::Enablement::Metadata::Overlay::Identifier_String;
use crate::ExtensionManagement::Enablement::Metadata::Store::Profile_Key;
