//! # LibraryMountain::ApplicationState::DTO::Document::CustomDocumentStateDTO::Test::CreationSuccess: test_creation_success

/// Creating a DTO with a valid URI and short view type succeeds.
#[test]
fn test_creation_success() {
	let URI = Url::parse("file:///test/document.md").unwrap();

	let dto = CustomDocumentStateDTO::New(
		URI.clone(),
		"markdown.editor".to_string(),
		"sidecar-123".to_string(),
		true,
	);

	assert!(dto.is_ok());

	assert_eq!(dto.unwrap().ViewType, "markdown.editor");
}

use std::collections::HashMap;
use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;
use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO;
