//! # LibraryMountain::Test::FeatureGates::Features::Reactor_Features_Have_A_NonReactor_Fallback_Or_Are_Additive: Reactor_Features_Have_A_NonReactor_Fallback_Or_Are_Additive
//!
//! ## Contract
//!
//! - Every runtime `Reactor*` feature that changes a user-visible path must
//!   compile a non-Reactor fallback: at least one `cfg(not(... feature = "X"
//!   ...))` site under `Configuration/Source` that keeps the legacy
//!   implementation compiled when the feature is off (the default build). This
//!   is the static half of non-Reactor/Reactor parity: a feature without a
//!   negative gate would exist only in Reactor builds.
//! - `ADDITIVE_ONLY` is the documented allowlist of `Reactor*` features that
//!   are pure Reactor-plan infrastructure (capability tables, descriptor
//!   codecs, conformance reporting) with no user-visible non-Reactor twin. Each
//!   entry must still be declared and must have no negative cfg site, so the
//!   allowlist cannot hide a feature that later gained a fallback.
//! - `ReactorBackend` (umbrella) and `ReactorBuild` (build-script-only) are
//!   exempt: they gate no runtime path of their own.
//!
//! ## Limits
//!
//! - Static text scan: comments and doc strings count as references, matching
//!   `Support::Cfg_Features`.
//! - Scans the balanced parentheses of every `not(...)` occurrence, so
//!   `cfg(not(feature = "X"))`, `cfg(not(any(...)))`, `cfg(not(all(...)))` and
//!   multi-line forms all count.
//! - Presence of a fallback is not behavioural proof; focused parity tests own
//!   behaviour.

/// Reactor features that are Reactor-plan-only infrastructure.
const ADDITIVE_ONLY:&[&str] =
	&["ReactorCapabilities", "ReactorCodecs", "ReactorConformance"];

/// Reactor features that gate no runtime path of their own.
const EXEMPT:&[&str] = &["ReactorBackend", "ReactorBuild"];

/// Reactor features whose runtime owner is unconditional in every build, so
/// they have no negative fallback gate: `ReactorIPC` now compiles the shared
/// bounded `Reactor::Ring` outbound queue in default builds too.
const PROMOTED_UNCONDITIONAL:&[&str] = &["ReactorIPC"];

#[test]
fn Fn() {
	let (Declared, _) = Features();

	let Negative = Negative_Features();

	let Reactor:BTreeSet<String> = Declared
		.iter()
		.filter(|Name| Name.starts_with("Reactor"))
		.cloned()
		.collect();

	let mut Missing_Fallback:Vec<String> = Vec::new();

	let mut Additive_With_Fallback:Vec<String> = Vec::new();

	let mut Additive_Undeclared:Vec<String> = Vec::new();

	let mut Promoted_With_Fallback:Vec<String> = Vec::new();

	let mut Promoted_Undeclared:Vec<String> = Vec::new();

	for Feature in &Reactor {
		if EXEMPT.contains(&Feature.as_str()) {
			continue;
		}

		let Neg = Negative.get(Feature).copied().unwrap_or(0);

		if PROMOTED_UNCONDITIONAL.contains(&Feature.as_str()) {
			if Neg > 0 {
				Promoted_With_Fallback.push(Feature.clone());
			}

			continue;
		}

		if ADDITIVE_ONLY.contains(&Feature.as_str()) {
			if Neg > 0 {
				Additive_With_Fallback.push(Feature.clone());
			}
		} else if Neg == 0 {
			Missing_Fallback.push(Feature.clone());
		}
	}

	for Name in ADDITIVE_ONLY {
		if !Reactor.contains(*Name) {
			Additive_Undeclared.push((*Name).to_string());
		}
	}

	for Name in PROMOTED_UNCONDITIONAL {
		if !Reactor.contains(*Name) {
			Promoted_Undeclared.push((*Name).to_string());
		}
	}

	assert!(
		Missing_Fallback.is_empty(),
		"Reactor* features with no `cfg(not(... feature = ...))` fallback in \
		 Configuration/Source (they would work only in Reactor builds): {:?}. \
		 Keep the legacy implementation compiled under the negative gate, or \
		 add a pure-infrastructure feature to ADDITIVE_ONLY with a reason.",
		Missing_Fallback
	);

	assert!(
		Additive_With_Fallback.is_empty(),
		"ADDITIVE_ONLY entries that now compile a non-Reactor fallback \
		 (remove them from ADDITIVE_ONLY): {:?}",
		Additive_With_Fallback
	);

	assert!(
		Additive_Undeclared.is_empty(),
		"ADDITIVE_ONLY entries that are no longer declared Reactor* features \
		 (remove them from ADDITIVE_ONLY): {:?}",
		Additive_Undeclared
	);

	assert!(
		Promoted_With_Fallback.is_empty(),
		"PROMOTED_UNCONDITIONAL entries that still compile a non-Reactor \
		 fallback (remove them from PROMOTED_UNCONDITIONAL): {:?}",
		Promoted_With_Fallback
	);

	assert!(
		Promoted_Undeclared.is_empty(),
		"PROMOTED_UNCONDITIONAL entries that are no longer declared Reactor* \
		 features: {:?}",
		Promoted_Undeclared
	);
}

