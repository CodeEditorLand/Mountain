//! # Mountain::RPC::CocoonService::GenericNotification::LanguageProviders::Dispatch
//!
//! ## What this is
//!
//! Dispatches a `register_*_provider` method string (29 variants) to the
//! correct `ProviderType` and registers it via `super::Register::Fn`.
//!
//! ## What it refuses
//!
//! - An unrecognised method: returns `false` without registering.
use CommonLibrary::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::RPC::CocoonService::CocoonServiceImpl;

pub fn Fn(Method:&str, Params:Value, Service:&CocoonServiceImpl) -> bool {
	let ProvType = Connective::Lookup! {
		Match: Method,

		Rows: {
			"register_hover_provider" => ProviderType::Enum::Hover,

			"register_completion_item_provider" => ProviderType::Enum::Completion,

			"register_definition_provider" => ProviderType::Enum::Definition,

			"register_reference_provider" => ProviderType::Enum::References,

			"register_code_actions_provider" => ProviderType::Enum::CodeAction,

			"register_document_highlight_provider" => ProviderType::Enum::DocumentHighlight,

			"register_document_symbol_provider" => ProviderType::Enum::DocumentSymbol,

			"register_work_space_symbol_provider" => ProviderType::Enum::WorkspaceSymbol,

			"register_rename_provider" => ProviderType::Enum::Rename,

			"register_document_formatting_provider" => ProviderType::Enum::DocumentFormatting,

			"register_document_range_formatting_provider" => ProviderType::Enum::DocumentRangeFormatting,

			"register_on_type_formatting_provider" => ProviderType::Enum::OnTypeFormatting,

			"register_signature_help_provider" => ProviderType::Enum::SignatureHelp,

			"register_code_lens_provider" => ProviderType::Enum::CodeLens,

			"register_folding_range_provider" => ProviderType::Enum::FoldingRange,

			"register_selection_range_provider" => ProviderType::Enum::SelectionRange,

			"register_semantic_tokens_provider" => ProviderType::Enum::SemanticTokens,

			"register_inlay_hints_provider" => ProviderType::Enum::InlayHint,

			"register_type_hierarchy_provider" => ProviderType::Enum::TypeHierarchy,

			"register_call_hierarchy_provider" => ProviderType::Enum::CallHierarchy,

			"register_linked_editing_range_provider" => ProviderType::Enum::LinkedEditingRange,

			"register_document_link_provider" => ProviderType::Enum::DocumentLink,

			"register_color_provider" => ProviderType::Enum::Color,

			"register_implementation_provider" => ProviderType::Enum::Implementation,

			"register_type_definition_provider" => ProviderType::Enum::TypeDefinition,

			"register_declaration_provider" => ProviderType::Enum::Declaration,

			"register_evaluatable_expression_provider" => ProviderType::Enum::EvaluatableExpression,

			"register_inline_values_provider" => ProviderType::Enum::InlineValues,

			"register_inline_completion_item_provider" => ProviderType::Enum::InlineCompletion,
		},

		Fallback: return false,
	};

	super::Register::Fn(Params, Service, ProvType);

	true
}
