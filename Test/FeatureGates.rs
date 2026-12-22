//! # LibraryMountain::Test::FeatureGates: Cargo feature honesty gate
//!
//! ## Contract
//!
//! - `Declared_Features()`: every feature declared in `Cargo.toml`'s
//!   `[features]` table (excluding `default`).
//! - `Cfg_Features()`: every feature name referenced by `cfg(feature = "...")`
//!   (or `cfg(not(feature = "..."))`) under `Configuration/Source/**/*.rs`.
//! - `Every_Cfg_Feature_Is_Declared`: a `cfg(feature)` naming an undeclared
//!   feature fails the gate.
//! - `Route_Features_Gate_Code`: each of `RouteServer`, `RouteWindow`,
//!   `RouteEmbedded`, `RouteIPC`, `RouteCocoon` is declared, is not in
//!   `default` (the build script emits the ones the resolved route needs) and
//!   is referenced by at least one `cfg` site.
//! - `Unwired_Features_Are_Documented`: declared features that gate no code
//!   must be exactly the documented allowlist below (so a new empty feature
//!   fails the gate until it either gates code or is documented here).
//!
//! ## Limits
//!
//! - Static text scan: comments and doc strings count as references.
//! - Does not parse `cfg(any(...))`/`cfg(all(...))` specially: the inner
//!   `feature = "..."` tokens are still matched.
//! - The allowlist records existing tier/subsystem flags that `Build.rs` /
//!   profiles select; shrinking it is follow-up work.

use std::{
	collections::{BTreeMap, BTreeSet},
	fs,
	path::{Path, PathBuf},
};

/// Declared features that do not yet gate any `cfg(feature = ...)` site.
///
/// Empty: every declared feature now gates code; the honesty gate fails a
/// new empty feature until it either gates code or is documented here.
const UNWIRED_ALLOWLIST:&[&str] = &[];

/// Route-branch features that must gate code and stay in `default`.
const ROUTE_FEATURES:&[&str] =
	&["RouteCocoon", "RouteEmbedded", "RouteIPC", "RouteServer", "RouteWindow"];

/// Reads `Cargo.toml` `[features]` keys plus `default` members.
fn Features() -> (BTreeSet<String>, BTreeSet<String>) {
	let Text = fs::read_to_string(
		Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml"),
	)
	.expect("Cargo.toml");

	let mut Declared = BTreeSet::new();

	let mut Default = BTreeSet::new();

	let mut In_Features = false;

	let mut In_Default = false;

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		if Trimmed.starts_with('[') {
			In_Features = Trimmed == "[features]";

			In_Default = false;

			continue;
		}

		if !In_Features || Trimmed.is_empty() || Trimmed.starts_with('#') {
			continue;
		}

		if In_Default {
			if let Some(Start) = Trimmed.find('"') {
				if let Some(End) = Trimmed[Start + 1..].find('"') {
					Default.insert(
						Trimmed[Start + 1..Start + 1 + End].to_string(),
					);
				}
			}

			if Trimmed.contains(']') {
				In_Default = false;
			}

			continue;
		}

		if let Some((Name, Rest)) = Trimmed.split_once('=') {
			let Name = Name.trim();

			if Name == "default" {
				In_Default = true;

				for Piece in Rest.split('"').skip(1).step_by(2) {
					Default.insert(Piece.to_string());
				}

				if Rest.contains(']') {
					In_Default = false;
				}
			} else if !Name.is_empty() {
				Declared.insert(Name.to_string());
			}
		}
	}

	(Declared, Default)
}

/// Recursively collects every `.rs` file under `Dir`.
fn Rust_Files(Dir:&Path, Out:&mut Vec<PathBuf>) {
	if let Ok(Entries) = fs::read_dir(Dir) {
		for Entry in Entries.flatten() {
			let Path = Entry.path();

			if Path.is_dir() {
				Rust_Files(&Path, Out);
			} else if Path.extension().is_some_and(|Ext| Ext == "rs") {
				Out.push(Path);
			}
		}
	}
}

/// Counts `feature = "..."` references per feature across
/// `Configuration/Source`.
fn Cfg_Features() -> BTreeMap<String, usize> {
	let mut Files = Vec::new();

	Rust_Files(
		&Path::new(env!("CARGO_MANIFEST_DIR")).join("Configuration/Source"),
		&mut Files,
	);

	let mut Counts = BTreeMap::new();

	for File in Files {
		let Ok(Text) = fs::read_to_string(&File) else {
			continue;
		};

		let mut Index = 0;

		while let Some(Offset) = Text[Index..].find("feature = \"") {
			let Start = Index + Offset + "feature = \"".len();

			if let Some(End) = Text[Start..].find('"') {
				let Name = &Text[Start..Start + End];

				if !Name.is_empty()
					&& Name.bytes().all(|Byte| Byte.is_ascii_graphic())
				{
					*Counts.entry(Name.to_string()).or_insert(0) += 1;
				}

				Index = Start + End + 1;
			} else {
				break;
			}
		}
	}

	Counts
}

#[test]
fn Every_Cfg_Feature_Is_Declared() {
	let (Declared, _) = Features();

	let Counts = Cfg_Features();

	let Undeclared:Vec<&String> =
		Counts.keys().filter(|Name| !Declared.contains(*Name)).collect();

	assert!(
		Undeclared.is_empty(),
		"cfg(feature) references undeclared features: {:?}",
		Undeclared
	);
}

#[test]
fn Route_Features_Gate_Code() {
	let (Declared, Default) = Features();

	let Counts = Cfg_Features();

	for Feature in ROUTE_FEATURES {
		assert!(
			Declared.contains(*Feature),
			"route feature {} is not declared",
			Feature
		);

		assert!(
			!Default.contains(*Feature),
			"route feature {} is emitted by the build script, not `default`",
			Feature
		);

		assert!(
			Counts.get(*Feature).copied().unwrap_or(0) > 0,
			"route feature {} gates no cfg site",
			Feature
		);
	}

	let Build = fs::read_to_string(
		Path::new(env!("CARGO_MANIFEST_DIR"))
			.join("../Maintain/Configuration/Source/Build/Mountain.rs"),
	)
	.expect("the Maintain Mountain build script source is readable");

	assert!(
		Build.contains("Emit_Route_Features"),
		"the build script must emit the Route* cfg features"
	);

	for Feature in ROUTE_FEATURES {
		assert!(
			Build.contains(&format!("\"{Feature}\"")),
			"the build script must know the route feature {Feature}"
		);
	}
}

#[test]
fn Unwired_Features_Are_Documented() {
	let (Declared, _) = Features();

	let Counts = Cfg_Features();

	let Unwired:BTreeSet<String> = Declared
		.iter()
		.filter(|Name| !Counts.contains_key(*Name))
		.cloned()
		.collect();

	let Allowed:BTreeSet<String> =
		UNWIRED_ALLOWLIST.iter().map(|Name| Name.to_string()).collect();

	let New_Unwired:Vec<&String> = Unwired.difference(&Allowed).collect();

	let Wired_Now:Vec<&String> = Allowed.difference(&Unwired).collect();

	assert!(
		New_Unwired.is_empty(),
		"declared features that gate no code and are not in \
		 UNWIRED_ALLOWLIST: {:?}",
		New_Unwired
	);

	assert!(
		Wired_Now.is_empty(),
		"UNWIRED_ALLOWLIST entries that now gate code (remove them): {:?}",
		Wired_Now
	);
}