/// Collect the balanced parentheses content of every `not(...)` occurrence
/// and count the `Reactor*` feature names mentioned inside.
fn Negative_Features() -> BTreeMap<String, usize> {
	let mut Files = Vec::new();

	Rust_Files(
		&Path::new(env!("CARGO_MANIFEST_DIR")).join("Configuration/Source"),
		&mut Files,
	);

	let mut Counts:BTreeMap<String, usize> = BTreeMap::new();

	for File in Files {
		let Ok(Text) = fs::read_to_string(&File) else {
			continue;
		};

		let mut Search = 0usize;

		while let Some(Offset) = Text[Search..].find("not(") {
			let Open = Search + Offset + 3;

			let Some(Inside) = Balanced_Inside(&Text, Open) else {
				break;
			};

			let mut Index = 0usize;

			while let Some(Found) = Inside[Index..].find("feature = \"") {
				let Start = Index + Found + "feature = \"".len();

				let Some(End) = Inside[Start..].find('"') else {
					break;
				};

				let Name = &Inside[Start..Start + End];

				if Name.starts_with("Reactor") {
					*Counts.entry(Name.to_string()).or_insert(0) += 1;
				}

				Index = Start + End + 1;
			}

			Search = Open + 1;
		}
	}

	Counts
}

/// The text between the `(` at `Open_Index` and its matching `)`, or `None`
/// when the parentheses are unbalanced.
fn Balanced_Inside(Text:&str, Open_Index:usize) -> Option<&str> {
	let Bytes = Text.as_bytes();

	let mut Depth = 0usize;

	let mut Index = Open_Index;

	while Index < Bytes.len() {
		match Bytes[Index] {
			b'(' => Depth += 1,

			b')' => {
				Depth = Depth.saturating_sub(1);

				if Depth == 0 {
					return Some(&Text[Open_Index + 1..Index]);
				}
			},

			_ => {},
		}

		Index += 1;
	}

	None
}

use std::{
	collections::{BTreeMap, BTreeSet},
	fs,
	path::{Path, PathBuf},
};

use LibraryMountain::Generated_Transport;

use crate::Support::{
	Cfg_Features::Fn as Cfg_Features,
	Features::Fn as Features,
	ROUTE_FEATURES::Const as ROUTE_FEATURES,
	Reactor_Table::Fn as Reactor_Table,
	Read_Tree::Fn as Read_Tree,
	Rust_Files::Fn as Rust_Files,
	UNWIRED_ALLOWLIST::Const as UNWIRED_ALLOWLIST,
};
