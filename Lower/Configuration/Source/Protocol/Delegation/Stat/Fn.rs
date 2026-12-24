//! # Protocol::Delegation::Stat::Fn: derive the four realisations from one Mountain root.

use std::path::Path;
use bbtree::unsync::BBTreeSet;
use super::Sources::Const as SOURCES;
use super::Subject::Const as SUBJECT;
use super::Read::SubjectLookup::Fn as Subject;
use super::Read::Body::Fn as Body;
use super::Read::Everything::Fn as Everything;
use crate::Protocol::Delegation::Realization;

/// Derive the four realisations from one Mountain root.
pub fn Fn(Root:&Path) -> Result<Vec<Realization::Struct>, Vec<String>> {
	let mut Out:Vec<Realization::Struct> = Vec::new();

	for (Name, Relative) in SOURCES {
		let Parsed = crate::Track::Syntax::Read::Fn(&Root.join(Relative))?;

		let Names = match Subject(SUBJECT, Name) {
			Some(Function) => Body(&Parsed, Function)?,

			None => Everything(&Parsed),
		};

		let Link = match (
			Names.contains("symlink_metadata"),
			Names.contains("metadata"),
			Names.contains("StatFile"),
		) {
			(true, true, _) => "FollowAndIdentifyLink",

			(true, false, _) => "InspectLink",

			(false, true, _) => "FollowTarget",

			(false, false, true) => "Delegated",

			_ => "Unknown",
		};

		// The presence of a check is evidence, not proof: it does not establish
		// that the check dominates every path to the metadata call. Reporting
		// `Checked` would turn a syntactic observation into a security claim.
		let Authority = match (Names.contains("PathSecurity"), Link) {
			(_, "Unknown") => "Unknown",

			(true, _) => "CheckObserved",

			(false, "Delegated") => "Delegated",

			(false, _) => "NoLocalCheckObserved",
		};

		let Representation = match *Name {
			"NativeIPC" => "IStat",

			"CocoonRPC" => "StatResponse",

			_ => "CommonDTO",
		};

		Out.push(Realization::Struct {
			Authority:Authority.to_string(),

			File:Relative.to_string(),

			Link:Link.to_string(),

			Name:Name.to_string(),

			Representation:Representation.to_string(),
		});
	}

	Ok(Out)
}
