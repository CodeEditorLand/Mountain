//! # LibraryMountain::ExtensionManagement::Profile::Members: profile extensions manifest
//!
//! ## Contract
//!
//! - `Scan(<Path>) -> Vec<Value>`: reads the profile's `extensions.json`
//!   manifest and returns its stored entries as a JSON array. A missing,
//!   unreadable, non-array or non-entry file is empty (upstream
//!   `FILE_NOT_FOUND` skip / lenient parse).
//! - `Identifiers(<Path>) -> Vec<String>`: lowercased extension ids listed in
//!   the profile's manifest, sorted and deduplicated.
//! - `Contains(<Path>, <ID>) -> bool`: whether the manifest lists `ID`
//!   (case-insensitive).
//! - `Add(<Path>, <ID>, <Version>, <Location>, <Metadata>) -> Vec<Value>`: adds
//!   or replaces one entry in the upstream stored shape (`identifier { id,
//!   uuid? }`, `version`, `location`, `relativeLocation`, `metadata?`): a
//!   same-id+version entry is replaced, a same-id entry with a different
//!   version is dropped (upstream `addExtensionsToProfile`) and the new entry
//!   is appended; the manifest is written atomically.
//! - `Remove(<Path>, <IDs>)`: drops every entry whose identifier matches one of
//!   `IDs` (case-insensitive) and writes the manifest atomically; a manifest
//!   with nothing to drop is not rewritten.
//! - `Update_Metadata(<Path>, <ID>, <Fields>)`: merges `Fields` into the
//!   matching `id`+version entry's `metadata` object (creating it when absent)
//!   and writes the manifest atomically; a missing entry is a no-op.
//! - `Location` entries: a manifest `location` may be a `file://` string or a
//!   `{ scheme, path }` URI object; both are preserved verbatim.
//! - `MUST` write the manifest through the shared `Hosted::File::Writes::WriteAtomic`
//!   owner (unique sibling temporary file + rename) so a crashed write leaves
//!   the previous manifest readable.
//! - Refuses malformed input by treating missing/malformed manifests as empty
//!   and logging a write failure without returning an error (mechanism:
//!   `match`, `dev_log!`).
//!
//! ## Limits
//!
//! - Membership only: the manifest never moves extension files; the extension
//!   files stay in the shared user extension root.
//! - `relativeLocation` is emitted only when the stored `Location` is directly
//!   under the shared user extension root; otherwise it is omitted.
//! - The parser validates entry shape leniently (`identifier.id` string is the
//!   only required field); an entry with a `location` string and no
//!   `relativeLocation` is kept so older writers are not dropped.

/// Reads the profile's extensions manifest entries.
pub fn Scan(Path: &std::path::Path) -> Vec<Value> {
	let Ok(Text) = std::fs::read_to_string(Path) else {
		return Vec::new();
	};

	match serde_json::from_str::<Value>(Text.trim()) {
		Ok(Value::Array(Entries)) => {
			Entries
				.into_iter()
				.filter(|Each| {
					Each.get("identifier")
						.and_then(|Identifier| Identifier.get("id"))
						.and_then(Value::as_str)
						.is_some_and(|ID| !ID.is_empty())
				})
				.collect()
		},

		_ => Vec::new(),
	}
}

/// Lowercased extension ids listed in the profile's manifest.
pub fn Identifiers(Path: &std::path::Path) -> Vec<String> {
	let mut Identifiers: Vec<String> = Scan(Path)
		.into_iter()
		.filter_map(|Entry| {
			Entry
				.get("identifier")
				.and_then(|Identifier| Identifier.get("id"))
				.and_then(Value::as_str)
				.map(|ID| ID.to_lowercase())
		})
		.collect();

	Identifiers.sort();

	Identifiers.dedup();

	Identifiers
}

/// Whether the manifest lists an identifier (case-insensitive).
pub fn Contains(Path: &std::path::Path, ID: &str) -> bool {
	Identifiers(Path).iter().any(|Each| Each.eq_ignore_ascii_case(ID))
}

