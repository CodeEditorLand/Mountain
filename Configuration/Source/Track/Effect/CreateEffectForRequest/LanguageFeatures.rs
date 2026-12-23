//! # CreateEffectForRequest::LanguageFeatures: provider registration and invocation
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true when `MethodName` starts with `register_`
//!   and ends with `_provider` (the legacy notification registration wires).
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: resolves a registration wire from `REGISTRATION` and builds the
//!   registration effect.
//! - `CreateSupportEffect<R:Runtime>(&str, Value) ->
//!   Option<Result<MappedEffect, String>>`: handles the MainThread
//!   language-feature methods that the `MainThread` domain delegates here:
//!   `unregister`, the `emit*` events, the file-data resolvers and the
//!   `provide*`/`prepare*` provider calls (including `provideNewSymbolNames`
//!   and `provideStructuralDiff`).
//! - `MainThreadRegistration` / `CreateMainThreadRegistration`: the camelCase
//!   MainThread registration wires (`registerHoverProvider`,
//!   `registerCompletionsProvider`, ...) map through `MAIN_REGISTRATION` to the
//!   same registration effect; they are claimed by the `MainThread` domain, not
//!   by `Matches`.
//! - `REGISTRATION` MUST be the single declaration mapping the snake-case
//!   notification wire names to `ProviderType::Enum`; `Lower::Track` derives
//!   `Track::Projection` from it. `MAIN_REGISTRATION` is the parallel table for
//!   the camelCase MainThread wires.
//! - `MAIN_REGISTRATION` MUST map `registerNavigateTypeSupport` to
//!   `ProviderType::Enum::WorkspaceSymbol`: that is the extHost
//!   `registerWorkspaceSymbolProvider` wire (the workbench handler registers a
//!   workspace-symbol provider), so `$provideWorkspaceSymbols` and
//!   `$resolveWorkspaceSymbol` can find the registration by kind.
//! - Registration MUST store the provider under the extension-host handle
//!   (`ApplicationState.Extension.ProviderRegistration`) with sidecar
//!   `"cocoon-main"`, so the reverse `$provide*` call carries the handle Cocoon
//!   knows. It accepts both the object shape (`handle`, `language_selector`,
//!   `extension_id`, `options`) and the positional MainThread shape (`[handle,
//!   selector, ...]`).
//! - Registration and `unregister` MUST mirror the provider in the resolve
//!   lifecycle (`Lifecycle::ProviderRegistered`/`ProviderUnregistered`) so the
//!   resolve-capable `provide*` arms can record item sessions and
//!   `$resolve*`/`$release*` callbacks can validate the handle.
//! - `provide*`/`prepare*` MUST resolve the document URI and position from
//!   either shape and forward to the matching
//!   `LanguageFeature::Registry::Trait` call (or, for `NewSymbolNames` and
//!   `StructuralDiff`, the inherent `MountainEnvironment` helper), returning
//!   the provider's JSON result (`null` when no provider answers). Position
//!   input may be zero-based `{line, character}`/`_line`/`_character` or
//!   one-based `{lineNumber, column}`; the effect always builds a zero-based
//!   `Position::Struct` and the feature methods convert it to the one-based
//!   extHost wire position before forwarding.
//! - Hover, completion, location and formatting providers (`provideHover`,
//!   `provideCompletionItems`, `provideDefinition`, `provideTypeDefinition`,
//!   `provideImplementation`, `provideDeclaration`, `provideReferences`,
//!   `provideDocumentFormattingEdits`, `provideDocumentRangeFormattingEdits`,
//!   `provideDocumentRangesFormattingEdits`, `provideOnTypeFormattingEdits`)
//!   MUST forward raw sidecar replies through `ProviderLookup::ProvideRawValue`
//!   (or `Forward::Request_Method` for `provideDocumentRangesFormattingEdits`,
//!   whose provider kind maps to the single-range method): the extHost returns
//!   the compressed suggest DTO, `$mid` URI `LocationLink`/location shapes,
//!   TextEdit DTOs keyed `text` and verbose-hover fields (not the typed Common
//!   DTOs).
//! - `provideCompletionItems` MUST use `Resolve::CompletionItemsRaw` rather
//!   than `ProvideRawValue` so the raw `$provideCompletionItems` reply has its
//!   `x` cache id recorded and is annotated with `_providerHandle` for
//!   `$resolveCompletionItem`/`$releaseCompletionItems`.
//! - `provideDocumentRangesFormattingEdits`, `provideColorPresentations`,
//!   `provideMultiDocumentHighlights`, `provideDocumentOnDropEdits`,
//!   `prepareDocumentPaste` and `providePasteEdits` resolve the URI and
//!   positional arguments and delegate to the matching `Registry::Trait`
//!   method; the drop/paste arms accept the optional leading numeric
//!   `requestId` argument before the resource.
//! - `provideDocumentSemanticTokens`/`provideSemanticTokensFull` MUST forward
//!   the wire's optional `previousResultId` (numeric or string) as a string
//!   through `ProvideSemanticTokensFullWithPrevious`; the extHost expects the
//!   numeric adapter id, which Cocoon coerces.
//!   `provideDocumentRangeSemanticTokens` forwards only the range because the
//!   compiled extHost range method takes no previous result id.
//! - Hierarchy traversal MUST preserve the provider `handle`, `sessionId`,
//!   `itemId` and optional `uri` from either `[handle, sessionId, itemId,
//!   token]`, `[handle, item]` or a named object into the item DTO so the
//!   feature method can resolve the registration by handle and send `[handle,
//!   sessionId, itemId]` (mechanism: `HierarchyItemOf`).
//! - `provide*`/`prepare*` MUST bind the wire's cancellation token (the last
//!   positional argument, or the named `token`/`cancellationToken`/`requestId`
//!   field) as `MountainEnvironment::WithRequestIdentifier` around the effect
//!   so `InvokeProvider` registers it for `language:cancelRequest`.
//! - `provideNewSymbolNames` MUST ask the ext host whether the provider
//!   supports the automatic trigger kind through
//!   `MainThreadServices::SendSupportsAutomaticNewSymbolNamesTriggerKind`
//!   (`ExtHostLanguageFeatures$supportsAutomaticNewSymbolNamesTriggerKind`) and
//!   store the answer in
//!   `MainThread.Services.NewSymbolNamesTriggerSupport[<handle>]` before
//!   forwarding the provider call; a failed probe does not fail the provide.
//!   `emitInlineCompletionsChange` MUST push the current inline-completions
//!   unification state (`{ codeUnification, modelUnification,
//!   extensionUnification, expAssignments }`, with `extensionUnification` read
//!   from `chat.extensionUnification.enabled`) through
//!   `MainThreadServices::SendInlineCompletionsUnificationState`
//!   (`ExtHostLanguageFeatures$acceptInlineCompletionsUnificationState`).
//! - `unregister` MUST remove the provider registered under the handle.
//! - Refuses a wire with no row and no handler with `None` (mechanism: `?` on
//!   `ProviderOf` and the fall-through arm).
//!
//! ## Limits
//!
//! - Does not validate duplicate wires here; the build-time derivation owns
//!   that check.
//! - `provideNewSymbolNames` and `provideStructuralDiff` dispatch through
//!   `MountainEnvironment`'s inherent helpers because `Registry::Trait` does
//!   not declare those two provider kinds.
//! - The raw `provideHover` arm forwards the ext-host `HoverContext`
//!   (`includeDeclaration`, `verbosity`) as the fourth provider argument,
//!   defaulting to `{}` when the wire omits it. The typed
//!   `Registry::ProvideHover` path (gRPC `ProvideHoverRequest`) has no context
//!   parameter. The typed gRPC `ProvideSemanticTokensFull` path also has no
//!   previous-result-id field (the JSON IPC and MainThread effect paths use the
//!   inherent `ProvideSemanticTokensFullWithPrevious` helper instead).
//! - The `emit*` events have no Mountain backend and return `null`.
//! - The `resolvePasteFileData`/`resolveDocumentOnDropFileData` arms answer
//!   from `DataTransfer`'s per-request cache (`{ "buffer": <base64> }`); the
//!   bytes are only present while the originating provide forward is in flight
//!   and only when the renderer embedded them, so a missing request or data id
//!   fails explicitly instead of returning empty content.

