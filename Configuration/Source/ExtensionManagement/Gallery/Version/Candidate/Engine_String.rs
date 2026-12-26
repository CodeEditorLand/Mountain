//! # LibraryMountain::ExtensionManagement::Gallery::Version::Candidate::Engine_String: Engine_String

/// The `engines.vscode` string of an optional engines object.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Engines:&Option<Value>,
) -> String {

	Engines
		.as_ref()
		.and_then(|Each| Each.get("vscode"))
		.and_then(Value::as_str)
		.or_else(|| Engines.as_ref().and_then(Value::as_str))
		.unwrap_or("")
		.to_string()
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
