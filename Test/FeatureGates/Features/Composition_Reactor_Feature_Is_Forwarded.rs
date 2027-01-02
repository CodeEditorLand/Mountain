//! # LibraryMountain::Test::FeatureGates::Features::Composition_Reactor_Feature_Is_Forwarded: Composition_Reactor_Feature_Is_Forwarded

/// The Reactor plan forwards the build-script leaf's `Reactor` feature so
/// `Tauri::Asset_Proactor` compiles in -reactor profiles; base profiles keep
/// the synchronous materialization loop.
#[test]
fn Fn() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"));

	let Table = Reactor_Table();

	let Members = Table
		.Values
		.get("ReactorBackend")
		.expect("Mountain Cargo.toml must declare ReactorBackend");

	let Forward: Vec<String> =
		Members.iter().filter(|Each| Each.contains('/')).cloned().collect();

	assert_eq!(
		Forward,
		vec![String::from("MountainComposition/Reactor")],
		"ReactorBackend forwards only the build-script leaf's Reactor feature"
	);

	let Mountain = fs::read_to_string(Root.join("Cargo.toml"))
		.expect("Mountain Cargo.toml");

	assert!(
		Section(&Mountain, "build-dependencies")
			.iter()
			.any(|Each| Key(Each) == "MountainComposition"),
		"Mountain [build-dependencies] must declare MountainComposition"
	);

	let Composition = fs::read_to_string(Root.join("Composition/Cargo.toml"))
		.expect("MountainComposition Cargo.toml");

	let Features = Section(&Composition, "features");

	let Reactor_Feature = Features
		.iter()
		.find(|Each| Key(Each) == "Reactor")
		.expect("MountainComposition must declare [features] Reactor");

	assert!(
		Reactor_Feature.contains("\"dep:Reactor\""),
		"MountainComposition Reactor must enable its optional Reactor dependency: {Reactor_Feature}"
	);

	let Dependencies = Section(&Composition, "dependencies");

	let Reactor_Dependency = Dependencies
		.iter()
		.find(|Each| Key(Each) == "Reactor")
		.expect("MountainComposition must declare the Reactor dependency");

	assert!(
		Reactor_Dependency.contains("optional = true")
			&& Reactor_Dependency.contains("workspace = true"),
		"MountainComposition Reactor must be an optional workspace dependency: {Reactor_Dependency}"
	);

	let Tokio = Dependencies
		.iter()
		.find(|Each| Key(Each) == "tokio")
		.expect("MountainComposition must declare the tokio dependency");

	for Feature in ["macros", "rt", "sync"] {
		assert!(
			Tokio.contains(&format!("\"{Feature}\"")),
			"MountainComposition tokio must enable `{Feature}` for Asset_Proactor: {Tokio}"
		);
	}

	let Tauri = fs::read_to_string(Root.join("Configuration/Source/Tauri.rs"))
		.expect("Tauri.rs")
		.replace('\r', "");

	assert!(
		Tauri
			.contains("#[cfg(feature = \"Reactor\")]\npub mod Asset_Proactor;"),
		"Asset_Proactor must stay behind the Reactor cfg"
	);

	let Proactor = fs::read_to_string(Root.join(
		"Composition/Configuration/Source/Tauri/Asset_Proactor/Test/MaterializeMatchesSynchronousTreeAndSecondRunSkipsEverything.rs",
	))
	.expect("Asset_Proactor async test leaf");

	assert!(
		Proactor.contains("#[tokio::test]"),
		"Asset_Proactor tests use the tokio test macro"
	);

	let Materialize = fs::read_to_string(Root.join(
		"Composition/Configuration/Source/Tauri/Materialize_Static_Application_At.rs",
	))
	.expect("Materialize_Static_Application_At.rs");

	assert!(
		Materialize.contains("#[cfg(feature = \"Reactor\")]")
			&& Materialize.contains("Asset_Proactor::Entry::Requested::Fn()"),
		"the synchronous materializer routes through the proactor only under the Reactor cfg and the env gate"
	);
}

/// The manifest key of one `key = value` statement.
fn Key(Statement: &str) -> &str {
	Statement.split_once('=').map(|(Name, _)| Name.trim()).unwrap_or("")
}

/// The statements of `[Name]` in one Cargo manifest, comments stripped and
/// multi-line arrays joined on one line.
fn Section(Text: &str, Name: &str) -> Vec<String> {
	let Header = format!("[{Name}]");

	let mut Out: Vec<String> = Vec::new();

	let mut In_Section = false;

	let mut Statement = String::new();

	for Raw in Text.lines() {
		let Trimmed = Strip_Comment(Raw);

		let Trimmed = Trimmed.trim();

		if Trimmed.is_empty() {
			continue;
		}

		if Statement.is_empty() {
			if Trimmed.starts_with('[') && Trimmed.ends_with(']') {
				In_Section = Trimmed == Header.as_str();

				continue;
			}

			if !In_Section {
				continue;
			}
		}

		if !Statement.is_empty() {
			Statement.push(' ');
		}

		Statement.push_str(Trimmed);

		if Bracket_Depth(&Statement) > 0 {
			continue;
		}

		Out.push(std::mem::take(&mut Statement));
	}

	Out
}

/// Strips a `#` comment that is outside a double-quoted string.
fn Strip_Comment(Line: &str) -> String {
	let mut Out = String::new();

	let mut In_String = false;

	for Character in Line.chars() {
		match Character {
			'"' => {
				In_String = !In_String;

				Out.push(Character);
			},

			'#' if !In_String => break,

			_ => Out.push(Character),
		}
	}

	Out
}

/// Counts `[` minus `]` outside double-quoted strings.
fn Bracket_Depth(Text: &str) -> i32 {
	let mut Depth = 0;

	let mut In_String = false;

	for Character in Text.chars() {
		match Character {
			'"' => In_String = !In_String,

			'[' if !In_String => Depth += 1,

			']' if !In_String => Depth -= 1,

			_ => {},
		}
	}

	Depth
}

use std::{fs, path::Path};

use crate::Support::Reactor_Table::Fn as Reactor_Table;