/// Returns `true` when `MethodName` is claimed by the `LanguageFeatures`
/// domain.
pub fn Matches(MethodName:&str) -> bool {
	MethodName.starts_with("register_") && MethodName.ends_with("_provider")
}

use std::sync::Arc;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use Common::{
	Configuration::{DTO::Overrides, Provider::Trait as _},
	LanguageFeature::{
		DTO::{Position, ProviderType},
		Registry::Trait as _,
	},
};
use serde::Serialize;
use serde_json::{Value, json};
use tauri::Runtime;
use url::Url;

use crate::{
	ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO,
	Environment::LanguageFeatureProvider::{
		FeatureMethods::{Forward, Resolve, Wire},
		Lifecycle,
		ProviderLookup::ProvideRawValue,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Params::{ObjStr, ObjVal},
		MappedEffectType::MappedEffect,
	},
	dev_log,
};

/// The registration table: the single declaration of wire name to provider
/// kind. Snake-case wires come from the legacy notification channel;
/// camelCase wires are the MainThread `$register*` methods Relay forwards.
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

/// The camelCase MainThread registration table: the wire names Relay forwards
/// for `MainThreadLanguageFeaturesShape.$register*` methods mapped to the same
/// provider kinds as `REGISTRATION`. The `MainThread` domain claims these
/// wires and delegates here; `Matches` deliberately does not accept them.
pub const MAIN_REGISTRATION:&[(&str, ProviderType::Enum)] = &[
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

/// Looks up the provider kind registered under `MethodName` in
/// `REGISTRATION`.
fn ProviderOf(MethodName:&str) -> Option<ProviderType::Enum> {
	for (Wire, Kind) in REGISTRATION {
		if *Wire == MethodName {
			return Some(*Kind);
		}
	}

	None
}

/// Normalises a selector value into the shape `ProviderLookup` matches.
fn SelectorOf(Raw:Value) -> Value {
	match Raw {
		Value::Null => json!("*"),

		Value::String(Text) => json!([{ "language": Text }]),

		Other => Other,
	}
}

/// Reads a URI-shaped value (bare string or `UriComponents` object) into a
/// parseable URL.
fn UrlOf(Value:&Value) -> Option<Url> {
	let Text = match Value {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			if let Some(External) =
				Object.get("external").and_then(Value::as_str)
			{
				External.to_string()
			} else if let Some(Value_) =
				Object.get("value").and_then(Value::as_str)
			{
				Value_.to_string()
			} else {
				let Scheme = Object
					.get("scheme")
					.and_then(Value::as_str)
					.unwrap_or("file");

				let Authority = Object
					.get("authority")
					.and_then(Value::as_str)
					.unwrap_or("");

				let Path =
					Object.get("path").and_then(Value::as_str).unwrap_or("");

				format!("{}://{}{}", Scheme, Authority, Path)
			}
		},

		_ => return None,
	};

	match Text.is_empty() {
		true => None,

		false => Url::parse(&Text).ok(),
	}
}

