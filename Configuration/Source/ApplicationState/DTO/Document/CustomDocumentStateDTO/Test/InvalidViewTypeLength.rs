//! # LibraryMountain::ApplicationState::DTO::Document::CustomDocumentStateDTO::Test::InvalidViewTypeLength: test_invalid_view_type_length

use std::collections::HashMap;
use serde::Deserialize;
use serde::Serialize;
use url::Url;
use Common::Utility::URLSerializationHelper;
use crate::ApplicationState::DTO::Document::CustomDocumentStateDTO::Struct as CustomDocumentStateDTO;

/// A view type longer than 256 bytes is refused.
#[test]
fn test_invalid_view_type_length() {
	assert!(
		CustomDocumentStateDTO::New(
			Url::parse("file:///test/document.md").unwrap(),
			"a".repeat(257),
			"sidecar-123".to_string(),
			true,
		)
		.is_err()
	);
}
