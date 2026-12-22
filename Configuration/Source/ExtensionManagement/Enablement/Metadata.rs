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
//! - `Remove(<ID>)`: drops the persisted entry for the id; a missing entry is
//!   a no-op.
//! - `Apply(<Description>)`: overlays the persisted metadata fields
//!   (`pinned`, `preRelease`, `isApplicationScoped`, `isMachineScoped`,
//!   `isWorkspaceScoped`, `hasPreReleaseVersion`, `publisherId`, `uuid`,
//!   `installedTimestamp`, `source`, `targetPlatform`, `validations`) onto a
//!   scanned `ExtensionDescriptionStateDTO`.
//! - `Apply_With(<Description>, <Persisted>)`: the same overlay against a map
//!   already loaded with `All`, for callers scanning many extensions.
//! - `Path() -> PathBuf`: the metadata file is
//!   `<FiddeeRoot>/extensions.metadata.json`.
//! - Refuses a missing, unreadable or malformed metadata file by treating it
//!   as empty (mechanism: `match` on read/parse), and a failed write is logged
//!   and swallowed (mechanism: best-effort `dev_log!`).
//!
//! ## Limits
//!
//! - The store is one flat JSON object keyed by lowercased extension id; it is
//!   not scoped per profile or per workspace.
//! - Writes are serialised in-process by a mutex, but two processes writing
//!   the same file can still lose an update.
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
fn Guard() -> &'static Mutex<()> {
	Lock.get_or_init(|| Mutex::new(()))
}

/// The persisted metadata file path.
pub fn Path() -> PathBuf {
	crate::IPC::WindServiceHandlers::Utilities::FiddeeRoot::Fn()
		.join("extensions.metadata.json")
}

/// Reads the metadata map; a missing or malformed file is empty.
fn Load() -> Map<String, Value> {
	match fs::read_to_string(Path()) {
		Ok(Text) => match serde_json::from_str::<Value>(&Text) {
			Ok(Value::Object(Entries)) => Entries,

			_ => Map::new(),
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

/// Merges `Fields` into the persisted object for `ID` and returns the merged
/// object.
pub fn Merge(ID:&str, Fields:&Map<String, Value>) -> Value {
	let _Guard = Guard().lock();

	let mut Entries = Load();

	let Key = ID.to_lowercase();

	let mut Merged = Entries.get(&Key).cloned().unwrap_or_else(|| json!({}));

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

	Entries.insert(Key, Merged.clone());

	Save(&Entries);

	Merged
}

/// Removes the persisted metadata for one extension id.
pub fn Remove(ID:&str) {
	let _Guard = Guard().lock();

	let mut Entries = Load();

	if Entries.remove(&ID.to_lowercase()).is_some() {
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
	let ID = Identifier_String(Description);

	let Some(Value::Object(Fields)) =
		Persisted.get(&ID.to_lowercase())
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

	if let Some(Flag) =
		Fields.get("isWorkspaceScoped").and_then(Value::as_bool)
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

	if Description.TargetPlatform.is_none() {
		if let Some(Text) = Fields.get("targetPlatform").and_then(Value::as_str)
		{
			if !Text.trim().is_empty()
				&& Text != "undefined"
				&& Text != "universal"
			{
				Description.TargetPlatform = Some(Text.to_string());
			}
		}
	}

	if let Some(Validations) = Fields.get("validations") {
		if !Validations.is_null() {
			Description.Validations = Some(Validations.clone());
		}
	}
}