/// Reads a `{ line, character }` (or `_line`/`_character`) zero-based value or
/// a `{ lineNumber, column }` one-based value into the zero-based DTO
/// position.
fn PositionOf(Value:&Value) -> Position::Struct {
	let ZeroBased = Value.get("line").is_some()
		|| Value.get("character").is_some()
		|| Value.get("_line").is_some()
		|| Value.get("_character").is_some()
		|| Value.get("Line").is_some()
		|| Value.get("Character").is_some();

	let (Line, Character) = match ZeroBased {
		true => {
			let Line = Value
				.get("line")
				.or_else(|| Value.get("_line"))
				.or_else(|| Value.get("Line"))
				.and_then(Value::as_u64)
				.unwrap_or(0);

			let Character = Value
				.get("character")
				.or_else(|| Value.get("_character"))
				.or_else(|| Value.get("Character"))
				.and_then(Value::as_u64)
				.unwrap_or(0);

			(Line, Character)
		},

		false => {
			let Line =
				Value.get("lineNumber").and_then(Value::as_u64).unwrap_or(1);

			let Column =
				Value.get("column").and_then(Value::as_u64).unwrap_or(1);

			(Line.saturating_sub(1), Column.saturating_sub(1))
		},
	};

	Position::Struct { Column:Character as u32, LineNumber:Line as u32 }
}

/// Builds the hierarchy item DTO from either the positional
/// `[handle, sessionId, itemId, token]` / `[handle, item]` shape or a named
/// object, preserving the provider handle and any `uri` for lookup.
fn HierarchyItemOf(Parameters:&Value) -> Value {
	let mut Item = serde_json::Map::new();

	let Keys = [
		"handle",
		"sessionId",
		"itemId",
		"uri",
		"resource",
		"_sessionId",
		"_itemId",
	];

	if let Some(Object) = Parameters.as_object() {
		for Key in Keys {
			if let Some(Value_) = Object.get(Key) {
				Item.insert(Key.to_string(), Value_.clone());
			}
		}

		if let Some(Inner) = Object.get("item").and_then(Value::as_object) {
			for Key in Keys {
				if let Some(Value_) = Inner.get(Key) {
					if !Item.contains_key(Key) {
						Item.insert(Key.to_string(), Value_.clone());
					}
				}
			}
		}
	} else if let Some(Array) = Parameters.as_array() {
		if let Some(Handle) = Array.first() {
			Item.insert("handle".to_string(), Handle.clone());
		}

		match Array.get(1) {
			Some(Value::Object(Inner)) => {
				for Key in Keys {
					if let Some(Value_) = Inner.get(Key) {
						if !Item.contains_key(Key) {
							Item.insert(Key.to_string(), Value_.clone());
						}
					}
				}
			},

			Some(SessionId) => {
				Item.insert("sessionId".to_string(), SessionId.clone());
			},

			None => {},
		}

		if !matches!(Array.get(1), Some(Value::Object(_))) {
			if let Some(ItemId) = Array.get(2) {
				Item.insert("itemId".to_string(), ItemId.clone());
			}
		}
	}

	Value::Object(Item)
}

/// Reads the resource argument of a `provide*` call from either the positional
/// MainThread array (`[handle, resource, ...]`) or a named object.
fn ResourceOf(Parameters:&Value) -> Value {
	match Parameters {
		Value::Array(_) => Parameters.get(1).cloned().unwrap_or(Value::Null),

		Value::Object(_) => {
			Parameters
				.get("resource")
				.or_else(|| Parameters.get("uri"))
				.cloned()
				.unwrap_or(Value::Null)
		},

		_ => Value::Null,
	}
}

/// Reads one positional argument with a `null` fallback.
fn ArgOf(Parameters:&Value, Index:usize) -> Value {
	Parameters.get(Index).cloned().unwrap_or(Value::Null)
}

/// Reads an optional semantic-token previous result id as a string from either
/// the positional MainThread array or a named object.
fn PreviousResultIdOf(Parameters:&Value, Index:usize) -> Option<String> {
	fn TextOf(Value:&Value) -> Option<String> {
		match Value {
			Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

			Value::Number(Number) => {
				Number.as_u64().map(|Value_| Value_.to_string())
			},

			Value::Object(Object) => {
				Object
					.get("previousResultId")
					.or_else(|| Object.get("resultId"))
					.or_else(|| Object.get("id"))
					.and_then(TextOf)
			},

			_ => None,
		}
	}

	let Raw = match Parameters {
		Value::Array(_) => {
			Parameters.get(Index).cloned().unwrap_or(Value::Null)
		},

		Value::Object(_) => {
			Parameters
				.get("previousResultId")
				.or_else(|| Parameters.get("previous_result_id"))
				.cloned()
				.unwrap_or(Value::Null)
		},

		_ => Value::Null,
	};

	TextOf(&Raw)
}

/// Serialises a provider outcome: `Ok(None)` becomes `null`, `Err` becomes the
/// effect error string.
fn JsonOf<T:Serialize>(
	Outcome:Result<Option<T>, Common::Error::Common::Enum>,
) -> Result<Value, String> {
	match Outcome {
		Ok(Some(Value_)) => {
			serde_json::to_value(Value_).map_err(|Error| Error.to_string())
		},

		Ok(None) => Ok(Value::Null),

		Err(Error) => Err(Error.to_string()),
	}
}

