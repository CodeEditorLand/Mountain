//! # CreateEffectForRequest::LanguageFeatures: the provider registration methods
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true when `MethodName` starts with `register_`
//!   and ends with `_provider`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: resolves the provider kind from `REGISTRATION` through
//!   `Track::Projection::Provider` and builds the registration effect.
//! - `REGISTRATION` MUST be the single declaration mapping wire names to
//!   `ProviderType::Enum`; `Lower::Track` derives `Track::Projection` from it.
//! - Refuses a wire with no row with `None` (mechanism: `?` on
//!   `Projection::Provider`); refuses an unregistration by requiring the
//!   `register_` prefix.
//!
//! ## Limits
//!
//! - Does not handle `unregister_*_provider`; disposal lives elsewhere.
//! - Does not validate duplicate wires here; the build-time derivation owns
//!   that check.

/// Returns `true` when `MethodName` starts with `register_` and ends with
/// `_provider`.
pub fn Matches(MethodName:&str) -> bool {

	MethodName.starts_with("register_") && MethodName.ends_with("_provider")
}

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	LanguageFeature::{DTO::ProviderType, Registry},
};

use serde_json::{Value, json};

use tauri::Runtime;

use crate::Track::Effect::{
	CreateEffectForRequest::Utilities::Params::{ObjStr, ObjVal},
	MappedEffectType::MappedEffect,
};

/// The registration table: the single declaration of wire name to provider
/// kind, in the order the arms were written.
pub const REGISTRATION:&[(&str, ProviderType::Enum)] = &[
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

/// Builds the registration effect for `ProviderKind` from the handle,
/// language selector, extension id and options fields.
///
/// # Errors
///
/// The effect resolves to `Err(String)` when `RegisterProvider` fails.
fn CreateProviderEffect(
	Parameters:&Value,

	ProviderKind:ProviderType::Enum,
) -> Option<Result<MappedEffect, String>> {

	// Defer registration into the async effect so we clone once here.
	let id_need = M!(Parameters |> Key("handle") |> Texted |> Or("") |> Genic);

	let selector_need =
		M!(Parameters |> Key("language_selector") |> Clone |> Null);

	let extension_id_need =
		M!(Parameters |> Key("extension_id") |> Clone |> Null);

	let options_need = M!(Parameters |> Key("options") |> Clone);

	effect!(run_time, {
		let provider:Arc<dyn Registry::Trait> = run_time.Environment.Require();

		let id = id_need;

		let selector = selector_need;

		let extension_id = extension_id_need;

		let options = options_need;

		M!(provider
			.RegisterProvider(id, ProviderKind, selector, extension_id, options)
			.await
			.map(|handle| json!(handle))
			|> Text)
	})
}

/// Builds the registration effect for `MethodName`, or returns `None` when
/// `MethodName` has no row in `REGISTRATION`.
///
/// The lookup is generated from `REGISTRATION`, so the table above is the only
/// declaration of the mapping. A wire with no row is not registered.
///
/// # Errors
///
/// The effect resolves to `Err(String)` when the provider registry call
/// fails; a wire with no row returns `None` before an effect is built.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {

	CreateProviderEffect(
		&Parameters,

		crate::Track::Projection::Provider(MethodName)?,
	)
}
