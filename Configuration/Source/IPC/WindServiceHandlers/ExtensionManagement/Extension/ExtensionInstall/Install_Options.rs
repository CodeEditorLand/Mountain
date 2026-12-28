//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Extension::ExtensionInstall::Install_Options: install option readers
//!
//! ## Contract
//!
//! - `Operation(Options) -> u64`: the VS Code `InstallOperation` ordinal the
//!   workbench sent (`None = 1`, `Install = 2`, `Update = 3`, `Migrate = 4`);
//!   an absent or unknown value is `Install` (2).
//! - `ProfileLocation(Options) -> Option<Value>`: the `profileLocation` URI
//!   object of the install options, when present.
//! - `Metadata(Options, Gallery, Existing, IsGallery) -> Map<String, Value>`:
//!   the persisted metadata fields an install request contributes (`pinned`,
//!   `preRelease`, `isApplicationScoped`, `isMachineScoped`,
//!   `hasPreReleaseVersion`, `source`, `installedTimestamp`, `uuid`,
//!   `publisherId`), mirroring VS Code's `InstallExtensionInProfileTask`.
//! - `Persist(Identifier, Fields, ProfileLocation).await`: merges those fields
//!   into the persisted metadata record (base and profile-scoped entry) and the
//!   process-local overlay so the returned envelope and the next
//!   `extensions:getInstalled` read agree.
//!
//! ## Limits
//!
//! - `installedTimestamp` is the host clock at commit time; the VSIX
//!   `__metadata` timestamp is not consulted.
//! - Only the fields `Metadata::Overlay::Apply` knows are persisted; unknown
//!   install options are ignored.

/// The VS Code `InstallOperation` ordinal an install request carries.
pub(crate) fn Operation(Options:Option<&Value>) -> u64 {

	match Options.and_then(|Each| Each.get("operation")).and_then(Value::as_u64)

	{
		Some(3) => 3,

		Some(4) => 4,

		_ => 2,
	}
}

/// The `profileLocation` URI object the install options name, when present.
pub(super) fn ProfileLocation(Options:Option<&Value>) -> Option<Value> {

	Options
		.and_then(|Each| Each.get("profileLocation"))
		.filter(|Location| Location.is_object())
		.cloned()
}

/// The persisted metadata fields one install request contributes.
pub(super) fn Metadata(
	Options:Option<&Value>,

	Gallery:Option<&Value>,

	Existing:Option<&ExtensionDescriptionStateDTO>,

	IsGallery:bool,
) -> Map<String, Value> {

	let OptionFlag = |Key:&str| -> Option<bool> {
		Options.and_then(|Each| Each.get(Key)).and_then(Value::as_bool)
	};

	let GalleryPropertyFlag = |Key:&str| -> Option<bool> {
		Gallery
			.and_then(|Each| Each.get("properties"))
			.and_then(|Properties| Properties.get(Key))
			.and_then(Value::as_bool)
	};

	let GalleryPreRelease =
		GalleryPropertyFlag("isPreReleaseVersion").unwrap_or(false);

	let GalleryHasPreReleaseVersion = Gallery
		.and_then(|Each| Each.get("hasPreReleaseVersion"))
		.and_then(Value::as_bool)
		.unwrap_or(false);

	let Pinned = match OptionFlag("installGivenVersion") {
		Some(true) => true,

		_ => {
			OptionFlag("pinned")
				.or_else(|| Existing.map(|Each| Each.Pinned))
				.unwrap_or(false)
		},
	};

	let PreRelease = match OptionFlag("preRelease") {
		Some(Flag) => Flag,

		None => {
			OptionFlag("installPreReleaseVersion").unwrap_or(false)

				|| GalleryPreRelease
				|| Existing.map(|Each| Each.PreRelease).unwrap_or(false)
		},
	};

	let HasPreReleaseVersion =
		Existing.map(|Each| Each.HasPreReleaseVersion).unwrap_or(false)

			|| GalleryPreRelease
			|| GalleryHasPreReleaseVersion;

	let IsApplicationScoped = OptionFlag("isApplicationScoped")
		.unwrap_or(false)

		|| Existing.map(|Each| Each.IsApplicationScoped).unwrap_or(false);

	let IsMachineScoped = OptionFlag("isMachineScoped").unwrap_or(false)

		|| Existing.map(|Each| Each.IsMachineScoped).unwrap_or(false);

	let NowMilliseconds = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Each| Each.as_millis() as u64)
		.unwrap_or(0);

	let mut Fields = Map::new();

	Fields.insert("pinned".to_string(), Value::Bool(Pinned));

	Fields.insert("preRelease".to_string(), Value::Bool(PreRelease));

	Fields.insert(
		"isApplicationScoped".to_string(),

		Value::Bool(IsApplicationScoped),
	);

	Fields.insert("isMachineScoped".to_string(), Value::Bool(IsMachineScoped));

	Fields.insert(
		"hasPreReleaseVersion".to_string(),

		Value::Bool(HasPreReleaseVersion),
	);

	Fields.insert(
		"source".to_string(),

		Value::String(match IsGallery {
			true => "gallery".to_string(),

			false => "vsix".to_string(),
		}),
	);

	Fields.insert("installedTimestamp".to_string(), json!(NowMilliseconds));

	let GalleryUUID = Gallery
		.and_then(|Each| Each.get("identifier"))
		.and_then(|Identifier| Identifier.get("uuid"))
		.and_then(Value::as_str)
		.map(str::to_string)
		.or_else(|| Existing.and_then(|Each| Each.UUID.clone()));

	if let Some(UUID) = GalleryUUID {
		Fields.insert("uuid".to_string(), Value::String(UUID));
	}

	let GalleryPublisherID = Gallery
		.and_then(|Each| Each.get("publisherId"))
		.and_then(Value::as_str)
		.map(str::to_string)
		.or_else(|| Existing.and_then(|Each| Each.PublisherID.clone()));

	if let Some(PublisherID) = GalleryPublisherID {
		Fields.insert("publisherId".to_string(), Value::String(PublisherID));
	}

	Fields
}

