//! # LibraryMountain::ExtensionManagement::Enablement::Metadata: persisted extension metadata
//!
//! ## Contract
//!
//! - `Get(<ID>) -> Option<Value>`: returns the stored metadata object for one
//!   extension id (case-insensitive), or `None` when the extension has no
//!   persisted metadata.
//! - `All() -> Map<String, Value>`: returns the whole persisted map keyed by
//!   lowercased extension id in one read.
//! - `Merge(<ID>, <Fields>) -> Value`: merges every field of `Fields` into the
//!   persisted object for the id (creating the entry when missing), writes the
//!   file atomically and returns the merged object.
//! - `Remove(<ID>)`: drops the base entry for the id and every profile-scoped
//!   `<id>@<profile location>` entry; a missing id is a no-op.
//! - `Apply(<Description>)`: overlays the persisted metadata fields (`pinned`,
//!   `preRelease`, `isApplicationScoped`, `isMachineScoped`,
//!   `isWorkspaceScoped`, `hasPreReleaseVersion`, `publisherId`, `uuid`,
//!   `installedTimestamp`, `source`, `validations`) onto a scanned
//!   `ExtensionDescriptionStateDTO`.
//! - `Apply_With(<Description>, <Persisted>)`: the same overlay against a map
//!   already loaded with `All`, for callers scanning many extensions.
//! - `Merge_Profile(<ID>, <Fields>, <ProfileLocation>) -> Value`: merges the
//!   fields into the base entry for the id and, when `ProfileLocation` is
//!   `Some`, into a profile-scoped entry keyed `<lowercased id>@<location>`;
//!   both are written atomically. The base entry stays the scan default.
//! - `Apply_With_Profile(<Description>, <Persisted>, <ProfileLocation>)`: the
//!   overlay selects the profile-scoped entry when one exists and otherwise
//!   falls back to the base entry, so a caller that knows the profile sees that
//!   profile's pinned/preRelease/scope flags.
//! - `Path() -> PathBuf`: the metadata file is
//!   `<FiddeeRoot>/extensions.metadata.json`.
//! - Refuses a missing, unreadable or malformed metadata file by treating it as
//!   empty (mechanism: `match` on read/parse), and a failed write is logged and
//!   swallowed (mechanism: best-effort `dev_log!`).
//!
//! ## Limits
//!
//! - The store is a JSON object keyed by lowercased extension id; a
//!   profile-scoped entry is an additional `<id>@<profile location>` key beside
//!   the base id key. There is no per-workspace scope, and a scan overlay that
//!   does not pass a profile location sees only the base entry.
//! - Writes are serialised in-process by a mutex, but two processes writing the
//!   same file can still lose an update.
//! - Only the listed fields are projected onto the DTO; unknown keys stay in
//!   the JSON file untouched.
//! - `Remove` is called by the uninstall handler; an install does not clear a
//!   stale entry.

use std::{fs, path::PathBuf, sync::OnceLock};

use parking_lot::Mutex;
use serde_json::{Map, Value, json};

use crate::{
	ApplicationState::DTO::ExtensionDescriptionStateDTO::ExtensionDescriptionStateDTO,
	dev_log,
};

/// Serialises load-modify-save cycles in this process.
static Lock:OnceLock<Mutex<()>> = OnceLock::new();

/// The in-process metadata file lock.
fn Guard() -> &'static Mutex<()> { Lock.get_or_init(|| Mutex::new(())) }

/// The persisted metadata file path.
pub fn Path() -> PathBuf {
	crate::IPC::WindServiceHandlers::Utilities::FiddeeRoot::Fn()
		.join("extensions.metadata.json")
}

/// Reads the metadata map; a missing or malformed file is empty.
fn Load() -> Map<String, Value> {
	match fs::read_to_string(Path()) {
		Ok(Text) => {
			match serde_json::from_str::<Value>(&Text) {
				Ok(Value::Object(Entries)) => Entries,

				_ => Map::new(),
			}
		},

		Err(_) => Map::new(),
	}
}

/// Writes the metadata map through a sibling temporary file.
fn Save(Entries:&Map<String, Value>) {
	let Target = Path();

	if let Some(Parent) = Target.parent() {
		let _ = fs::create_dir_all(Parent);
	}

	let Text = serde_json::to_string_pretty(&Value::Object(Entries.clone()))
		.unwrap_or_else(|_| "{}".to_string());

	let Temp = Target.with_extension("json.tmp");

	if fs::write(&Temp, &Text).is_err() {
		let _ = fs::write(&Target, &Text);

		return;
	}

	if fs::rename(&Temp, &Target).is_err() {
		// Windows refuses to rename onto an existing file; replace the target
		// once and fall back to a direct write if the retry fails too.
		let _ = fs::remove_file(&Target);

		if fs::rename(&Temp, &Target).is_err() {
			let _ = fs::remove_file(&Temp);

			if let Err(Error) = fs::write(&Target, &Text) {
				dev_log!(
					"extensions",
					"warn: [ExtensionMetadata] failed to write {}: {}",
					Target.display(),
					Error
				);
			}
		}
	}
}