/// Adds or replaces one entry in the profile's manifest and returns the new
/// entries.
pub fn Add(
	Path: &std::path::Path,

	ID: &str,

	Version: &str,

	Location: &Value,

	Metadata: Option<&Map<String, Value>>,
) -> Vec<Value> {
	let Key = ID.to_lowercase();

	let mut Entries: Vec<Value> = Scan(Path)
		.into_iter()
		.filter(|Entry| {
			let EntryID = entry_id(Entry).unwrap_or_default().to_lowercase();

			if EntryID != Key {
				return true;
			}

			// Drop the same-id entry: the new version replaces it (a different
			// version of the same id is removed by upstream
			// `addExtensionsToProfile`).
			false
		})
		.collect();

	let mut Stored = Map::new();

	Stored.insert("identifier".to_string(), json!({ "id": ID }));

	Stored.insert("version".to_string(), json!(Version));

	Stored.insert("location".to_string(), Location.clone());

	if let Some(Relative) = Relative_Location(Location) {
		Stored.insert("relativeLocation".to_string(), json!(Relative));
	}

	if let Some(Fields) = Metadata {
		Stored.insert("metadata".to_string(), Value::Object(Fields.clone()));
	}

	Entries.push(Value::Object(Stored));

	Write(Path, &Entries);

	Entries
}

/// Drops every entry for the given identifiers and writes the manifest.
pub fn Remove(Path: &std::path::Path, IDs: &[String]) {
	let Existing = Scan(Path);

	let Resolved: Vec<String> =
		IDs.iter().map(|ID| ID.to_lowercase()).collect();

	let Remaining: Vec<Value> = Existing
		.into_iter()
		.filter(|Entry| {
			let EntryID = entry_id(Entry).unwrap_or_default().to_lowercase();

			!Resolved.iter().any(|Each| Each == &EntryID)
		})
		.collect();

	if Remaining.len() != Scan(Path).len() {
		Write(Path, &Remaining);
	}
}

/// Merges metadata fields into the matching entry's `metadata` object.
pub fn Update_Metadata(
	Path: &std::path::Path,

	ID: &str,

	Fields: &Map<String, Value>,
) {
	let Key = ID.to_lowercase();

	let mut Entries = Scan(Path);

	let mut Changed = false;

	for Entry in Entries.iter_mut() {
		let EntryID = entry_id(Entry).unwrap_or_default().to_lowercase();

		if EntryID != Key {
			continue;
		}

		if let Value::Object(Stored) = Entry {
			let mut Merged = match Stored.get("metadata") {
				Some(Value::Object(Existing)) => Existing.clone(),

				_ => Map::new(),
			};

			for (Field, Value_) in Fields {
				Merged.insert(Field.clone(), Value_.clone());
			}

			Stored.insert("metadata".to_string(), Value::Object(Merged));

			Changed = true;
		}
	}

	if Changed {
		Write(Path, &Entries);
	}
}

/// Writes the manifest entries atomically, logging a failure instead of
/// returning it.
fn Write(Path: &std::path::Path, Entries: &[Value]) {
	let Text =
		serde_json::to_string(Entries).unwrap_or_else(|_| "[]".to_string());

	if let Some(Parent) = Path.parent() {
		let _ = std::fs::create_dir_all(Parent);
	}

	if let Err(Error) = Hosted::File::Writes::WriteAtomic::Fn(Path, &Text) {
		dev_log!(
			"extensions",
			"warn: [ProfileMembers] failed to write {}: {}",
			Path.display(),
			Error
		);
	}
}

/// The upstream `relativeLocation` for an entry whose location is directly
/// under the shared user extension root.
fn Relative_Location(Location: &Value) -> Option<String> {
	let Path = crate::IPC::WindServiceHandlers::Shared::Utilities::Path::PathExtraction::Fn::Fn(
		Location,
	)
	.ok()?;

	let Path = std::path::PathBuf::from(Path);

	let Root = crate::IPC::WindServiceHandlers::ExtensionManagement::Extension::UserExtensionDirectory::Fn();

	if Path.parent() == Some(Root.as_path()) {
		Path.file_name().map(|Each| Each.to_string_lossy().into_owned())
	} else {
		None
	}
}

fn entry_id(Entry: &Value) -> Option<&str> {
	Entry
		.get("identifier")
		.and_then(|Identifier| Identifier.get("id"))
		.and_then(Value::as_str)
}

use serde_json::{Map, Value, json};

use crate::dev_log;
