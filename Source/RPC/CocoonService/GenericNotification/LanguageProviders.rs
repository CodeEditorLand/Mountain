//! Notification handlers: `register_*_provider` language feature registrations.
//! All follow the same pattern: extract `handle`, `language_selector`,
//! `extension_id` from `Params` and call `RegisterProvider`.
use CommonLibrary::LanguageFeature::DTO::ProviderType;
use serde_json::Value;

use crate::RPC::CocoonService::CocoonServiceImpl;

pub fn HandleRegisterProvider(
	Params:Value,

	Service:&CocoonServiceImpl,

	ProvType:ProviderType::Enum,
) {
	let Handle =
		Params.get("handle").and_then(|V| V.as_u64()).unwrap_or(0) as u32;

	let Selector =
		Params.get("language_selector").and_then(|V| V.as_str()).unwrap_or("*");

	let ExtID =
		Params.get("extension_id").and_then(|V| V.as_str()).unwrap_or("");

	Service.RegisterProvider(Handle, ProvType, Selector, ExtID);
}

/// Dispatch a `register_*_provider` method string to the correct
/// `ProviderType`. Returns `true` if the method was recognised and dispatched.
pub fn DispatchRegisterProvider(
	Method:&str,

	Params:Value,

	Service:&CocoonServiceImpl,
) -> bool {
	let ProvType = match Method {
		"register_hover_provider" => ProviderType::Enum::Hover,

		"register_completion_item_provider" => ProviderType::Enum::Completion,

		"register_definition_provider" => ProviderType::Enum::Definition,

		"register_reference_provider" => ProviderType::Enum::References,

		"register_code_actions_provider" => ProviderType::Enum::CodeAction,

		"register_document_highlight_provider" => {
			ProviderType::Enum::DocumentHighlight
		},

		"register_document_symbol_provider" => {
			ProviderType::Enum::DocumentSymbol
		},

		"register_workspace_symbol_provider" => {
			ProviderType::Enum::WorkspaceSymbol
		},

		"register_rename_provider" => ProviderType::Enum::Rename,

		"register_document_formatting_provider" => {
			ProviderType::Enum::DocumentFormatting
		},

		"register_document_range_formatting_provider" => {
			ProviderType::Enum::DocumentRangeFormatting
		},

		"register_on_type_formatting_provider" => {
			ProviderType::Enum::OnTypeFormatting
		},

		"register_signature_help_provider" => ProviderType::Enum::SignatureHelp,

		"register_code_lens_provider" => ProviderType::Enum::CodeLens,

		"register_folding_range_provider" => ProviderType::Enum::FoldingRange,

		"register_selection_range_provider" => {
			ProviderType::Enum::SelectionRange
		},

		"register_semantic_tokens_provider" => {
			ProviderType::Enum::SemanticTokens
		},

		"register_inlay_hints_provider" => ProviderType::Enum::InlayHint,

		"register_type_hierarchy_provider" => ProviderType::Enum::TypeHierarchy,

		"register_call_hierarchy_provider" => ProviderType::Enum::CallHierarchy,

		"register_linked_editing_range_provider" => {
			ProviderType::Enum::LinkedEditingRange
		},

		"register_document_link_provider" => ProviderType::Enum::DocumentLink,

		"register_color_provider" => ProviderType::Enum::Color,

		"register_implementation_provider" => {
			ProviderType::Enum::Implementation
		},

		"register_type_definition_provider" => {
			ProviderType::Enum::TypeDefinition
		},

		"register_declaration_provider" => ProviderType::Enum::Declaration,

		"register_evaluatable_expression_provider" => {
			ProviderType::Enum::EvaluatableExpression
		},

		"register_inline_values_provider" => ProviderType::Enum::InlineValues,

		// Inline completion: GitHub Copilot, Roo Code, Continue, etc.
		"register_inline_completion_item_provider" => {
			ProviderType::Enum::InlineCompletion
		},

		_ => return false,
	};

	HandleRegisterProvider(Params, Service, ProvType);

	true
}
