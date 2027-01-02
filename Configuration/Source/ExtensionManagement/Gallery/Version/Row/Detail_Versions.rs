//! # LibraryMountain::ExtensionManagement::Gallery::Version::Row::Detail_Versions: Detail_Versions

/// The `versions` array of a detail entry: the primary version (with the
/// selected platform download) first, then every other version named by
/// `allVersions` with its own platform and download URL when the registry
/// provides them. Pre-release and `engines.vscode` filters apply to both the
/// primary row and the historical rows.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Meta: &Value,

	Preferred: &str,

	Download: &str,

	Platform: &str,

	Include_All: bool,

	Options: &Query_Options::OptionsQuery_Options,
) -> Vec<Value> {
	let Primary = M!(Texted(Meta, "version", ""));

	let mut Rows: Vec<Value> = Vec::new();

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

	if !Primary.is_empty()

		&& Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(Primary)

		&& Primary_Accepted
	{
		Rows.push(Version_Row::Fn(
			Primary,

			Platform,

			Primary_Candidate_Value
				.as_ref()
				.map(|Each| Each.PreRelease)
				.unwrap_or(false),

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
				Candidate.PreRelease,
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
			M!(Row |> Key("version") |> Texted) == Some(Primary)
				&& M!(Row |> Key("targetPlatform") |> Texted) == Some(Platform)
		}) {
			let Primary_Row = Rows.remove(Index);

			Rows.insert(0, Primary_Row);
		}
	}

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

use crate::ExtensionManagement::Gallery::{
	Options::Query_Options,
	Version::{
		Candidate::{
			Candidate_Accepted,
			Engine_String,
			Primary_Candidate,
			Version_Assets,
			Version_Candidates,
		},
		Row::{Sort_Versions, Version_Row},
	},
};
