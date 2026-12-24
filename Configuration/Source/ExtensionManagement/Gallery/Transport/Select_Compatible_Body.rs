//! # LibraryMountain::ExtensionManagement::Gallery::Transport::Select_Compatible_Body: Select_Compatible_Body

/// Returns `Body` when its primary version passes the options' filters,
/// otherwise fetches the newest accepted version from `allVersions`. `None`
/// means the registry has no accepted version for this identifier.
pub(in crate::ExtensionManagement::Gallery) async fn Fn(
	Body:Value,

	Publisher:&str,

	Name:&str,

	Preferred:&str,

	Options:&Query_Options::Struct,
) -> Option<Value> {
	if !Options.Active() {
		return Some(Body);
	}

	let Primary_Version = Primary_Candidate::Fn(&Body).map(|Each| Each.Version);

	if let Some(Primary) = Primary_Candidate::Fn(&Body) {
		if Candidate_Accepted::Fn(&Primary, Options) {
			return Some(Body);
		}
	}

	let mut Candidates:Vec<Version_Candidate::Struct> = Version_Candidates::Fn(&Body)
		.into_iter()
		.filter(|Each| Candidate_Accepted::Fn(Each, Options))
		.collect();

	Candidates
		.sort_by(|Left, Right| Compare_Version::Fn(&Right.Version, &Left.Version));

	for Candidate in Candidates {
		if Primary_Version.as_deref() == Some(Candidate.Version.as_str()) {
			continue;
		}

		if let Some(Next) =
			Fetch_Version_Body::Fn(Publisher, Name, &Candidate.Version, Preferred)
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

use crate::ExtensionManagement::Gallery::Options::Query_Options;
use crate::ExtensionManagement::Gallery::Platform::Version::Compare_Version;
use crate::ExtensionManagement::Gallery::Transport::Fetch_Version_Body;
use crate::ExtensionManagement::Gallery::Version::Candidate::Candidate_Accepted;
use crate::ExtensionManagement::Gallery::Version::Candidate::Primary_Candidate;
use crate::ExtensionManagement::Gallery::Version::Candidate::Version_Candidate;
use crate::ExtensionManagement::Gallery::Version::Candidate::Version_Candidates;
