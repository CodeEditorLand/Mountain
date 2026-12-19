//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods: feature method dispatch
//!
//! ## Contract
//!
//! - `ProvideCodeActions(<Environment>, <URI>, <Range>, <Context>) ->
//!   Result<Option<Value>, Common::Enum>` and its sibling `Provide*`/`Prepare*`
//!   delegators: forward to the same-named child module's `Fn` and return its
//!   result unchanged.
//! - `MUST` propagate child errors as `Common::Enum`.
//!
//! ## Limits
//!
//! - The child modules own each operation; the delegators add no validation,
//!   fallback or error mapping.
//!
//! Cohesive mechanism: the delegators forward the Registry::Trait surface to
//! one child module per operation.

/// Invokes a registered language provider over reverse-RPC.
pub mod InvokeProvider;

/// Invokes a registered language provider with an explicit method name.
pub mod InvokeProviderMethod;

/// Prepares a call hierarchy root at a document position.
pub mod PrepareCallHierarchy;

/// Prepares a rename at a document position.
pub mod PrepareRename;

/// Prepares a type hierarchy root at a document position.
pub mod PrepareTypeHierarchy;

/// Lists incoming calls for a call hierarchy item.
pub mod ProvideCallHierarchyIncomingCalls;

/// Lists outgoing calls for a call hierarchy item.
pub mod ProvideCallHierarchyOutgoingCalls;

/// Computes code actions for a range or selection.
pub mod ProvideCodeActions;

/// Computes code lenses for a document.
pub mod ProvideCodeLenses;

/// Computes completion items at a position.
pub mod ProvideCompletions;

/// Resolves definition locations at a position.
pub mod ProvideDefinition;

/// Computes whole-document formatting edits.
pub mod ProvideDocumentFormattingEdits;

/// Computes document highlights at a position.
pub mod ProvideDocumentHighlights;

/// Computes document links for a document.
pub mod ProvideDocumentLinks;

/// Computes range formatting edits.
pub mod ProvideDocumentRangeFormattingEdits;

/// Lists document symbols (outline).
pub mod ProvideDocumentSymbols;

/// Computes file decoration for a resource URI.
pub mod ProvideFileDecoration;

/// Computes folding ranges for a document.
pub mod ProvideFoldingRanges;

/// Computes hover information at a position.
pub mod ProvideHover;

/// Computes inlay hints for a range.
pub mod ProvideInlayHints;

/// Computes inline completion items at a position.
pub mod ProvideInlineCompletionItems;

/// Computes linked editing ranges at a position.
pub mod ProvideLinkedEditingRanges;

/// Computes on-type formatting edits.
pub mod ProvideOnTypeFormattingEdits;

/// Finds reference locations for a position.
pub mod ProvideReferences;

/// Computes workspace edits for renaming a symbol.
pub mod ProvideRenameEdits;

/// Computes selection ranges for positions.
pub mod ProvideSelectionRanges;

/// Computes full-document semantic tokens.
pub mod ProvideSemanticTokensFull;

/// Computes signature help at a position.
pub mod ProvideSignatureHelp;

/// Lists subtypes for a type hierarchy item.
pub mod ProvideTypeHierarchySubtypes;

/// Lists supertypes for a type hierarchy item.
pub mod ProvideTypeHierarchySupertypes;

/// Searches workspace symbols by query.
pub mod ProvideWorkSpaceSymbols;

use Common::{
	Error::Common,
	LanguageFeature::DTO::{
		CompletionContext,
		CompletionList,
		HoverResult,
		Location,
		Position,
		TextEdit,
	},
};
use serde_json::Value;
use url::Url;

/// Computes code actions for a range or selection.
pub(super) async fn ProvideCodeActions(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_or_selection_dto:Value,

	context_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideCodeActions::Fn(
		Environment,
		document_uri,
		range_or_selection_dto,
		context_dto,
	)
	.await
}