/// Builds the registration effect for `ProviderKind` from either the object
/// notification shape or the positional MainThread shape.
///
/// The provider is stored under the extension-host handle so reverse
/// `$provide*` calls carry the handle Cocoon registered.
fn CreateProviderEffect(
	Parameters:&Value,

	ProviderKind:ProviderType::Enum,
) -> Option<Result<MappedEffect, String>> {
	let (Handle, Selector, ExtensionID, Options) = match Parameters {
		Value::Object(Object) => {
			let Handle =
				Object.get("handle").and_then(Value::as_u64).unwrap_or(0)
					as u32;

			let Selector = SelectorOf(
				Object
					.get("language_selector")
					.or_else(|| Object.get("selector"))
					.cloned()
					.unwrap_or(Value::Null),
			);

			let ExtensionID = Object
				.get("extension_id")
				.or_else(|| Object.get("extensionId"))
				.cloned()
				.unwrap_or(json!(""));

			let Options = Object.get("options").cloned();

			(Handle, Selector, ExtensionID, Options)
		},

		Value::Array(Items) => {
			let Handle =
				Items.first().and_then(Value::as_u64).unwrap_or(0) as u32;

			let Selector =
				SelectorOf(Items.get(1).cloned().unwrap_or(Value::Null));

			// Extension ids are dotted identifiers (`publisher.name`); the
			// registration argument position varies by provider, so scan the
			// remaining string arguments for the first dotted identifier.
			let ExtensionID = Items
				.iter()
				.skip(2)
				.filter_map(Value::as_str)
				.find(|Text| {
					Text.contains('.')
						&& !Text.contains(' ')
						&& !Text.contains('/')
						&& !Text.contains('\\')
				})
				.map(|Text| json!(Text))
				.unwrap_or(json!(""));

			let Options = match Items.len() > 2 {
				true => Some(json!({ "arguments": Items })),

				false => None,
			};

			(Handle, Selector, ExtensionID, Options)
		},

		_ => (0, json!("*"), json!(""), None),
	};

	effect!(run_time, {
		let Dto = ProviderRegistrationDTO {
			ExtensionIdentifier:ExtensionID,
			Handle,
			Options,
			ProviderType:ProviderKind,
			Selector,
			SideCarIdentifier:"cocoon-main".to_string(),
		};

		run_time
			.Environment
			.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(Handle, Dto);

		if let Some(LifecycleKind) = Lifecycle::Kind::FromProvider(ProviderKind)
		{
			Lifecycle::ProviderRegistered(Handle, LifecycleKind);
		}

		dev_log!(
			"extensions",
			"[LanguageFeatures] registered {:?} provider handle={}",
			ProviderKind,
			Handle
		);

		Ok(json!(Handle))
	})
}

/// Looks up the provider kind for a camelCase MainThread registration wire.
pub fn MainThreadRegistration(MethodName:&str) -> Option<ProviderType::Enum> {
	for (Wire, Kind) in MAIN_REGISTRATION {
		if *Wire == MethodName {
			return Some(*Kind);
		}
	}

	None
}

/// Builds the registration effect for a camelCase MainThread wire, or returns
/// `None` when the wire has no row in `MAIN_REGISTRATION`.
pub fn CreateMainThreadRegistration(
	Parameters:&Value,

	MethodName:&str,
) -> Option<Result<MappedEffect, String>> {
	MainThreadRegistration(MethodName)
		.and_then(|ProviderKind| CreateProviderEffect(Parameters, ProviderKind))
}

/// Builds the effect for a snake-case `register_*_provider` wire, or returns
/// `None` when the method has no row in `REGISTRATION`.
///
/// # Errors
///
/// The effect resolves to `Err(String)` only if the provider registration
/// path reports one; a wire with no row returns `None` before an effect is
/// built.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	ProviderOf(MethodName).and_then(|ProviderKind| {
		CreateProviderEffect(&Parameters, ProviderKind)
	})
}

