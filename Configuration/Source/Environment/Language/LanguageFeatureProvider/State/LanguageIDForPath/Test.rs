//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::State::LanguageIDForPath::Test: scanned-extension language resolution

/// Builds a minimal extension description carrying one `contributes.languages`
/// array.
fn Extension(
	ID: &str,

	Languages: serde_json::Value,
) -> ExtensionDescriptionStateDTO {
	let mut Description = ExtensionDescriptionStateDTO::CreateMinimal(
		serde_json::json!({ "value": ID }),
		ID.to_string(),
		"1.0.0".to_string(),
		"acme".to_string(),
	)
	.expect("minimal extension description");

	Description.Contributes =
		Some(serde_json::json!({ "languages": Languages }));

	Description
}

/// Adds one extension in both storage modes (reactor writes are async).
#[cfg(feature = "ReactorExtensionState")]
async fn Add(
	State: &ScannedExtensions,

	ID: &str,

	Languages: serde_json::Value,
) {
	State.AddOrUpdate(ID.to_string(), Extension(ID, Languages)).await;
}

/// Adds one extension in both storage modes (default writes are synchronous).
#[cfg(not(feature = "ReactorExtensionState"))]
async fn Add(
	State: &ScannedExtensions,

	ID: &str,

	Languages: serde_json::Value,
) {
	State.AddOrUpdate(ID.to_string(), Extension(ID, Languages));
}

#[test]
fn scanned_contributions_resolve_before_builtin_tables() {
	let State = ScannedExtensions::default();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		Add(
			&State,
			"acme.one",
			serde_json::json!([
				{
					"extensions": [".acme", ".acme.md"],
					"filenames": ["AcmeFile"],
					"id": "acmeLang",
				},
			]),
		)
		.await;

		Add(
			&State,
			"acme.two",
			serde_json::json!([
				{ "extensions": [".acme.md"], "id": "other" },
			]),
		)
		.await;
	});

	// Exact filename match wins over the extension suffix; filename matching is
	// case-insensitive.
	assert_eq!(
		LanguageIDForPath(&State, Path::new("dir/acmefile")),
		"acmeLang"
	);

	// Longest extension suffix wins and matching is case-insensitive.
	assert_eq!(LanguageIDForPath(&State, Path::new("notes.ACME")), "acmeLang");

	// Equal-length ties keep the last association in ascending
	// extension-identifier order (VS Code: last registered wins).
	assert_eq!(LanguageIDForPath(&State, Path::new("doc.acme.md")), "other");

	// Built-in VS Code tables remain the baseline when no scanned extension
	// matches.
	assert_eq!(
		LanguageIDForPath(&State, Path::new("archive.d.ts")),
		"typescript"
	);

	assert_eq!(LanguageIDForPath(&State, Path::new("tsconfig.json")), "jsonc");

	// Supplemental language recognized by Land's built-in lexer.
	assert_eq!(LanguageIDForPath(&State, Path::new("Cargo.toml")), "toml");

	// Unknown extensions fall back to plaintext, never to the raw extension.
	assert_eq!(
		LanguageIDForPath(&State, Path::new("src/unknown.xyz")),
		"plaintext"
	);
}

#[test]
fn filename_patterns_and_priority_follow_vscode_rules() {
	let State = ScannedExtensions::default();

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		Add(
			&State,
			"acme.one",
			serde_json::json!([
				{
					"extensions": [".json", ".acme"],
					"filenamePatterns": ["*.acme.json", "**/scanned/**/*.md"],
					"filenames": ["SpecialFile"],
					"id": "acmeLang",
				},
			]),
		)
		.await;
	});

	// Exact filename from any registration outranks a scanned extension: a
	// built-in exact filename is not shadowed by an installed `.json` suffix.
	assert_eq!(LanguageIDForPath(&State, Path::new("tsconfig.json")), "jsonc");

	// Equal-length suffix ties keep the last registration (scanned extensions
	// register after built-ins).
	assert_eq!(
		LanguageIDForPath(&State, Path::new("package.json")),
		"acmeLang"
	);

	// Scanned filename globs outrank extension suffixes.
	assert_eq!(
		LanguageIDForPath(&State, Path::new("notes.acme.json")),
		"acmeLang"
	);

	// Path globs match the normalized path; a scanned exact filename wins.
	assert_eq!(
		LanguageIDForPath(&State, Path::new("repo/scanned/doc.md")),
		"acmeLang"
	);

	assert_eq!(
		LanguageIDForPath(&State, Path::new("dir/specialfile")),
		"acmeLang"
	);

	// Built-in filename globs still apply when no scanned rule matches.
	assert_eq!(
		LanguageIDForPath(&State, Path::new("tsconfig.build.json")),
		"jsonc"
	);

	// Supplemental TOML comes from the generated tables.
	assert_eq!(LanguageIDForPath(&State, Path::new("Cargo.toml")), "toml");
}

use std::path::Path;

use super::Fn as LanguageIDForPath;
use crate::ApplicationState::{
	DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
	State::ExtensionState::ScannedExtensions::ExtensionStateScannedExtensionsRow as ScannedExtensions,
};