/// The stored metadata object for one extension id, if any.
pub fn Get(ID:&str) -> Option<Value> {
	let _Guard = Guard().lock();

	Load().get(&ID.to_lowercase()).cloned()
}

/// The whole persisted metadata map, keyed by lowercased extension id.
pub fn All() -> Map<String, Value> {
	let _Guard = Guard().lock();

	Load()
}

/// The profile-scoped key for one id and serialized profile location.
fn Profile_Key(ID:&str, ProfileLocation:&str) -> String {
	format!("{}@{}", ID.to_lowercase(), ProfileLocation)
}

/// Merges `Fields` into one map entry, creating it when missing.
fn Merge_Fields(
	Entries:&mut Map<String, Value>,

	Key:&str,

	Fields:&Map<String, Value>,
) -> Value {
	let mut Merged = Entries.get(Key).cloned().unwrap_or_else(|| json!({}));

	match Merged {
		Value::Object(ref mut Existing) => {
			for (Field, Each) in Fields {
				Existing.insert(Field.clone(), Each.clone());
			}
		},

		_ => {
			Merged = Value::Object(Fields.clone());
		},
	}

	Entries.insert(Key.to_string(), Merged.clone());

	Merged
}

/// Merges `Fields` into the persisted object for `ID` and returns the merged
/// object.
pub fn Merge(ID:&str, Fields:&Map<String, Value>) -> Value {
	let _Guard = Guard().lock();

	let mut Entries = Load();

	let Key = ID.to_lowercase();

	let Merged = Merge_Fields(&mut Entries, &Key, Fields);

	Save(&Entries);

	Merged
}

/// Merges `Fields` into the base entry for `ID` and, when `ProfileLocation` is
/// supplied, into the profile-scoped entry for that location as well.
///
/// The base entry remains the scan default; the scoped entry lets
/// `Apply_With_Profile` return that profile's flags without changing the base.
pub fn Merge_Profile(
	ID:&str,

	Fields:&Map<String, Value>,

	ProfileLocation:Option<&str>,
) -> Value {
	let _Guard = Guard().lock();

	let mut Entries = Load();

	let Key = ID.to_lowercase();

	let Merged = Merge_Fields(&mut Entries, &Key, Fields);

	if let Some(Location) = ProfileLocation.filter(|Each| !Each.is_empty()) {
		let Scoped = Profile_Key(&Key, Location);

		let _ = Merge_Fields(&mut Entries, &Scoped, Fields);
	}

	Save(&Entries);

	Merged
}

/// Removes the persisted metadata for one extension id.
pub fn Remove(ID:&str) {
	let _Guard = Guard().lock();

	let mut Entries = Load();

	let Base = ID.to_lowercase();

	let Prefix = format!("{}@", Base);

	let Removed = Entries.remove(&Base).is_some();

	// A profile-scoped entry lives beside the base entry under
	// `<id>@<profile location>`; uninstalling drops every scope for the id.
	let Scoped:Vec<String> = Entries
		.keys()
		.filter(|Key| Key.starts_with(&Prefix))
		.cloned()
		.collect();

	for Key in &Scoped {
		Entries.remove(Key);
	}

	if Removed || !Scoped.is_empty() {
		Save(&Entries);
	}
}

/// The canonical identifier string of one description.
fn Identifier_String(Description:&ExtensionDescriptionStateDTO) -> String {
	Description
		.Identifier
		.get("value")
		.and_then(Value::as_str)
		.filter(|Each| !Each.is_empty())
		.map(str::to_string)
		.unwrap_or_else(|| {
			if Description.Publisher.is_empty() {
				Description.Name.clone()
			} else {
				format!("{}.{}", Description.Publisher, Description.Name)
			}
		})
}

/// Overlays the persisted metadata fields onto a scanned description.
pub fn Apply(Description:&mut ExtensionDescriptionStateDTO) {
	let Persisted = All();

	Apply_With(Description, &Persisted);
}

/// Overlays the persisted metadata fields onto a scanned description from a
/// map already loaded with `All`.
pub fn Apply_With(
	Description:&mut ExtensionDescriptionStateDTO,

	Persisted:&Map<String, Value>,
) {
	Apply_With_Profile(Description, Persisted, None);
}

/// Overlays the persisted metadata fields for one profile onto a scanned
/// description; the profile-scoped entry wins over the base entry when both
/// exist.
pub fn Apply_With_Profile(
	Description:&mut ExtensionDescriptionStateDTO,

	Persisted:&Map<String, Value>,

	ProfileLocation:Option<&str>,
) {
	let ID = Identifier_String(Description);

	let Base = ID.to_lowercase();

	let Scoped = ProfileLocation
		.filter(|Each| !Each.is_empty())
		.map(|Location| Profile_Key(&Base, Location));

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
