//! # LibraryMountain::ExtensionManagement::Profile::Test: profile membership tests

/// The manifest adds, replaces, contains and removes membership entries and
/// merges metadata; a missing or malformed manifest is empty.
#[test]
fn profile_membership_manifest_round_trip() {

	let Root = std::env::temp_dir().join(format!(
		"land-profile-members-{}",

		Hosted::Identity::UUID::Mint_Simple()
	));

	let Path = Root.join("extensions.json");

	assert!(Members::Identifiers(&Path).is_empty());

	let Location = serde_json::Value::String(format!(
		"file:///{}/dbaeumer.vscode-eslint-3.0.34",

		Root.to_string_lossy().replace('\\', "/")
	));

	let mut Metadata = serde_json::Map::new();

	Metadata.insert("pinned".to_string(), serde_json::json!(true));

	let Entries = Members::Add(
		&Path,

		"dbaeumer.vscode-eslint",

		"3.0.34",

		&Location,

		Some(&Metadata),
	);

	assert_eq!(Entries.len(), 1);

	assert!(Members::Contains(&Path, "DBAEUEMER.VSCODE-ESLINT"));

	// Adding a newer version replaces the same-id entry instead of stacking it.
	let Entries = Members::Add(
		&Path,

		"dbaeumer.vscode-eslint",

		"3.0.35",

		&Location,

		None,
	);

	assert_eq!(Entries.len(), 1);

	assert_eq!(Entries[0]["version"], serde_json::json!("3.0.35"));

	let mut Update = serde_json::Map::new();

	Update.insert("preRelease".to_string(), serde_json::json!(true));

	Members::Update_Metadata(&Path, "dbaeumer.vscode-eslint", &Update);

	let Stored = Members::Scan(&Path);

	assert_eq!(Stored[0]["metadata"]["preRelease"], serde_json::json!(true));

	Members::Remove(&Path, &["dbaeumer.vscode-eslint".to_string()]);

	assert!(Members::Identifiers(&Path).is_empty());

	let _ = std::fs::remove_dir_all(&Root);
}

use crate::ExtensionManagement::Profile::Members;
