//! # LibraryMountain::ExtensionManagement::Gallery::Version::Candidate::Candidate_Accepted: Candidate_Accepted

/// Whether a candidate survives the options' pre-release and engine filters.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Candidate:&Version_Candidate::Struct,

	Options:&Query_Options::Struct,
) -> bool {
	if Options.Filters_PreRelease() && Candidate.PreRelease {
		return false;
	}

	if Options.Filters_Compatibility() {
		if let Some(Engines) = &Candidate.Engines {
			if !Is_Engine_Compatible_At::Fn(
				Engines,
				&Options.ProductVersion,
				Options.ProductDate.as_deref(),
			) {
				return false;
			}
		}
	}

	true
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

use crate::ExtensionManagement::Gallery::Options::Query_Options;
use crate::ExtensionManagement::Gallery::Platform::Engine::Is_Engine_Compatible_At;
use crate::ExtensionManagement::Gallery::Version::Candidate::Version_Candidate;
