//! # LibraryMountain::Test::ProviderLookup::Support::Variants: every `ProviderType` variant

/// Every `ProviderType::DTOProviderType` variant in discriminant order.
pub fn Fn() -> &'static [ProviderType::DTOProviderType] {

	&[
		ProviderType::DTOProviderType::Completion,

		ProviderType::DTOProviderType::Hover,

		ProviderType::DTOProviderType::SignatureHelp,

		ProviderType::DTOProviderType::Definition,

		ProviderType::DTOProviderType::TypeDefinition,

		ProviderType::DTOProviderType::Implementation,

		ProviderType::DTOProviderType::References,

		ProviderType::DTOProviderType::DocumentHighlight,

		ProviderType::DTOProviderType::DocumentSymbol,

		ProviderType::DTOProviderType::WorkspaceSymbol,

		ProviderType::DTOProviderType::CodeAction,

		ProviderType::DTOProviderType::CodeLens,

		ProviderType::DTOProviderType::DocumentFormatting,

		ProviderType::DTOProviderType::DocumentRangeFormatting,

		ProviderType::DTOProviderType::OnTypeFormatting,

		ProviderType::DTOProviderType::Rename,

		ProviderType::DTOProviderType::DocumentLink,

		ProviderType::DTOProviderType::Color,

		ProviderType::DTOProviderType::FoldingRange,

		ProviderType::DTOProviderType::Declaration,

		ProviderType::DTOProviderType::SelectionRange,

		ProviderType::DTOProviderType::InlayHint,

		ProviderType::DTOProviderType::CallHierarchy,

		ProviderType::DTOProviderType::SemanticTokens,

		ProviderType::DTOProviderType::LinkedEditingRange,

		ProviderType::DTOProviderType::TypeHierarchy,

		ProviderType::DTOProviderType::EvaluatableExpression,

		ProviderType::DTOProviderType::InlineValues,

		ProviderType::DTOProviderType::Task,

		ProviderType::DTOProviderType::Authentication,

		ProviderType::DTOProviderType::TreeView,

		ProviderType::DTOProviderType::SourceControl,

		ProviderType::DTOProviderType::DebugAdapter,

		ProviderType::DTOProviderType::DebugConfiguration,

		ProviderType::DTOProviderType::TextDocumentContent,

		ProviderType::DTOProviderType::FileSystem,

		ProviderType::DTOProviderType::URIHandler,

		ProviderType::DTOProviderType::DocumentPasteEdit,

		ProviderType::DTOProviderType::DocumentDropEdit,

		ProviderType::DTOProviderType::NotebookSerializer,

		ProviderType::DTOProviderType::TerminalProfile,

		ProviderType::DTOProviderType::TerminalLink,

		ProviderType::DTOProviderType::InlineCompletion,

		ProviderType::DTOProviderType::FileDecoration,

		ProviderType::DTOProviderType::ExternalURIOpener,

		ProviderType::DTOProviderType::InlineEdit,

		ProviderType::DTOProviderType::MappedEdits,

		ProviderType::DTOProviderType::MultiDocumentHighlight,

		ProviderType::DTOProviderType::NotebookContent,

		ProviderType::DTOProviderType::RemoteAuthorityResolver,

		ProviderType::DTOProviderType::ResourceLabelFormatter,

		ProviderType::DTOProviderType::SCMResourceGroup,

		ProviderType::DTOProviderType::DocumentRangeSemanticTokens,

		ProviderType::DTOProviderType::NewSymbolNames,

		ProviderType::DTOProviderType::StructuralDiff,
	]
}

use Common::LanguageFeature::Contract::DTO::ProviderType;
