//! # LibraryMountain::Environment::Language::ReactorProviders::Test::Catalog::ProtocolMethods: catalog_derives_protocol_methods_from_manifest_and_generated_rpc

/// Protocol descriptors carry the exact manifest/generated methods the hooks
/// validate against.
#[test]
fn Fn() {

	let catalog = Catalog::Current();

	let authentication = catalog
		.protocol("ExtHostAuthentication")
		.expect("authentication protocol");

	assert_eq!(authentication.shape, "ExtHostAuthenticationShape");

	for method in [
		"$getSession",

		"$getAccounts",

		"$getSessions",

		"$createSession",

		"$removeSession",

		"$getSessionsFromChallenges",

		"$createSessionFromChallenges",

		"$registerDynamicAuthProvider",

		"$registerXaaAuthProvider",
	] {
		assert!(authentication.has_method(method), "missing {method}");
	}

	let get_session =
		authentication.method("$getSession").expect("getSession method");

	assert_eq!(get_session.wire, "ExtHostAuthentication$getSession");

	assert!(get_session.request);

	assert!(
		authentication
			.provider_callbacks
			.contains(&"$registerDynamicAuthProvider".to_string())
	);

	assert_eq!(
		catalog
			.protocol("ExtHostComments")
			.expect("comments protocol")
			.wire("$provideCommentingRanges"),

		Some("ExtHostComments$provideCommentingRanges")
	);

	let chat = catalog
		.protocol("ExtHostChatProvider")
		.expect("chat provider protocol");

	assert_eq!(chat.shape, "ExtHostLanguageModelsShape");

	assert!(chat.has_method("$provideLanguageModelChatInfo"));

	assert!(chat.has_method("$isFileIgnored"));

	assert!(
		catalog
			.protocol("ExtHostLanguageModelTools")
			.expect("language model tools protocol")
			.has_method("$invokeTool")
	);

	assert!(
		catalog
			.protocol("ExtHostEmbeddings")
			.expect("embeddings protocol")
			.has_method("$provideEmbeddings")
	);

	assert!(
		catalog
			.protocol("ExtHostAiEmbeddingVector")
			.expect("AI embedding vector protocol")
			.has_method("$provideAiEmbeddingVector")
	);

	let settings = catalog
		.protocol("ExtHostAiSettingsSearch")
		.expect("AI settings-search protocol");

	assert_eq!(settings.shape, "ExtHostAiSettingsSearchShape");

	assert!(!settings.has_provider_callback());

	let start_search =
		settings.method("$startSearch").expect("$startSearch manifest request");

	assert_eq!(start_search.wire, "ExtHostAiSettingsSearch$startSearch");

	assert!(start_search.request);

	assert!(Protocols::Is_Protocol_Wire(
		"ExtHostAiSettingsSearch$startSearch"
	));

	assert!(!Protocols::Is_Protocol_Notification(
		"ExtHostAiSettingsSearch$startSearch"
	));
}

use crate::Environment::Language::ReactorProviders::Protocols;
use crate::Environment::Language::ReactorProviders::Providers::Catalog::Catalog;