/// Extracts the cancellation token (renderer request id) from a `$provide*` /
/// `$prepare*` wire's positional array or named object. The token is the last
/// positional argument; a string is the request id and an object may carry
/// `requestId` / `requestID` / `id`.
fn CancellationTokenOf(Parameters:&Value) -> Option<String> {
	let Candidate = match Parameters {
		// Require at least `[handle, argument, token]` so a two-argument call
		// whose second argument is a string (for example the workspace-symbol
		// query) is not mistaken for a cancellation token.
		Value::Array(Items) if Items.len() >= 3 => Items.last(),

		Value::Array(_) => None,

		Value::Object(Object) => {
			Object
				.get("cancellationToken")
				.or_else(|| Object.get("token"))
				.or_else(|| Object.get("requestId"))
		},

		_ => None,
	};

	let Candidate = Candidate?;

	match Candidate {
		Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

		Value::Object(Object) => {
			Object
				.get("requestId")
				.or_else(|| Object.get("requestID"))
				.or_else(|| Object.get("id"))
				.and_then(Value::as_str)
				.filter(|Text| !Text.is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
}

/// Builds the effect for a MainThread language-feature support method
/// (`unregister`, the `emit*` events, the file-data resolvers, the
/// `provide*`/`prepare*` calls), or returns `None` when the method has no
/// handler.
///
/// # Errors
///
/// The effect resolves to `Err(String)` when a provider invocation fails; a
/// wire with no row returns `None` before an effect is built.
pub fn CreateSupportEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	let RequestIdentifier = if MethodName.starts_with("provide")
		|| MethodName.starts_with("prepare")
	{
		CancellationTokenOf(&Parameters)
	} else {
		None
	};

	let Outcome = match MethodName {
		// MainThreadLanguageFeaturesShape.$unregister(handle).
		"unregister" => {
			effect!(run_time, {
				let Handle = match &Parameters {
					Value::Array(_) => {
						Parameters.get(0).and_then(Value::as_u64).unwrap_or(0)
							as u32
					},

					Value::Object(_) => {
						ObjVal(&Parameters, "handle").as_u64().unwrap_or(0)
							as u32
					},

					_ => 0,
				};

				run_time
					.Environment
					.ApplicationState
					.Extension
					.ProviderRegistration
					.UnregisterProvider(Handle);

				Lifecycle::ProviderUnregistered(Handle);

				Ok(json!(null))
			})
		},

		// Inline-completions change notifications also refresh the ext host's
		// inline-completions unification state. The state is derived from the
		// `chat.extensionUnification.enabled` setting; Mountain has no
		// experiment-assignment service, so the two unification flags stay
		// false and `expAssignments` is empty.
		"emitInlineCompletionsChange" => {
			effect!(run_time, {
				let ExtensionUnification = run_time
					.Environment
					.GetConfigurationValue(
						Some("chat.extensionUnification.enabled".to_string()),
						Overrides::Struct::default(),
					)
					.await
					.ok()
					.and_then(|Value_| Value_.as_bool())
					.unwrap_or(false);

				let UnificationState = json!({
					"codeUnification": false,
					"expAssignments": [],
					"extensionUnification": ExtensionUnification,
					"modelUnification": false,
				});

				if let Err(Error) =
					super::MainThread::MainThreadServices::SendInlineCompletionsUnificationState(
						&run_time.Environment,

						UnificationState,
					)
					.await
				{
					dev_log!(
						"language-features",

						"warn: [emitInlineCompletionsChange] acceptInlineCompletionsUnificationState \
						 failed: {}",
						Error
					);
				}

				Ok(json!(null))
			})
		},

		// MainThreadLanguageFeaturesShape event notifications: the workbench
		// has no code-lens/folding/semantic-token event registry to refresh.
		"emitCodeLensEvent"
		| "emitDocumentRangeSemanticTokensEvent"
		| "emitDocumentSemanticTokensEvent"
		| "emitFoldingRangeEvent"
		| "emitInlayHintsEvent"
		| "emitInlineCompletionModelInfoChange"
		| "emitInlineCompletionProviderOptionsChange"
		| "emitInlineValuesEvent" => {
			effect!(run_time, {
				let _ = run_time;

				Ok(json!(null))
			})
		},

		// MainThreadLanguageFeaturesShape file-data resolvers: answer the
		// bytes the renderer embedded in the data-transfer DTO for the
		// in-flight paste/drop request (`[handle, requestId, dataId]` or a
		// named `{ requestId, dataId }` payload). Cocoon's Relay revives the
		// `{ buffer: <base64> }` reply into a workbench `VSBuffer`.
		"resolvePasteFileData" | "resolveDocumentOnDropFileData" => {
			effect!(run_time, {
				let (RequestID, DataID) = match &Parameters {
					Value::Array(Items) => {
						(
							Items.get(1).and_then(Value::as_u64),
							Items
								.get(2)
								.and_then(Value::as_str)
								.map(str::to_string),
						)
					},

					Value::Object(Object) => {
						(
							Object
								.get("requestId")
								.or_else(|| Object.get("requestID"))
								.and_then(Value::as_u64),
							Object
								.get("dataId")
								.or_else(|| Object.get("dataItemId"))
								.or_else(|| Object.get("id"))
								.and_then(Value::as_str)
								.map(str::to_string),
						)
					},

					_ => (None, None),
				};

				let (Some(RequestID), Some(DataID)) = (RequestID, DataID)
				else {
					return Err(
						"file-data resolver requires requestId and dataId"
							.to_string(),
					);
				};

				let _ = run_time;

				match crate::Environment::LanguageFeatureProvider::DataTransfer::Resolve(
					RequestID,

					&DataID,
				) {
					Some(Bytes) => {
						Ok(json!({ "buffer": STANDARD.encode(Bytes) }))
					},

					None => Err(format!(
						"no file data for request {} id {}",

						RequestID, DataID
					)),
				}
			})
		},

		// ---- $provide* / $prepare* provider invocations ----
		"provideHover" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Position_ = PositionOf(&ArgOf(&Parameters, 2));

				// Vanilla `$provideHover(handle, resource, position, context,
				// token)` takes a `HoverContext`; forward the caller's object
				// (includeDeclaration/verbosity) and default to an empty one.
				let Context = match ArgOf(&Parameters, 3) {
					Value::Object(_) => ArgOf(&Parameters, 3),

					_ => json!({}),
				};

				let Outcome:Result<Option<Value>, _> = ProvideRawValue(
					&run_time.Environment,
					ProviderType::Enum::Hover,
					&URI,
					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),
						Wire::Position(&Position_),
						Context,
					],
				)
				.await;

				JsonOf(Outcome)
			})
		},

		"provideCompletionItems" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Position_ = PositionOf(&ArgOf(&Parameters, 2));

				let Context = match ArgOf(&Parameters, 3) {
					Value::Object(_) => ArgOf(&Parameters, 3),

					_ => json!({ "triggerKind": 0 }),
				};

				let CancellationToken = Parameters
					.get(4)
					.cloned()
					.or_else(|| Parameters.get("cancellationToken").cloned())
					.or_else(|| Parameters.get("token").cloned())
					.unwrap_or(Value::Null);

				JsonOf(
					Resolve::CompletionItemsRaw(
						&run_time.Environment,
						URI,
						Position_,
						Context,
						CancellationToken,
					)
					.await,
				)
			})
		},

		"provideDefinition" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Position_ = PositionOf(&ArgOf(&Parameters, 2));

				let Outcome:Result<Option<Value>, _> = ProvideRawValue(
					&run_time.Environment,
					ProviderType::Enum::Definition,
					&URI,
					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),
						Wire::Position(&Position_),
					],
				)
				.await;

				JsonOf(Outcome)
			})
		},

		"provideReferences" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Position_ = PositionOf(&ArgOf(&Parameters, 2));

				let Context = match ArgOf(&Parameters, 3) {
					Value::Object(_) => ArgOf(&Parameters, 3),

					_ => json!({ "includeDeclaration": true }),
				};

				let Outcome:Result<Option<Value>, _> = ProvideRawValue(
					&run_time.Environment,
					ProviderType::Enum::References,
					&URI,
					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),
						Wire::Position(&Position_),
						Context,
					],
				)
				.await;

				JsonOf(Outcome)
			})
		},

		"provideDocumentSymbols" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				JsonOf(run_time.Environment.ProvideDocumentSymbols(URI).await)
			})
		},

		"provideWorkspaceSymbols" => {
			effect!(run_time, {
				let Query = match Parameters.get(1) {
					Some(Value::String(Text)) => Text.clone(),

					Some(Value::Object(Object)) => {
						ObjStr(&Value::Object(Object.clone()), "query")
							.to_string()
					},

					_ => {
						Parameters
							.get("query")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},
				};

				JsonOf(
					run_time.Environment.ProvideWorkSpaceSymbols(Query).await,
				)
			})
		},

		"provideCodeActions" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Range = ArgOf(&Parameters, 2);

				let Context = ArgOf(&Parameters, 3);

				JsonOf(
					run_time
						.Environment
						.ProvideCodeActions(URI, Range, Context)
						.await,
				)
			})
		},

		"provideCodeLenses" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				JsonOf(run_time.Environment.ProvideCodeLenses(URI).await)
			})
		},

		"provideDocumentFormattingEdits" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Options = ArgOf(&Parameters, 2);

				let Outcome:Result<Option<Value>, _> = ProvideRawValue(
					&run_time.Environment,
					ProviderType::Enum::DocumentFormatting,
					&URI,
					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),
						Options,
					],
				)
				.await;

				JsonOf(Outcome)
			})
		},

		"provideDocumentRangeFormattingEdits" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Range = ArgOf(&Parameters, 2);

				let Options = ArgOf(&Parameters, 3);

				let Outcome:Result<Option<Value>, _> = ProvideRawValue(
					&run_time.Environment,
					ProviderType::Enum::DocumentRangeFormatting,
					&URI,
					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),
						Wire::Range(&Range),
						Options,
					],
				)
				.await;

				JsonOf(Outcome)
			})
		},

		"provideDocumentRangesFormattingEdits" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Ranges = ArgOf(&Parameters, 2);

				let Options = ArgOf(&Parameters, 3);

				let Outcome:Result<Option<Value>, _> = Forward::Request_Method(
					&run_time.Environment,
					ProviderType::Enum::DocumentRangeFormatting,
					&URI,
					"$provideDocumentRangesFormattingEdits",
					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),
						Wire::Ranges(&Ranges),
						Options,
					],
				)
				.await;

				JsonOf(Outcome)
			})
		},

		"provideOnTypeFormattingEdits" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Position_ = PositionOf(&ArgOf(&Parameters, 2));

				let Character =
					ArgOf(&Parameters, 3).as_str().unwrap_or("").to_string();

				let Options = ArgOf(&Parameters, 4);

				let Outcome:Result<Option<Value>, _> = ProvideRawValue(
					&run_time.Environment,
					ProviderType::Enum::OnTypeFormatting,
					&URI,
					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),
						Wire::Position(&Position_),
						json!(Character),
						Options,
					],
				)
				.await;

				JsonOf(Outcome)
			})
		},

		"providePasteEdits" => {
			effect!(run_time, {
				let RequestScoped = ArgOf(&Parameters, 1).is_number();

				let ResourceIndex = match RequestScoped {
					true => 2usize,

					false => 1usize,
				};

				let Some(URI) = UrlOf(&ArgOf(&Parameters, ResourceIndex))
				else {
					return Ok(Value::Null);
				};

				let Ranges = ArgOf(&Parameters, ResourceIndex + 1);

				let DataTransfer = ArgOf(&Parameters, ResourceIndex + 2);

				let Context = ArgOf(&Parameters, ResourceIndex + 3);

				JsonOf(
					run_time
						.Environment
						.ProvidePasteEdits(URI, Ranges, DataTransfer, Context)
						.await,
				)
			})
		},

		"provideSignatureHelp" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Position_ = PositionOf(&ArgOf(&Parameters, 2));

				let Context = ArgOf(&Parameters, 3);

				JsonOf(
					run_time
						.Environment
						.ProvideSignatureHelp(URI, Position_, Context)
						.await,
				)
			})
		},

		"provideDocumentHighlights" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Position_ = PositionOf(&ArgOf(&Parameters, 2));

				JsonOf(
					run_time
						.Environment
						.ProvideDocumentHighlights(URI, Position_)
						.await,
				)
			})
		},

		"provideMultiDocumentHighlights" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Position_ = PositionOf(&ArgOf(&Parameters, 2));

				let OtherDocuments = ArgOf(&Parameters, 3);

				JsonOf(
					run_time
						.Environment
						.ProvideMultiDocumentHighlights(
							URI,
							Position_,
							OtherDocuments,
						)
						.await,
				)
			})
		},

		"provideDocumentLinks" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				JsonOf(run_time.Environment.ProvideDocumentLinks(URI).await)
			})
		},

		"provideDocumentOnDropEdits" => {
			effect!(run_time, {
				let RequestScoped = ArgOf(&Parameters, 1).is_number();

				let ResourceIndex = match RequestScoped {
					true => 2usize,

					false => 1usize,
				};

				let Some(URI) = UrlOf(&ArgOf(&Parameters, ResourceIndex))
				else {
					return Ok(Value::Null);
				};

				let Position_ =
					PositionOf(&ArgOf(&Parameters, ResourceIndex + 1));

				let DataTransfer = ArgOf(&Parameters, ResourceIndex + 2);

				JsonOf(
					run_time
						.Environment
						.ProvideDocumentOnDropEdits(
							URI,
							Position_,
							DataTransfer,
						)
						.await,
				)
			})
		},

		"prepareDocumentPaste" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Ranges = ArgOf(&Parameters, 2);

				let DataTransfer = ArgOf(&Parameters, 3);

				JsonOf(
					run_time
						.Environment
						.PrepareDocumentPaste(URI, Ranges, DataTransfer)
						.await,
				)
			})
		},

		"provideRenameEdits" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Position_ = PositionOf(&ArgOf(&Parameters, 2));

				let NewName =
					ArgOf(&Parameters, 3).as_str().unwrap_or("").to_string();

				JsonOf(
					run_time
						.Environment
						.ProvideRenameEdits(URI, Position_, NewName)
						.await,
				)
			})
		},

		"prepareRename" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Position_ = PositionOf(&ArgOf(&Parameters, 2));

				JsonOf(run_time.Environment.PrepareRename(URI, Position_).await)
			})
		},

		"prepareCallHierarchy" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Position_ = PositionOf(&ArgOf(&Parameters, 2));

				JsonOf(
					run_time
						.Environment
						.PrepareCallHierarchy(URI, Position_)
						.await,
				)
			})
		},

		"prepareTypeHierarchy" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Position_ = PositionOf(&ArgOf(&Parameters, 2));

				JsonOf(
					run_time
						.Environment
						.PrepareTypeHierarchy(URI, Position_)
						.await,
				)
			})
		},

		"provideCallHierarchyIncomingCalls" => {
			effect!(run_time, {
				let Item = HierarchyItemOf(&Parameters);

				JsonOf(
					run_time
						.Environment
						.ProvideCallHierarchyIncomingCalls(Item)
						.await,
				)
			})
		},

		"provideCallHierarchyOutgoingCalls" => {
			effect!(run_time, {
				let Item = HierarchyItemOf(&Parameters);

				JsonOf(
					run_time
						.Environment
						.ProvideCallHierarchyOutgoingCalls(Item)
						.await,
				)
			})
		},

		"provideTypeHierarchySubtypes" => {
			effect!(run_time, {
				let Item = HierarchyItemOf(&Parameters);

				JsonOf(
					run_time
						.Environment
						.ProvideTypeHierarchySubtypes(Item)
						.await,
				)
			})
		},

		"provideTypeHierarchySupertypes" => {
			effect!(run_time, {
				let Item = HierarchyItemOf(&Parameters);

				JsonOf(
					run_time
						.Environment
						.ProvideTypeHierarchySupertypes(Item)
						.await,
				)
			})
		},

		"provideFoldingRanges" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				JsonOf(run_time.Environment.ProvideFoldingRanges(URI).await)
			})
		},

		"provideSelectionRanges" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Positions = Parameters
					.get(2)
					.and_then(Value::as_array)
					.map(|Items| Items.iter().map(PositionOf).collect())
					.unwrap_or_default();

				JsonOf(
					run_time
						.Environment
						.ProvideSelectionRanges(URI, Positions)
						.await,
				)
			})
		},

		"provideSemanticTokensFull" | "provideDocumentSemanticTokens" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let PreviousResultId = PreviousResultIdOf(&Parameters, 2);

				JsonOf(
					run_time
						.Environment
						.ProvideSemanticTokensFullWithPrevious(
							URI,
							PreviousResultId,
						)
						.await,
				)
			})
		},

		"provideInlayHints" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Range = ArgOf(&Parameters, 2);

				JsonOf(run_time.Environment.ProvideInlayHints(URI, Range).await)
			})
		},

		"provideInlineCompletionItems" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Position_ = PositionOf(&ArgOf(&Parameters, 2));

				let Context = ArgOf(&Parameters, 3);

				JsonOf(
					run_time
						.Environment
						.ProvideInlineCompletionItems(URI, Position_, Context)
						.await,
				)
			})
		},

		"provideLinkedEditingRanges" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Position_ = PositionOf(&ArgOf(&Parameters, 2));

				JsonOf(
					run_time
						.Environment
						.ProvideLinkedEditingRanges(URI, Position_)
						.await,
				)
			})
		},

		"provideDocumentColors" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Outcome:Result<Option<Value>, _> =
					run_time.Environment.ProvideDocumentColors(URI).await;

				JsonOf(Outcome)
			})
		},

		"provideColorPresentations" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let ColorInfo = ArgOf(&Parameters, 2);

				JsonOf(
					run_time
						.Environment
						.ProvideColorPresentations(URI, ColorInfo)
						.await,
				)
			})
		},

		"provideTypeDefinition" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Position_ = PositionOf(&ArgOf(&Parameters, 2));

				let Outcome:Result<Option<Value>, _> = ProvideRawValue(
					&run_time.Environment,
					ProviderType::Enum::TypeDefinition,
					&URI,
					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),
						Wire::Position(&Position_),
					],
				)
				.await;

				JsonOf(Outcome)
			})
		},

		"provideImplementation" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Position_ = PositionOf(&ArgOf(&Parameters, 2));

				let Outcome:Result<Option<Value>, _> = ProvideRawValue(
					&run_time.Environment,
					ProviderType::Enum::Implementation,
					&URI,
					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),
						Wire::Position(&Position_),
					],
				)
				.await;

				JsonOf(Outcome)
			})
		},

		"provideDeclaration" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Position_ = PositionOf(&ArgOf(&Parameters, 2));

				let Outcome:Result<Option<Value>, _> = ProvideRawValue(
					&run_time.Environment,
					ProviderType::Enum::Declaration,
					&URI,
					vec![
						json!({ "external": URI.to_string(), "$mid": 1 }),
						Wire::Position(&Position_),
					],
				)
				.await;

				JsonOf(Outcome)
			})
		},

		"provideDocumentRangeSemanticTokens" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Range = ArgOf(&Parameters, 2);

				// MainThread's range wire is `[handle, resource, range, token]`
				// and the compiled extHost range method takes no
				// previousResultId; only a named payload can carry the cached
				// renderer id here.
				let PreviousResultId = match &Parameters {
					Value::Object(_) => PreviousResultIdOf(&Parameters, 2),

					_ => None,
				};

				let Outcome:Result<Option<Value>, _> = run_time
					.Environment
					.ProvideDocumentRangeSemanticTokensWithPrevious(
						URI,
						Range,
						PreviousResultId,
					)
					.await;

				JsonOf(Outcome)
			})
		},

		"provideEvaluatableExpression" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Position_ = PositionOf(&ArgOf(&Parameters, 2));

				let Outcome:Result<Option<Value>, _> = run_time
					.Environment
					.ProvideEvaluatableExpression(URI, Position_)
					.await;

				JsonOf(Outcome)
			})
		},

		"provideInlineValues" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Range = ArgOf(&Parameters, 2);

				let Context = ArgOf(&Parameters, 3);

				let Outcome:Result<Option<Value>, _> = run_time
					.Environment
					.ProvideInlineValues(URI, Range, Context)
					.await;

				JsonOf(Outcome)
			})
		},

		"provideNewSymbolNames" => {
			effect!(run_time, {
				let Some(URI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let Range = ArgOf(&Parameters, 2);

				let TriggerKind = ArgOf(&Parameters, 3);

				let Handle = match &Parameters {
					Value::Array(_) => {
						Parameters.get(0).and_then(Value::as_u64).unwrap_or(0)
							as u32
					},

					Value::Object(_) => {
						Parameters
							.get("handle")
							.and_then(Value::as_u64)
							.unwrap_or(0) as u32
					},

					_ => 0,
				};

				if Handle > 0 {
					if let Ok(Supported) =
						super::MainThread::MainThreadServices::SendSupportsAutomaticNewSymbolNamesTriggerKind(
							&run_time.Environment,

							Handle,
						)
						.await
					{
						run_time
							.Environment
							.ApplicationState
							.Feature
							.MainThread
							.Services
							.NewSymbolNamesTriggerSupport
							.Insert(Handle.to_string(), Supported);
					}
				}

				let Outcome:Result<Option<Value>, _> = run_time
					.Environment
					.ProvideNewSymbolNames(URI, Range, TriggerKind)
					.await;

				JsonOf(Outcome)
			})
		},

		"provideStructuralDiff" => {
			effect!(run_time, {
				let Some(OriginalURI) = UrlOf(&ResourceOf(&Parameters)) else {
					return Ok(Value::Null);
				};

				let OriginalVersion = ArgOf(&Parameters, 2);

				let Some(ModifiedURI) = UrlOf(&ArgOf(&Parameters, 3)) else {
					return Ok(Value::Null);
				};

				let ModifiedVersion = ArgOf(&Parameters, 4);

				let Context = ArgOf(&Parameters, 5);

				let Outcome:Result<Option<Value>, _> = run_time
					.Environment
					.ProvideStructuralDiff(
						OriginalURI,
						OriginalVersion,
						ModifiedURI,
						ModifiedVersion,
						Context,
					)
					.await;

				JsonOf(Outcome)
			})
		},

		_ => None,
	};

	// Bind the wire cancellation token as the provider forward's request id.
	match (Outcome, RequestIdentifier) {
		(Some(Ok(Effect)), Some(Identifier)) => {
			let Wrapped:MappedEffect = Box::new(
				move |run_time:Arc<ApplicationRunTime>| -> std::pin::Pin<
					Box<
						dyn std::future::Future<Output = Result<Value, String>>
							+ Send,
					>,
				> {
					let InnerFuture = Effect(run_time.clone());

					Box::pin(async move {
						run_time
							.Environment
							.WithRequestIdentifier(
								Some(Identifier),
								InnerFuture,
							)
							.await
					})
				},
			);

			Some(Ok(Wrapped))
		},

		(Outcome, _) => Outcome,
	}
}