/// Persists the install metadata fields for the base entry and the profile
/// entry the request named, and mirrors them into the process-local overlay.
pub(super) async fn Persist(
	Identifier:&str,

	Fields:&Map<String, Value>,

	ProfileLocation:Option<&str>,
) {

	let Key = Identifier.to_lowercase();

	let _ =
		crate::ExtensionManagement::Enablement::Metadata::Record::Merge_Profile::Fn(
			&Key,

			Fields,

			ProfileLocation,
		);

	#[cfg(not(feature = "ReactorExtensionMetadata"))]
	let _ =
		crate::ApplicationState::State::FeatureState::ExtensionMetadata::Merge::Fn(
			&Key, Fields,
		);

	#[cfg(feature = "ReactorExtensionMetadata")]
	let _ =
		crate::ApplicationState::State::FeatureState::ExtensionMetadata::Merge::Fn(
			&Key, Fields,
		)
		.await;
}

use serde_json::{Map, Value, json};

use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO;

#[cfg(test)]
mod tests {
	use super::*;

	#[test]
	fn reads_operation_and_profile_location() {
		assert_eq!(Operation(None), 2);

		assert_eq!(Operation(Some(&json!({}))), 2);

		assert_eq!(Operation(Some(&json!({ "operation": 2 }))), 2);

		assert_eq!(Operation(Some(&json!({ "operation": 3 }))), 3);

		assert_eq!(Operation(Some(&json!({ "operation": 4 }))), 4);

		assert_eq!(Operation(Some(&json!({ "operation": 99 }))), 2);

		let Location = json!({
			"$mid": 1,
			"authority": "",
			"fragment": "",
			"path": "/User/extensions.json",
			"query": "",
			"scheme": "vscode-userdata"
		});

		assert_eq!(
			ProfileLocation(Some(&json!({ "profileLocation": Location }))),

			Some(Location.clone())
		);

		assert_eq!(ProfileLocation(Some(&json!({}))), None);

		assert_eq!(
			ProfileLocation(Some(&json!({ "profileLocation": "not-a-uri" }))),

			None
		);
	}

	#[test]
	fn builds_gallery_metadata_from_options_and_existing() {
		let Gallery = json!({
			"identifier": { "id": "acme.hello", "uuid": "11111111-2222-3333-4444-555555555555" },
			"properties": { "isPreReleaseVersion": true },
			"publisherId": "acme-publisher"
		});

		let Options = json!({
			"isApplicationScoped": false,
			"isMachineScoped": true,
			"operation": 3,
			"pinned": true,
			"profileLocation": { "path": "/User/extensions.json", "scheme": "vscode-userdata" }
		});

		let Fields = Metadata(Some(&Options), Some(&Gallery), None, true);

		assert_eq!(Fields.get("pinned"), Some(&json!(true)));

		assert_eq!(Fields.get("preRelease"), Some(&json!(true)));

		assert_eq!(Fields.get("hasPreReleaseVersion"), Some(&json!(true)));

		assert_eq!(Fields.get("isMachineScoped"), Some(&json!(true)));

		assert_eq!(Fields.get("isApplicationScoped"), Some(&json!(false)));

		assert_eq!(Fields.get("source"), Some(&json!("gallery")));

		assert_eq!(
			Fields.get("uuid"),

			Some(&json!("11111111-2222-3333-4444-555555555555"))
		);

		assert_eq!(Fields.get("publisherId"), Some(&json!("acme-publisher")));

		assert!(
			Fields.get("installedTimestamp").and_then(Value::as_u64).is_some()
		);
	}

	#[test]
	fn preserves_existing_metadata_and_marks_local_installs() {
		let Existing:ExtensionDescriptionStateDTO =
			serde_json::from_value(json!({
				"hasPreReleaseVersion": true,
				"isApplicationScoped": true,
				"isMachineScoped": true,
				"pinned": true,
				"preRelease": true
			}))
			.expect("minimal description");

		let Fields = Metadata(
			Some(&json!({ "installPreReleaseVersion": false })),

			None,

			Some(&Existing),

			false,
		);

		assert_eq!(Fields.get("pinned"), Some(&json!(true)));

		assert_eq!(Fields.get("preRelease"), Some(&json!(true)));

		assert_eq!(Fields.get("hasPreReleaseVersion"), Some(&json!(true)));

		assert_eq!(Fields.get("isApplicationScoped"), Some(&json!(true)));

		assert_eq!(Fields.get("isMachineScoped"), Some(&json!(true)));

		assert_eq!(Fields.get("source"), Some(&json!("vsix")));

		// An explicit pinned=false clears the existing pin; an explicit
		// preRelease=false overrides the gallery's pre-release flag.
		let Cleared = Metadata(
			Some(&json!({ "pinned": false, "preRelease": false })),

			Some(&json!({ "properties": { "isPreReleaseVersion": true } })),

			Some(&Existing),

			true,
		);

		assert_eq!(Cleared.get("pinned"), Some(&json!(false)));

		assert_eq!(Cleared.get("preRelease"), Some(&json!(false)));

		// `installGivenVersion` pins the installed version even without a
		// `pinned` flag.
		let Given = Metadata(
			Some(&json!({ "installGivenVersion": true })),

			None,

			None,

			true,
		);

		assert_eq!(Given.get("pinned"), Some(&json!(true)));
	}
}
