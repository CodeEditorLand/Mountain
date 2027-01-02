//! # LibraryMountain::ExtensionManagement::Gallery::Transport::Select_Compatible_Body: Select_Compatible_Body

/// Returns `Body` when its primary version passes the options' filters,
/// otherwise looks up the newest accepted version in the paged registry
/// history and, when that history is unavailable, fetches candidates from the
/// body's `allVersions` window. `None` means the registry has no accepted
/// version for this identifier.
pub(in crate::ExtensionManagement::Gallery) async fn Fn(
	Body: Value,

	Publisher: &str,

	Name: &str,

	Preferred: &str,

	Options: &Query_Options::OptionsQuery_Options,
) -> Option<Value> {
	if !Options.Active() {
		return Some(Body);
	}

	let Primary = Primary_Candidate::Fn(&Body);

	let Primary_Version = Primary.as_ref().map(|Each| Each.Version.clone());

	if let Some(Primary) = &Primary {
		if Candidate_Accepted::Fn(Primary, Options) {
			return Some(Body);
		}
	}

	// The detail body's `allVersions` map only lists the newest 100 versions
	// and its URL-string rows carry no engine or pre-release flag. Ask the
	// paged registry history first: each row carries `preRelease`, `engines`,
	// `files` and `targetPlatform`, so the newest accepted version (for
	// example rust-analyzer's compatible 0.4.x pre-release, or its older
	// 0.3.x stable release) is found without up to 100 detail requests. When
	// the registry does not serve that history, the `allVersions` window
	// below remains the fallback.
	if let Some(Row) =
		Registry_Version_Rows::Fn(Publisher, Name, Preferred, Options).await
	{
		return Some(Row);
	}

	let mut Candidates: Vec<Version_Candidate::CandidateVersion_Candidate> =
		Version_Candidates::Fn(&Body)
			.into_iter()
			.filter(|Each| Candidate_Accepted::Fn(Each, Options))
			.collect();

	Candidates.sort_by(|Left, Right| {
		Hosted::ExtensionCompatibility::Version::Compare_Version::Fn(
			&Right.Version,
			&Left.Version,
		)
	});

	for Candidate in Candidates {
		if Primary_Version.as_deref() == Some(Candidate.Version.as_str()) {
			continue;
		}

		if let Some(Next) = Fetch_Version_Body::Fn(
			Publisher,
			Name,
			&Candidate.Version,
			Preferred,
		)
		.await
		{
			if let Some(Next_Primary) = Primary_Candidate::Fn(&Next) {
				if Candidate_Accepted::Fn(&Next_Primary, Options) {
					return Some(Next);
				}
			} else {
				return Some(Next);
			}
		}
	}

	None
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
	Transport::{Fetch_Version_Body, Registry_Version_Rows},
	Version::Candidate::{
		Candidate_Accepted,
		Primary_Candidate,
		Version_Candidate,
		Version_Candidates,
	},
};
