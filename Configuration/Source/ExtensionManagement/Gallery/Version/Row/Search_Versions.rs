//! # LibraryMountain::ExtensionManagement::Gallery::Version::Row::Search_Versions: Search_Versions

/// The `versions` array of a search entry: every row of `allVersions` when the
/// registry sent one (we request `includeAllVersions=true`), else the entry's
/// own version. Only the newest accepted version's platform rows are
/// materialised; a popular extension can have hundreds of versions and
/// thousands of platform rows. The pre-release and `engines.vscode` filters
/// are applied before picking the newest version.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Entry:&Value,

	Preferred:&str,

	Options:&Query_Options::Struct,
) -> Vec<Value> {
	let Candidates:Vec<Version_Candidate::Struct> = Version_Candidates::Fn(Entry)
		.into_iter()
		.filter(|Each| Candidate_Accepted::Fn(Each, Options))
		.collect();

	let mut Latest = String::new();

	for Each in &Candidates {
		if Latest.is_empty()
			|| Compare_Version::Fn(&Each.Version, &Latest) == Ordering::Greater
		{
			Latest = Each.Version.clone();
		}
	}

	let mut Rows:Vec<Value> = Vec::new();

	if !Latest.is_empty() {
		for Each in &Candidates {
			if Each.Version == Latest {
				Rows.push(Version_Row::Fn(
					&Each.Version,
					&Each.TargetPlatform,
					&Each.Download,
					&Engine_String::Fn(&Each.Engines),
					&Each.Signature,
					&Each.Translations,
				));
			}
		}
	}

	Sort_Versions::Fn(&mut Rows, Preferred);

	Rows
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
use crate::ExtensionManagement::Gallery::Platform::Version::Compare_Version;
use crate::ExtensionManagement::Gallery::Version::Candidate::Candidate_Accepted;
use crate::ExtensionManagement::Gallery::Version::Candidate::Engine_String;
use crate::ExtensionManagement::Gallery::Version::Candidate::Version_Candidate;
use crate::ExtensionManagement::Gallery::Version::Candidate::Version_Candidates;
use crate::ExtensionManagement::Gallery::Version::Row::Sort_Versions;
use crate::ExtensionManagement::Gallery::Version::Row::Version_Row;
