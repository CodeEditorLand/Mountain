//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Protocol::WireDetection: protocol_wire_detection_matches_catalog

/// Protocol wire detection accepts only catalogued protocol/method pairs.
#[test]
fn Fn() {

	assert!(Protocols::Is_Protocol_Wire(
		"ExtHostAuthentication$getSession"
	));

	assert!(Protocols::Is_Protocol_Wire(
		"ExtHostAuthentication$registerXaaAuthProvider"
	));

	assert!(Protocols::Is_Protocol_Wire(
		"ExtHostComments$provideCommentingRanges"
	));

	assert!(Protocols::Is_Protocol_Wire(
		"ExtHostChatProvider$provideLanguageModelChatInfo"
	));

	assert!(Protocols::Is_Protocol_Wire(
		"ExtHostLanguageModelTools$invokeTool"
	));

	assert!(Protocols::Is_Protocol_Wire(
		"ExtHostEmbeddings$provideEmbeddings"
	));

	assert!(Protocols::Is_Protocol_Wire(
		"ExtHostAiSettingsSearch$startSearch"
	));

	assert!(!Protocols::Is_Protocol_Wire(
		"ExtHostAuthentication$notARealMethod"
	));

	assert!(!Protocols::Is_Protocol_Wire(
		"ExtHostNotAProtocol$getSession"
	));

	assert!(!Protocols::Is_Protocol_Wire("no-dollar-sign"));
}

use crate::Environment::Language::ReactorProviders::Protocols;
