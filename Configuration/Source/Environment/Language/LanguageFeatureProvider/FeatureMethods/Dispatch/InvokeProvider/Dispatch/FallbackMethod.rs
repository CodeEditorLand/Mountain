//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::InvokeProvider::Dispatch::FallbackMethod: leaf

use std::sync::Arc;
use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::{Value, json};
use tokio::sync::watch;
use Vine::{Client::Dispatch::SendRequest::Cancellable, Error::VineError::Enum as VineError};
use bbtree::BBTreeMap;
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::State::TaskLocal::ForwardRequestIdentifier,
	dev_log,
};

use super::Fn::Fn as Fn;
/// Exact `ExtHostLanguageFeaturesShape` method for each single-method provider
/// kind, mirroring Water's generated `Provide_Methods` table so the fallback
/// stays vanilla even when the generated table is not compiled in.
pub(in crate::Environment::Language::LanguageFeatureProvider::Support::FeatureMethods::Dispatch::InvokeProvider) fn Fn(ProviderKind:ProviderType::Enum) -> Option<&'static str> {
	Some(match ProviderKind {
		ProviderType::Enum::Completion => "$provideCompletionItems",
		ProviderType::Enum::Hover => "$provideHover",
		ProviderType::Enum::SignatureHelp => "$provideSignatureHelp",
		ProviderType::Enum::Definition => "$provideDefinition",
		ProviderType::Enum::TypeDefinition => "$provideTypeDefinition",
		ProviderType::Enum::Implementation => "$provideImplementation",
		ProviderType::Enum::References => "$provideReferences",
		ProviderType::Enum::DocumentHighlight => "$provideDocumentHighlights",
		ProviderType::Enum::DocumentSymbol => "$provideDocumentSymbols",
		ProviderType::Enum::WorkspaceSymbol => "$provideWorkspaceSymbols",
		ProviderType::Enum::CodeAction => "$provideCodeActions",
		ProviderType::Enum::CodeLens => "$provideCodeLenses",
		ProviderType::Enum::DocumentFormatting => {
			"$provideDocumentFormattingEdits"
		},
		ProviderType::Enum::DocumentRangeFormatting => {
			"$provideDocumentRangeFormattingEdits"
		},
		ProviderType::Enum::OnTypeFormatting => "$provideOnTypeFormattingEdits",
		ProviderType::Enum::Rename => "$provideRenameEdits",
		ProviderType::Enum::DocumentLink => "$provideDocumentLinks",
		ProviderType::Enum::Color => "$provideDocumentColors",
		ProviderType::Enum::FoldingRange => "$provideFoldingRanges",
		ProviderType::Enum::Declaration => "$provideDeclaration",
		ProviderType::Enum::SelectionRange => "$provideSelectionRanges",
		ProviderType::Enum::InlayHint => "$provideInlayHints",
		ProviderType::Enum::SemanticTokens => "$provideDocumentSemanticTokens",
		ProviderType::Enum::DocumentRangeSemanticTokens => {
			"$provideDocumentRangeSemanticTokens"
		},
		ProviderType::Enum::LinkedEditingRange => "$provideLinkedEditingRanges",
		ProviderType::Enum::EvaluatableExpression => {
			"$provideEvaluatableExpression"
		},
		ProviderType::Enum::InlineValues => "$provideInlineValues",
		ProviderType::Enum::DocumentPasteEdit => "$providePasteEdits",
		ProviderType::Enum::DocumentDropEdit => "$provideDocumentOnDropEdits",
		ProviderType::Enum::InlineCompletion => "$provideInlineCompletions",
		ProviderType::Enum::MultiDocumentHighlight => {
			"$provideMultiDocumentHighlights"
		},
		ProviderType::Enum::NewSymbolNames => "$provideNewSymbolNames",
		ProviderType::Enum::StructuralDiff => "$provideStructuralDiff",
		_ => return None,
	})
}
