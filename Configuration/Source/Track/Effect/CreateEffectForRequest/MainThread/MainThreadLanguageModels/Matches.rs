//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Matches: language-model method predicate

/// Returns whether `MethodName` belongs to the language-model family.
pub fn Fn(MethodName:&str) -> bool {

	matches!(
		MethodName,

		"registerLanguageModelProvider"
			| "onLMProviderChange"
			| "tryStartChatRequest"
			| "reportResponsePart"
			| "reportResponseDone"
			| "cancelLanguageModelChatRequest"
			| "selectChatModels"
			| "countTokens"
			| "countTokensForInvocation"
			| "fileIsIgnored"
			| "registerFileIgnoreProvider"
			| "unregisterFileIgnoreProvider"
			| "registerTool"
			| "registerToolWithDefinition"
			| "unregisterTool"
			| "invokeTool"
			| "acceptToolProgress"
			| "getTools"
			| "registerEmbeddingProvider"
			| "unregisterEmbeddingProvider"
			| "computeEmbeddings"
			| "registerAiEmbeddingVectorProvider"
			| "unregisterAiEmbeddingVectorProvider"
			| "registerAiRelatedInformationProvider"
			| "unregisterAiRelatedInformationProvider"
			| "getAiRelatedInformation"
			| "registerAiSettingsSearchProvider"
			| "unregisterAiSettingsSearchProvider"
			| "handleSearchResult"
			| "startAiSettingsSearch"
	)
}
