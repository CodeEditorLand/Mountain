//! # CreateEffectForRequest::LanguageFeatures::Registration: snake-case registration table
//!
//! ## Contract
//!
//! - `Const`: the single declaration mapping the snake-case notification wire
//!   names to `ProviderType::Enum`; `Lower::Track` derives `Track::Projection`
//!   from it.
//!
//! ## Limits
//!
//! - Does not validate duplicate wires here; the build-time derivation owns
//!   that check.

/// The registration table: the single declaration of wire name to provider
/// kind. Snake-case wires come from the legacy notification channel;
/// camelCase wires are the MainThread `$register*` methods Relay forwards.
pub const Const:&[(&str, ProviderType::Enum)] = &[
	("register_hover_provider", ProviderType::Enum::Hover),

	("register_completion_item_provider", ProviderType::Enum::Completion),

	("register_definition_provider", ProviderType::Enum::Definition),

	("register_reference_provider", ProviderType::Enum::References),

	("register_code_actions_provider", ProviderType::Enum::CodeAction),

	(
		"register_document_highlight_provider",

		ProviderType::Enum::DocumentHighlight,
	),

	("register_document_symbol_provider", ProviderType::Enum::DocumentSymbol),

	(
		"register_work_space_symbol_provider",

		ProviderType::Enum::WorkspaceSymbol,
	),

	("register_rename_provider", ProviderType::Enum::Rename),

	(
		"register_document_formatting_provider",

		ProviderType::Enum::DocumentFormatting,
	),

	(
		"register_document_range_formatting_provider",

		ProviderType::Enum::DocumentRangeFormatting,
	),

	(
		"register_on_type_formatting_provider",

		ProviderType::Enum::OnTypeFormatting,
	),

	("register_signature_help_provider", ProviderType::Enum::SignatureHelp),

	("register_code_lens_provider", ProviderType::Enum::CodeLens),

	("register_folding_range_provider", ProviderType::Enum::FoldingRange),

	("register_selection_range_provider", ProviderType::Enum::SelectionRange),

	("register_semantic_tokens_provider", ProviderType::Enum::SemanticTokens),

	(
		"register_document_range_semantic_tokens_provider",

		ProviderType::Enum::DocumentRangeSemanticTokens,
	),

	("register_inlay_hints_provider", ProviderType::Enum::InlayHint),

	("register_type_hierarchy_provider", ProviderType::Enum::TypeHierarchy),

	("register_call_hierarchy_provider", ProviderType::Enum::CallHierarchy),

	(
		"register_linked_editing_range_provider",

		ProviderType::Enum::LinkedEditingRange,
	),

	("register_document_link_provider", ProviderType::Enum::DocumentLink),

	("register_color_provider", ProviderType::Enum::Color),

	("register_implementation_provider", ProviderType::Enum::Implementation),

	("register_type_definition_provider", ProviderType::Enum::TypeDefinition),

	("register_declaration_provider", ProviderType::Enum::Declaration),

	(
		"register_evaluatable_expression_provider",

		ProviderType::Enum::EvaluatableExpression,
	),

	("register_inline_values_provider", ProviderType::Enum::InlineValues),

	("register_new_symbol_names_provider", ProviderType::Enum::NewSymbolNames),

	("register_structural_diff_provider", ProviderType::Enum::StructuralDiff),

	// Providers added in VS Code >=1.87 - registration wires the handle into
	// the ProviderRegistration map so the Language Feature dispatch layer can
	// proxy back to Cocoon for `$provideXxx` requests.
	(
		"register_inline_completion_item_provider",

		ProviderType::Enum::InlineCompletion,
	),

	("register_inline_edit_provider", ProviderType::Enum::InlineEdit),

	(
		"register_multi_document_highlight_provider",

		ProviderType::Enum::MultiDocumentHighlight,
	),

	("register_mapped_edits_provider", ProviderType::Enum::MappedEdits),

	(
		"register_document_paste_edit_provider",

		ProviderType::Enum::DocumentPasteEdit,
	),

	(
		"register_document_drop_edit_provider",

		ProviderType::Enum::DocumentDropEdit,
	),
];

use Common::LanguageFeature::DTO::ProviderType;
