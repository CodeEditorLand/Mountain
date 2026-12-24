//! # LibraryMountain::ExtensionManagement::Gallery::Version::Row::Detail_Versions: Detail_Versions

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
use crate::ExtensionManagement::Gallery::Platform::Target::Is_Safe_Segment;
use crate::ExtensionManagement::Gallery::Version::Candidate::Candidate_Accepted;
use crate::ExtensionManagement::Gallery::Version::Candidate::Engine_String;
use crate::ExtensionManagement::Gallery::Version::Candidate::Primary_Candidate;
use crate::ExtensionManagement::Gallery::Version::Candidate::Version_Assets;
use crate::ExtensionManagement::Gallery::Version::Candidate::Version_Candidates;
use crate::ExtensionManagement::Gallery::Version::Row::Sort_Versions;
use crate::ExtensionManagement::Gallery::Version::Row::Version_Row;

/// The `versions` array of a detail entry: the primary version (with the
/// selected platform download) first, then every other version named by
/// `allVersions` with its own platform and download URL when the registry
/// provides them. Pre-release and `engines.vscode` filters apply to both the
/// primary row and the historical rows.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Meta:&Value,

	Preferred:&str,

	Download:&str,

	Platform:&str,

	Include_All:bool,

	Options:&Query_Options::Struct,
) -> Vec<Value> {
	let Primary = Meta.get("version").and_then(Value::as_str).unwrap_or("");

	let mut Rows:Vec<Value> = Vec::new();

	let Primary_Candidate_Value = Primary_Candidate::Fn(Meta);

	let Primary_Accepted = Primary_Candidate_Value
		.as_ref()
		.map(|Each| Candidate_Accepted::Fn(Each, Options))
		.unwrap_or(true);

	let Primary_Engine = Primary_Candidate_Value
		.as_ref()
		.map(|Each| Engine_String::Fn(&Each.Engines))
		.unwrap_or_default();

	let (Primary_Signature, Primary_Translations) =
		match &Primary_Candidate_Value {
			Some(Each) => (Each.Signature.clone(), Each.Translations.clone()),

			None => Version_Assets::Fn(Meta),
		};

	if !Primary.is_empty() && Is_Safe_Segment::Fn(Primary) && Primary_Accepted {
		Rows.push(Version_Row::Fn(
			Primary,
			Platform,
			Download,
			&Primary_Engine,
			&Primary_Signature,
			&Primary_Translations,
		));
	}

	if Include_All {
		for Candidate in Version_Candidates::Fn(Meta) {
			if Candidate.Version == Primary
				|| !Candidate_Accepted::Fn(&Candidate, Options)
			{
				continue;
			}

			Rows.push(Version_Row::Fn(
				&Candidate.Version,
				&Candidate.TargetPlatform,
				&Candidate.Download,
				&Engine_String::Fn(&Candidate.Engines),
				&Candidate.Signature,
				&Candidate.Translations,
			));
		}
	}

	Sort_Versions::Fn(&mut Rows, Preferred);

	// A version-pinned lookup must keep the requested version first even when
	// a newer version exists in `allVersions`.
	if !Primary.is_empty() {
		if let Some(Index) = Rows.iter().position(|Row| {
			Row.get("version").and_then(Value::as_str) == Some(Primary)
				&& Row.get("targetPlatform").and_then(Value::as_str)
					== Some(Platform)
		}) {
			let Primary_Row = Rows.remove(Index);

			Rows.insert(0, Primary_Row);
		}
	}

	Rows
}
