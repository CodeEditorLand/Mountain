//! # CreateEffectForRequest::LanguageFeatures: the provider registration methods
//!
//! ## What this is
//!
//! Every method matching `register_*_provider` - the language-feature
//! registrations, matched by prefix and suffix together.
//!
//! ## What it refuses
//!
//! - An unregistration: the match requires the `register_` prefix, so
//!   `unregister_*_provider` is not claimed here and disposal is handled
//!   elsewhere.

/// matches.
pub fn Matches(MethodName:&str) -> bool {
	MethodName.starts_with("register_") && MethodName.ends_with("_provider")
}

use std::sync::Arc;

use CommonLibrary::{
	Environment::Requires::Trait as _,
	LanguageFeature::{DTO::ProviderType, Registry},
};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::{obj_str, obj_val},
	MappedEffectType::MappedEffect,
};

fn CreateProviderEffect(
	Parameters:&Value,

	ProviderKind:ProviderType::Enum,
) -> Option<Result<MappedEffect, String>> {
	// Defer registration into the async effect so we clone once here.
	let id_need = Parameters
		.get("handle")
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string();

	let selector_need =
		Parameters.get("language_selector").cloned().unwrap_or(Value::Null);

	let extension_id_need =
		Parameters.get("extension_id").cloned().unwrap_or(Value::Null);

	let options_need = Parameters.get("options").cloned();

	crate::effect!(run_time, {
		let provider:Arc<dyn Registry::Trait> = run_time.Environment.Require();

		let id = id_need;

		let selector = selector_need;

		let extension_id = extension_id_need;

		let options = options_need;

		provider
			.RegisterProvider(id, ProviderKind, selector, extension_id, options)
			.await
			.map(|handle| json!(handle))
			.map_err(|e| e.to_string())
	})
}

/// Creates effect.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"register_hover_provider" => {
			CreateProviderEffect(&Parameters, ProviderType::Enum::Hover)
		},

		"register_completion_item_provider" => {
			CreateProviderEffect(&Parameters, ProviderType::Enum::Completion)
		},

		"register_definition_provider" => {
			CreateProviderEffect(&Parameters, ProviderType::Enum::Definition)
		},

		"register_reference_provider" => {
			CreateProviderEffect(&Parameters, ProviderType::Enum::References)
		},

		"register_code_actions_provider" => {
			CreateProviderEffect(&Parameters, ProviderType::Enum::CodeAction)
		},

		"register_document_highlight_provider" => {
			CreateProviderEffect(
				&Parameters,
				ProviderType::Enum::DocumentHighlight,
			)
		},

		"register_document_symbol_provider" => {
			CreateProviderEffect(
				&Parameters,
				ProviderType::Enum::DocumentSymbol,
			)
		},

		"register_workspace_symbol_provider" => {
			CreateProviderEffect(
				&Parameters,
				ProviderType::Enum::WorkspaceSymbol,
			)
		},

		"register_rename_provider" => {
			CreateProviderEffect(&Parameters, ProviderType::Enum::Rename)
		},

		"register_document_formatting_provider" => {
			CreateProviderEffect(
				&Parameters,
				ProviderType::Enum::DocumentFormatting,
			)
		},

		"register_document_range_formatting_provider" => {
			CreateProviderEffect(
				&Parameters,
				ProviderType::Enum::DocumentRangeFormatting,
			)
		},

		"register_on_type_formatting_provider" => {
			CreateProviderEffect(
				&Parameters,
				ProviderType::Enum::OnTypeFormatting,
			)
		},

		"register_signature_help_provider" => {
			CreateProviderEffect(&Parameters, ProviderType::Enum::SignatureHelp)
		},

		"register_code_lens_provider" => {
			CreateProviderEffect(&Parameters, ProviderType::Enum::CodeLens)
		},

		"register_folding_range_provider" => {
			CreateProviderEffect(&Parameters, ProviderType::Enum::FoldingRange)
		},

		"register_selection_range_provider" => {
			CreateProviderEffect(
				&Parameters,
				ProviderType::Enum::SelectionRange,
			)
		},

		"register_semantic_tokens_provider" => {
			CreateProviderEffect(
				&Parameters,
				ProviderType::Enum::SemanticTokens,
			)
		},

		"register_inlay_hints_provider" => {
			CreateProviderEffect(&Parameters, ProviderType::Enum::InlayHint)
		},

		"register_type_hierarchy_provider" => {
			CreateProviderEffect(&Parameters, ProviderType::Enum::TypeHierarchy)
		},

		"register_call_hierarchy_provider" => {
			CreateProviderEffect(&Parameters, ProviderType::Enum::CallHierarchy)
		},

		"register_linked_editing_range_provider" => {
			CreateProviderEffect(
				&Parameters,
				ProviderType::Enum::LinkedEditingRange,
			)
		},

		"register_document_link_provider" => {
			CreateProviderEffect(&Parameters, ProviderType::Enum::DocumentLink)
		},

		"register_color_provider" => {
			CreateProviderEffect(&Parameters, ProviderType::Enum::Color)
		},

		"register_implementation_provider" => {
			CreateProviderEffect(
				&Parameters,
				ProviderType::Enum::Implementation,
			)
		},

		"register_type_definition_provider" => {
			CreateProviderEffect(
				&Parameters,
				ProviderType::Enum::TypeDefinition,
			)
		},

		"register_declaration_provider" => {
			CreateProviderEffect(&Parameters, ProviderType::Enum::Declaration)
		},

		"register_evaluatable_expression_provider" => {
			CreateProviderEffect(
				&Parameters,
				ProviderType::Enum::EvaluatableExpression,
			)
		},

		"register_inline_values_provider" => {
			CreateProviderEffect(&Parameters, ProviderType::Enum::InlineValues)
		},

		// Providers added in VS Code ≥1.87 - registration wires the handle into
		// the ProviderRegistration map so the Language Feature dispatch layer
		// can proxy back to Cocoon for `$provideXxx` requests.
		"register_inline_completion_item_provider" => {
			CreateProviderEffect(
				&Parameters,
				ProviderType::Enum::InlineCompletion,
			)
		},

		"register_inline_edit_provider" => {
			CreateProviderEffect(&Parameters, ProviderType::Enum::InlineEdit)
		},

		"register_multi_document_highlight_provider" => {
			CreateProviderEffect(
				&Parameters,
				ProviderType::Enum::MultiDocumentHighlight,
			)
		},

		"register_mapped_edits_provider" => {
			CreateProviderEffect(&Parameters, ProviderType::Enum::MappedEdits)
		},

		"register_document_paste_edit_provider" => {
			CreateProviderEffect(
				&Parameters,
				ProviderType::Enum::DocumentPasteEdit,
			)
		},

		"register_document_drop_edit_provider" => {
			CreateProviderEffect(
				&Parameters,
				ProviderType::Enum::DocumentDropEdit,
			)
		},

		_ => None,
	}
}
