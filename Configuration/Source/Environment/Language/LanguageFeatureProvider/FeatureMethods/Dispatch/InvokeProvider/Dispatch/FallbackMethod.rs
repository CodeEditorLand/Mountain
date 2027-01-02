//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::FeatureMethods::Dispatch::InvokeProvider::Dispatch::FallbackMethod: exact `ExtHostLanguageFeaturesShape` method for each single-method provider kind

/// Exact `ExtHostLanguageFeaturesShape` method for each single-method provider
/// kind, mirroring the generated generated `Provide_Methods` table so the
/// fallback stays vanilla even when the generated table is not compiled in.
pub(crate) fn Fn(
	ProviderKind: ProviderType::DTOProviderType,
) -> Option<&'static str> {
	Some(match ProviderKind {
		ProviderType::DTOProviderType::Completion => "$provideCompletionItems",
		ProviderType::DTOProviderType::Hover => "$provideHover",
		ProviderType::DTOProviderType::SignatureHelp => "$provideSignatureHelp",
		ProviderType::DTOProviderType::Definition => "$provideDefinition",
		ProviderType::DTOProviderType::TypeDefinition => {
			"$provideTypeDefinition"
		},
		ProviderType::DTOProviderType::Implementation => {
			"$provideImplementation"
		},
		ProviderType::DTOProviderType::References => "$provideReferences",
		ProviderType::DTOProviderType::DocumentHighlight => {
			"$provideDocumentHighlights"
		},
		ProviderType::DTOProviderType::DocumentSymbol => {
			"$provideDocumentSymbols"
		},
		ProviderType::DTOProviderType::WorkspaceSymbol => {
			"$provideWorkspaceSymbols"
		},
		ProviderType::DTOProviderType::CodeAction => "$provideCodeActions",
		ProviderType::DTOProviderType::CodeLens => "$provideCodeLenses",
		ProviderType::DTOProviderType::DocumentFormatting => {
			"$provideDocumentFormattingEdits"
		},
		ProviderType::DTOProviderType::DocumentRangeFormatting => {
			"$provideDocumentRangeFormattingEdits"
		},
		ProviderType::DTOProviderType::OnTypeFormatting => {
			"$provideOnTypeFormattingEdits"
		},
		ProviderType::DTOProviderType::Rename => "$provideRenameEdits",
		ProviderType::DTOProviderType::DocumentLink => "$provideDocumentLinks",
		ProviderType::DTOProviderType::Color => "$provideDocumentColors",
		ProviderType::DTOProviderType::FoldingRange => "$provideFoldingRanges",
		ProviderType::DTOProviderType::Declaration => "$provideDeclaration",
		ProviderType::DTOProviderType::SelectionRange => {
			"$provideSelectionRanges"
		},
		ProviderType::DTOProviderType::InlayHint => "$provideInlayHints",
		ProviderType::DTOProviderType::SemanticTokens => {
			"$provideDocumentSemanticTokens"
		},
		ProviderType::DTOProviderType::DocumentRangeSemanticTokens => {
			"$provideDocumentRangeSemanticTokens"
		},
		ProviderType::DTOProviderType::LinkedEditingRange => {
			"$provideLinkedEditingRanges"
		},
		ProviderType::DTOProviderType::EvaluatableExpression => {
			"$provideEvaluatableExpression"
		},
		ProviderType::DTOProviderType::InlineValues => "$provideInlineValues",
		ProviderType::DTOProviderType::DocumentPasteEdit => {
			"$providePasteEdits"
		},
		ProviderType::DTOProviderType::DocumentDropEdit => {
			"$provideDocumentOnDropEdits"
		},
		ProviderType::DTOProviderType::InlineCompletion => {
			"$provideInlineCompletions"
		},
		ProviderType::DTOProviderType::MultiDocumentHighlight => {
			"$provideMultiDocumentHighlights"
		},
		ProviderType::DTOProviderType::NewSymbolNames => {
			"$provideNewSymbolNames"
		},
		ProviderType::DTOProviderType::StructuralDiff => {
			"$provideStructuralDiff"
		},
		_ => return None,
	})
}

use std::sync::Arc;

use Common::{
	Error::Common as Error_Common,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::{Value, json};
use tokio::sync::watch;
use Vine::{
	Client::Dispatch::SendRequest::Cancellable,
	Error::VineError::ErrorVineError as VineError,
};

use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::State::TaskLocal::ForwardRequestIdentifier,
	dev_log,
};
