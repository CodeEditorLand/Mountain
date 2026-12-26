//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Engine::Version_Range: Version_Range

/// One parsed `engines.vscode` range (the subset VS Code's validator accepts:
/// `*`, `^x.y.z`, `>=x.y.z`, `x.y.z` with `x` wildcards).
pub(in crate::ExtensionManagement::Gallery) struct Struct {

	/// Whether the range is caret-scoped.
	pub(in crate::ExtensionManagement::Gallery) Caret:bool,

	/// Whether the range is a `>=` minimum.
	pub(in crate::ExtensionManagement::Gallery) Minimum:bool,

	/// Major base.
	pub(in crate::ExtensionManagement::Gallery) Major:u64,

	/// Whether the major must match exactly.
	pub(in crate::ExtensionManagement::Gallery) MajorEqual:bool,

	/// Minor base.
	pub(in crate::ExtensionManagement::Gallery) Minor:u64,

	/// Whether the minor must match exactly.
	pub(in crate::ExtensionManagement::Gallery) MinorEqual:bool,

	/// Patch base.
	pub(in crate::ExtensionManagement::Gallery) Patch:u64,

	/// Whether the patch must match exactly.
	pub(in crate::ExtensionManagement::Gallery) PatchEqual:bool,

	/// Product-date lower bound (`-YYYYMMDD[HH[MM]]` suffix) as
	/// `(year, month, day, hour, minute)`, when the range carries one.
	pub(in crate::ExtensionManagement::Gallery) NotBefore:
		Option<(u16, u8, u8, u8, u8)>,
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