/// Computes code lenses for a document.
pub(super) async fn ProvideCodeLenses(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Common::Enum> {
	ProvideCodeLenses::Fn(Environment, document_uri).await
}

/// Computes completion items at a position.
pub(super) async fn ProvideCompletions(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	context_dto:CompletionContext::Struct,

	cancellation_token_value:Option<Value>,
) -> Result<Option<CompletionList::Struct>, Common::Enum> {
	ProvideCompletions::Fn(
		Environment,
		document_uri,
		position_dto,
		context_dto,
		cancellation_token_value,
	)
	.await
}

/// Resolves definition locations at a position.
pub(super) async fn ProvideDefinition(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Vec<Location::Struct>>, Common::Enum> {
	ProvideDefinition::Fn(Environment, document_uri, position_dto).await
}

/// Computes whole-document formatting edits.
pub(super) async fn ProvideDocumentFormattingEdits(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	options_dto:Value,
) -> Result<Option<Vec<TextEdit::Struct>>, Common::Enum> {
	ProvideDocumentFormattingEdits::Fn(Environment, document_uri, options_dto)
		.await
}

/// Computes document highlights at a position.
pub(super) async fn ProvideDocumentHighlights(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Common::Enum> {
	ProvideDocumentHighlights::Fn(Environment, document_uri, position_dto).await
}

/// Computes document links for a document.
pub(super) async fn ProvideDocumentLinks(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Common::Enum> {
	ProvideDocumentLinks::Fn(Environment, document_uri).await
}

/// Computes range formatting edits.
pub(super) async fn ProvideDocumentRangeFormattingEdits(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_dto:Value,

	options_dto:Value,
) -> Result<Option<Vec<TextEdit::Struct>>, Common::Enum> {
	ProvideDocumentRangeFormattingEdits::Fn(
		Environment,
		document_uri,
		range_dto,
		options_dto,
	)
	.await
}

/// Computes hover information at a position.
pub(super) async fn ProvideHover(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<HoverResult::Struct>, Common::Enum> {
	ProvideHover::Fn(Environment, document_uri, position_dto).await
}

/// Finds reference locations for a position.
pub(super) async fn ProvideReferences(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	context_dto:Value,
) -> Result<Option<Vec<Location::Struct>>, Common::Enum> {
	ProvideReferences::Fn(Environment, document_uri, position_dto, context_dto)
		.await
}

/// Prepares a rename at a document position.
pub(super) async fn PrepareRename(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Common::Enum> {
	PrepareRename::Fn(Environment, document_uri, position_dto).await
}

/// Computes workspace edits for renaming a symbol.
pub(super) async fn ProvideRenameEdits(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	new_name:String,
) -> Result<Option<Value>, Common::Enum> {
	ProvideRenameEdits::Fn(Environment, document_uri, position_dto, new_name)
		.await
}

/// Lists document symbols (outline).
pub(super) async fn ProvideDocumentSymbols(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Common::Enum> {
	ProvideDocumentSymbols::Fn(Environment, document_uri).await
}

/// Searches workspace symbols by query.
pub(super) async fn ProvideWorkSpaceSymbols(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	query:String,
) -> Result<Option<Value>, Common::Enum> {
	ProvideWorkSpaceSymbols::Fn(Environment, query).await
}

/// Computes signature help at a position.
pub(super) async fn ProvideSignatureHelp(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	context_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideSignatureHelp::Fn(
		Environment,
		document_uri,
		position_dto,
		context_dto,
	)
	.await
}

/// Computes folding ranges for a document.
pub(super) async fn ProvideFoldingRanges(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Common::Enum> {
	ProvideFoldingRanges::Fn(Environment, document_uri).await
}

/// Computes selection ranges for positions.
pub(super) async fn ProvideSelectionRanges(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	positions:Vec<Position::Struct>,
) -> Result<Option<Value>, Common::Enum> {
	ProvideSelectionRanges::Fn(Environment, document_uri, positions).await
}

/// Computes full-document semantic tokens.
pub(super) async fn ProvideSemanticTokensFull(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Common::Enum> {
	ProvideSemanticTokensFull::Fn(Environment, document_uri).await
}

/// Computes inlay hints for a range.
pub(super) async fn ProvideInlayHints(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideInlayHints::Fn(Environment, document_uri, range_dto).await
}

/// Lists supertypes for a type hierarchy item.
pub(super) async fn ProvideTypeHierarchySupertypes(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	item_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideTypeHierarchySupertypes::Fn(Environment, item_dto).await
}

/// Lists subtypes for a type hierarchy item.
pub(super) async fn ProvideTypeHierarchySubtypes(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	item_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideTypeHierarchySubtypes::Fn(Environment, item_dto).await
}

/// Prepares a call hierarchy root at a document position.
pub(super) async fn PrepareCallHierarchy(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Common::Enum> {
	PrepareCallHierarchy::Fn(Environment, document_uri, position_dto).await
}

/// Prepares a type hierarchy root at a document position.
pub(super) async fn PrepareTypeHierarchy(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Common::Enum> {
	PrepareTypeHierarchy::Fn(Environment, document_uri, position_dto).await
}

/// Lists incoming calls for a call hierarchy item.
pub(super) async fn ProvideCallHierarchyIncomingCalls(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	item_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideCallHierarchyIncomingCalls::Fn(Environment, item_dto).await
}

/// Lists outgoing calls for a call hierarchy item.
pub(super) async fn ProvideCallHierarchyOutgoingCalls(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	item_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideCallHierarchyOutgoingCalls::Fn(Environment, item_dto).await
}

/// Computes linked editing ranges at a position.
pub(super) async fn ProvideLinkedEditingRanges(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Common::Enum> {
	ProvideLinkedEditingRanges::Fn(Environment, document_uri, position_dto)
		.await
}

/// Computes on-type formatting edits.
pub(super) async fn ProvideOnTypeFormattingEdits(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	character:String,

	options_dto:Value,
) -> Result<Option<Vec<TextEdit::Struct>>, Common::Enum> {
	ProvideOnTypeFormattingEdits::Fn(
		Environment,
		document_uri,
		position_dto,
		character,
		options_dto,
	)
	.await
}

/// Computes file decoration for a resource URI.
pub(super) async fn ProvideFileDecoration(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	resource_uri:Url,
) -> Result<Option<Value>, Common::Enum> {
	ProvideFileDecoration::Fn(Environment, resource_uri).await
}

/// Computes inline completion items at a position.
pub(super) async fn ProvideInlineCompletionItems(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	context_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideInlineCompletionItems::Fn(
		Environment,
		document_uri,
		position_dto,
		context_dto,
	)
	.await
}
