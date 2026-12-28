//! # LibraryMountain::ExtensionManagement::Gallery::API::Download::Expected_SHA256: Expected_SHA256

/// Extracts a published SHA-256 digest for the selected VSIX from the registry
/// metadata: top-level `sha256`/`checksum`/`hash`, `files.*`, or
/// `properties.*` (string or `{ sha256, value }` object). Non-digest values
/// are ignored so malformed metadata never blocks an install.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Meta:&Value,
) -> Option<String> {

	fn Candidate(Value:&Value) -> Option<String> {
		match Value {
			Value::String(Text) if Is_SHA256_Hex::Fn(Text.trim()) => {
				Some(Text.trim().to_string())
			},

			Value::Object(Fields) => {
				for Key in ["sha256", "sha256sum", "hash", "value"] {
					if let Some(Text) = Fields.get(Key).and_then(Value::as_str)

					{
						if Is_SHA256_Hex::Fn(Text.trim()) {
							return Some(Text.trim().to_string());
						}
					}
				}

				None
			},

			_ => None,
		}
	}

	for Container in [Some(Meta), Meta.get("files"), Meta.get("properties")]
		.into_iter()
		.flatten()

	{
		for Key in ["sha256", "checksum", "hash"] {
			if let Some(Value) = Container.get(Key) {
				if let Some(Found) = Candidate(Value) {
					return Some(Found);
				}
			}
		}
	}

	None
}

use std::{
	cmp::Ordering,
	path::PathBuf,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};

use crate::ExtensionManagement::Gallery::API::Download::Is_SHA256_Hex;
