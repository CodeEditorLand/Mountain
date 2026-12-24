//! # LibraryMountain::Test::Discard::Discard::Vocabulary_Is_Derived_And_Traceable: Vocabulary_Is_Derived_And_Traceable

use std::path::{Path, PathBuf};

use Store::Foundation::Discard;
use crate::Support::Files::Fn as Files;
use crate::Support::Scan_Tree::Fn as Scan_Tree;
use crate::Support::SourceRoot::Fn as SourceRoot;

/// Asserts the derived discard vocabulary is present, well-formed and sorted.
///
/// The vocabulary is emitted by `Maintain Codegen Sync`
/// (`Codegen::Sync::Discard`) from `Derive::Discard::Extract` over the handler
/// tree; this gate only reads it.
#[test]
fn Fn() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Path =
		Root.join("Configuration/Source/IPC/Generated/DiscardVocabulary.json");

	let Text = std::fs::read_to_string(&Path).unwrap_or_else(|Error| {
		panic!(
			"read {}: {Error} (run Maintain Build or Maintain Codegen Sync)",
			Path.display()
		)
	});

	let Document:serde_json::Value =
		serde_json::from_str(&Text).expect("vocabulary JSON");

	let Rows = Document["Reasons"].as_array().expect("Reasons array");

	assert!(!Rows.is_empty(), "vocabulary must not be empty");

	assert_eq!(
		Document["Total"].as_u64().unwrap_or(0) as usize,
		Rows.len(),
		"Total must equal the row count"
	);

	assert_eq!(
		Document["Source"].as_str(),
		Some("Element/Maintain/Configuration/Source/Codegen/Sync.rs"),
		"producer stamp"
	);

	let mut Previous:Option<(String, String)> = None;

	for Row in Rows {
		let Reason = Row["Reason"].as_str().expect("Reason string").to_string();

		let File = Row["File"].as_str().expect("File string").to_string();

		assert!(!Reason.is_empty(), "empty Reason in {File}");

		assert!(
			File.starts_with(
				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/"
			),
			"File outside the handler tree: {File}"
		);

		assert!(
			Root.join(File.strip_prefix("Element/Mountain/").unwrap_or(&File))
				.is_file(),
			"vocabulary file must exist: {File}"
		);

		if let Some((LastReason, LastFile)) = &Previous {
			assert!(
				(LastReason.as_str(), LastFile.as_str())
					<= (Reason.as_str(), File.as_str()),
				"rows must be sorted by (Reason, File): {Reason} after {LastReason}"
			);
		}

		Previous = Some((Reason, File));
	}
}
