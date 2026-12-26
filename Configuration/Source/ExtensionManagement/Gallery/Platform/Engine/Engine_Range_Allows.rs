//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Engine::Engine_Range_Allows: Engine_Range_Allows

/// Whether an `engines.vscode` range accepts `ProductVersion`, mirroring VS
/// Code's `isEngineValid` range semantics (caret, `>=`, wildcards, specificity
/// and the `<1.0.0` compatibility rule). No product date is supplied, so a
/// range's `notBefore` suffix is not enforced.
pub fn Fn(Range:&str, ProductVersion:&str) -> bool {

	Engine_Range_Allows_At::Fn(Range, ProductVersion, None)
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

use crate::ExtensionManagement::Gallery::Platform::Engine::Engine_Range_Allows_At;
