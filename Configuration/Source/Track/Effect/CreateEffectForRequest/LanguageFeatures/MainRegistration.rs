//! # CreateEffectForRequest::LanguageFeatures::MainRegistration: camelCase MainThread registration table
//!
//! ## Contract
//!
//! - `Const`: the parallel table mapping the camelCase MainThread `$register*`
//!   wire names to `ProviderType::Enum`; the `MainThread` domain claims these
//!   wires and delegates here.
//!
//! ## Limits
//!
//! - Does not validate duplicate wires here; the build-time derivation owns
//!   that check.

/// The camelCase MainThread registration table: the wire names Relay forwards
/// for `MainThreadLanguageFeaturesShape.$register*` methods mapped to the same
/// provider kinds as `Registration::Const`. The `MainThread` domain claims
/// these wires and delegates here; `Matches::Fn` deliberately does not accept
/// them.
pub const Const:&[(&str, ProviderType::Enum)] = &[
	("registerCallHierarchyProvider", ProviderType::Enum::CallHierarchy),

	("registerCodeActionSupport", ProviderType::Enum::CodeAction),

	("registerCodeLensSupport", ProviderType::Enum::CodeLens),

	("registerCompletionsProvider", ProviderType::Enum::Completion),

	("registerDeclarationSupport", ProviderType::Enum::Declaration),

	("registerDefinitionSupport", ProviderType::Enum::Definition),

	("registerDocumentColorProvider", ProviderType::Enum::Color),

	(
		"registerDocumentFormattingSupport",

		ProviderType::Enum::DocumentFormatting,
	),

	(
		"registerDocumentHighlightProvider",

		ProviderType::Enum::DocumentHighlight,
	),

	("registerDocumentLinkProvider", ProviderType::Enum::DocumentLink),

	(
		"registerDocumentOnDropEditProvider",

		ProviderType::Enum::DocumentDropEdit,
	),

	(
		"registerDocumentRangeSemanticTokensProvider",

		ProviderType::Enum::DocumentRangeSemanticTokens,
	),

	(
		"registerDocumentSemanticTokensProvider",

		ProviderType::Enum::SemanticTokens,
	),

	("registerDocumentSymbolProvider", ProviderType::Enum::DocumentSymbol),

	(
		"registerEvaluatableExpressionProvider",

		ProviderType::Enum::EvaluatableExpression,
	),

	("registerFoldingRangeProvider", ProviderType::Enum::FoldingRange),

	("registerHoverProvider", ProviderType::Enum::Hover),

	("registerImplementationSupport", ProviderType::Enum::Implementation),

	("registerInlayHintsProvider", ProviderType::Enum::InlayHint),

	("registerInlineCompletionsSupport", ProviderType::Enum::InlineCompletion),

	("registerInlineValuesProvider", ProviderType::Enum::InlineValues),

	(
		"registerLinkedEditingRangeProvider",

		ProviderType::Enum::LinkedEditingRange,
	),

	(
		"registerMultiDocumentHighlightProvider",

		ProviderType::Enum::MultiDocumentHighlight,
	),

	("registerNavigateTypeSupport", ProviderType::Enum::WorkspaceSymbol),

	("registerNewSymbolNamesProvider", ProviderType::Enum::NewSymbolNames),

	("registerOnTypeFormattingSupport", ProviderType::Enum::OnTypeFormatting),

	("registerPasteEditProvider", ProviderType::Enum::DocumentPasteEdit),

	(
		"registerRangeFormattingSupport",

		ProviderType::Enum::DocumentRangeFormatting,
	),

	("registerReferenceSupport", ProviderType::Enum::References),

	("registerRenameSupport", ProviderType::Enum::Rename),

	("registerSelectionRangeProvider", ProviderType::Enum::SelectionRange),

	("registerSignatureHelpProvider", ProviderType::Enum::SignatureHelp),

	("registerStructuralDiffProvider", ProviderType::Enum::StructuralDiff),

	("registerTypeDefinitionSupport", ProviderType::Enum::TypeDefinition),

	("registerTypeHierarchyProvider", ProviderType::Enum::TypeHierarchy),
];

use Common::LanguageFeature::DTO::ProviderType;
