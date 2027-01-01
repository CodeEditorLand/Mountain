//! # LibraryMountain::IPC::WindServiceHandlers::Editor::Model::Document::ModelUpdateContent::Test::ContentReplacedEventCarriesTheDocumentDirtyState: a content replace reports the supplied dirty flag rather than a literal

/// A content replace reports the supplied dirty flag rather than a literal.
#[test]
fn Fn() {

	let mut Document = DocumentStateDTO::Create(
		Url::parse("file:///tmp/content-replace.rs").expect("uri"),

		None,

		"let A = 1;\n".to_string(),
	)
	.expect("document");

	assert!(!Document.IsDirty, "a freshly created document is clean");

	let Clean = ContentReplacedEventData(
		"let A = 1;\n",

		Document.Version,

		Document.IsDirty,
	);

	assert_eq!(Clean["isDirty"], json!(false));

	assert_eq!(Clean["content"], json!("let A = 1;\n"));

	assert_eq!(Clean["versionId"], json!(Document.Version));

	Document.IsDirty = true;

	assert_eq!(
		ContentReplacedEventData(
			"let A = 2;\n",

			Document.Version,

			Document.IsDirty,
		)["isDirty"],

		json!(true)
	);
}

use serde_json::json;

use url::Url;

use super::super::ContentReplacedEventData::Fn as ContentReplacedEventData;

use crate::ApplicationState::DTO::Document::DocumentStateDTO::DocumentDocumentStateDTO as DocumentStateDTO;
