//! # LibraryMountain::Test::Discard::Discard::Vocabulary_Is_Derived_And_Traceable: Vocabulary_Is_Derived_And_Traceable

include!("../../../Configuration/Source/IPC/Generated/DiscardVocabulary.rs");

/// Asserts the derived discard vocabulary is present, well-formed and sorted.
///
/// The vocabulary is emitted by `Maintain Codegen Sync`
/// (`Codegen::Sync::Vocabulary::Discard`) from `Derive::Discard::Extract` over
/// the handler tree; this gate only reads the typed table.
#[test]
fn Fn() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	assert!(!REASONS.is_empty(), "vocabulary must not be empty");

	assert_eq!(
		COUNT,
		REASONS.len(),
		"COUNT must equal the row count"
	);

	assert_eq!(
		SOURCE,
		"Element/Maintain/Configuration/Source/Codegen/Sync.rs",
		"producer stamp"
	);

	let mut Previous:Option<(&str, &str)> = None;

	for Row in REASONS {
		let Reason = Row.Reason;

		let File = Row.File;

		assert!(!Reason.is_empty(), "empty Reason in {File}");

		assert!(
			File.starts_with(
				"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/"
			),
			"File outside the handler tree: {File}"
		);

		assert!(
			Root.join(File.strip_prefix("Element/Mountain/").unwrap_or(File))
				.is_file(),
			"vocabulary file must exist: {File}"
		);

		if let Some((LastReason, LastFile)) = &Previous {
			assert!(
				(*LastReason, *LastFile) <= (Reason, File),
				"rows must be sorted by (Reason, File): {Reason} after {LastReason}"
			);
		}

		Previous = Some((Reason, File));
	}
}

use std::path::{Path, PathBuf};

use Store::Foundation::Discard;

use crate::Support::{
	Files::Fn as Files,
	Scan_Tree::Fn as Scan_Tree,
	SourceRoot::Fn as SourceRoot,
};
