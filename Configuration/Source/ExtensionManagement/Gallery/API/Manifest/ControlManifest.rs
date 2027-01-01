//! # LibraryMountain::ExtensionManagement::Gallery::API::Manifest::ControlManifest: ControlManifest

/// The extension control manifest: the registry publishes no blocked or
/// deprecated list through this API, so the workbench reads the empty shape.
pub fn Fn() -> Value {

	json!({
		"autoUpdate": {},
		"deprecated": {},
		"malicious": [],
		"search": [],
	})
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
