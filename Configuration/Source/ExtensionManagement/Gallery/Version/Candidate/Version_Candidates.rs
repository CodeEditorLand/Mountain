//! # LibraryMountain::ExtensionManagement::Gallery::Version::Candidate::Version_Candidates: Version_Candidates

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

use crate::ExtensionManagement::Gallery::Version::Candidate::Push_Candidate;
use crate::ExtensionManagement::Gallery::Version::Candidate::Version_Candidate;

/// Every version candidate named by an entry's `allVersions` (object map or
/// array), falling back to the entry's own `version`.
pub(in crate::ExtensionManagement::Gallery) fn Fn(Entry:&Value) -> Vec<Version_Candidate::Struct> {
	let mut Out:Vec<Version_Candidate::Struct> = Vec::new();

	match Entry.get("allVersions") {
		Some(Value::Object(All)) => {
			for (Key, Row) in All {
				if Key == "latest" || Key == "pre-release" {
					continue;
				}

				match Row {
					Value::Object(_) => {
						let Version = Row
							.get("version")
							.and_then(Value::as_str)
							.unwrap_or(Key.as_str());

						Push_Candidate::Fn(&mut Out, Version, Row);
					},

					Value::Array(Rows) => {
						for Each in Rows {
							let Version = Each
								.get("version")
								.and_then(Value::as_str)
								.unwrap_or(Key.as_str());

							Push_Candidate::Fn(&mut Out, Version, Each);
						}
					},

					// Open VSX may map a version to its timestamp string (or
					// another scalar); the key is still the version.
					_ => {
						Push_Candidate::Fn(&mut Out, Key.as_str(), &Value::Null);
					},
				}
			}
		},

		Some(Value::Array(All)) => {
			for Row in All {
				if let Some(Version) =
					Row.get("version").and_then(Value::as_str)
				{
					Push_Candidate::Fn(&mut Out, Version, Row);
				}
			}
		},

		_ => {},
	}

	if Out.is_empty() {
		if let Some(Version) = Entry.get("version").and_then(Value::as_str) {
			Push_Candidate::Fn(&mut Out, Version, Entry);
		}
	}

	Out
}
