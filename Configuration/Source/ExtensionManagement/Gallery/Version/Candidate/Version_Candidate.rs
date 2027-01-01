//! # LibraryMountain::ExtensionManagement::Gallery::Version::Candidate::Version_Candidate: Version_Candidate

/// One candidate version extracted from a registry entry.
#[derive(Clone)]
pub(in crate::ExtensionManagement::Gallery) struct CandidateVersion_Candidate {
	/// Version string.
	pub(in crate::ExtensionManagement::Gallery) Version: String,

	/// Target platform (`universal` when unknown).
	pub(in crate::ExtensionManagement::Gallery) TargetPlatform: String,

	/// Download URL when the candidate carries one.
	pub(in crate::ExtensionManagement::Gallery) Download: String,

	/// `engines` object when the candidate carries one.
	pub(in crate::ExtensionManagement::Gallery) Engines: Option<Value>,

	/// Whether the candidate is a pre-release.
	pub(in crate::ExtensionManagement::Gallery) PreRelease: bool,

	/// Signature asset URL when the candidate carries one.
	pub(in crate::ExtensionManagement::Gallery) Signature: String,

	/// `(locale, url)` core-translation assets the candidate carries.
	pub(in crate::ExtensionManagement::Gallery) Translations:
		Vec<(String, String)>,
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
