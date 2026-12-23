//! # LibraryMountain::Environment::LanguageFeatureProvider::FeatureMethods: feature method dispatch
//!
//! ## Contract
//!
//! - `ProvideCodeActions(<Environment>, <URI>, <Range>, <Context>) ->
//!   Result<Option<Value>, Error_Common::Enum>` and its sibling
//!   `Provide*`/`Prepare*` delegators: forward to the same-named child module's
//!   `Fn` and return its result unchanged.
//! - `ProvideNewSymbolNames` and `ProvideStructuralDiff` delegate the two
//!   provider kinds the `Registry::Trait` contract does not declare.
//! - `Resolve` owns the two-phase `$resolve*`/`$release*` callbacks and the
//!   inline-completion `$handleInlineCompletion*`/`$freeInlineCompletionsList`
//!   notifications; the resolve-capable `Provide*` modules call
//!   `Resolve::RecordAndAnnotate` so the reply carries `_providerHandle` and
//!   its cache id is recorded in `Lifecycle`.
//! - `NextRequestIdentifier() -> u64` returns the next monotonic numeric
//!   request identifier for the drop/paste edit provider calls, so the extHost
//!   can echo it in `$resolveDocumentOnDropFileData` / `$resolvePasteFileData`.
//! - Every child that sends a `Position::Struct` or range to the sidecar MUST
//!   convert it through `Wire`: positions become the one-based `{lineNumber,
//!   column}` extHost wire shape and ranges become the flat one-based
//!   `{startLineNumber, startColumn, endLineNumber, endColumn}` shape
//!   (mechanism: `Wire::Position`, `Wire::Range`).
//! - `MUST` propagate child errors as `Error_Common::Enum`.
//!
//! ## Limits
//!
//! - The child modules own each operation; the delegators add no validation,
//!   fallback or error mapping.
//!
//! Cohesive mechanism: the delegators forward the Registry::Trait surface (plus
//! the two auxiliary provider kinds) to one child module per operation.

/// Invokes a registered language provider over reverse-RPC.
pub mod InvokeProvider;

/// One provider request: lookup, invoke and null check.
pub mod Forward;

/// Invokes a registered language provider with an explicit method name.
pub mod InvokeProviderMethod;

/// Forwards two-phase resolve/release callbacks and inline-completion
/// lifecycle notifications by provider handle.
pub mod Resolve;

/// Resolves a hierarchy item's provider and forwards `[handle, sessionId,
/// itemId]`.
pub mod Hierarchy;

/// Converts zero-based DTO positions and ranges to the one-based extHost wire
/// shapes.
pub mod Wire;

/// Prepares a call hierarchy root at a document position.
pub mod PrepareCallHierarchy;

/// Prepares a document paste operation for a set of ranges.
pub mod PrepareDocumentPaste;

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

/// Provides color presentations for a color in a document.
pub mod ProvideColorPresentations;

/// Computes completion items at a position.
pub mod ProvideCompletions;

/// Provides declaration locations at a position.
pub mod ProvideDeclaration;

/// Resolves definition locations at a position.
pub mod ProvideDefinition;

/// Provides color information for a document.
pub mod ProvideDocumentColors;

/// Computes whole-document formatting edits.
pub mod ProvideDocumentFormattingEdits;

/// Computes document highlights at a position.
pub mod ProvideDocumentHighlights;

/// Computes document links for a document.
pub mod ProvideDocumentLinks;

/// Provides document drop edits for a drag-and-drop operation.
pub mod ProvideDocumentOnDropEdits;

/// Computes range formatting edits.
pub mod ProvideDocumentRangeFormattingEdits;

/// Provides range semantic tokens for a document.
pub mod ProvideDocumentRangeSemanticTokens;

/// Provides multi-range formatting edits.
pub mod ProvideDocumentRangesFormattingEdits;

/// Lists document symbols (outline).
pub mod ProvideDocumentSymbols;

/// Provides the evaluatable expression at a position.
pub mod ProvideEvaluatableExpression;

/// Computes file decoration for a resource URI.
pub mod ProvideFileDecoration;

/// Computes folding ranges for a document.
pub mod ProvideFoldingRanges;

/// Computes hover information at a position.
pub mod ProvideHover;

/// Provides implementation locations at a position.
pub mod ProvideImplementation;

/// Computes inlay hints for a range.
pub mod ProvideInlayHints;

/// Computes inline completion items at a position.
pub mod ProvideInlineCompletionItems;

/// Provides inline values for a viewport range.
pub mod ProvideInlineValues;

/// Computes linked editing ranges at a position.
pub mod ProvideLinkedEditingRanges;

/// Provides multi-document highlights at a position.
pub mod ProvideMultiDocumentHighlights;

/// Provides new symbol names for a range.
pub mod ProvideNewSymbolNames;

/// Computes on-type formatting edits.
pub mod ProvideOnTypeFormattingEdits;

/// Provides document paste edits for a set of ranges.
pub mod ProvidePasteEdits;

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

/// Provides a structural diff between two documents.
pub mod ProvideStructuralDiff;

/// Provides type-definition locations at a position.
pub mod ProvideTypeDefinition;

/// Lists subtypes for a type hierarchy item.
pub mod ProvideTypeHierarchySubtypes;

/// Lists supertypes for a type hierarchy item.
pub mod ProvideTypeHierarchySupertypes;

/// Searches workspace symbols by query.
pub mod ProvideWorkSpaceSymbols;

use std::sync::atomic::{AtomicU64, Ordering};

use Common::{
	Error::Common as Error_Common,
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

/// Monotonic counter behind `NextRequestIdentifier`.
static RequestIdentifierCounter:AtomicU64 = AtomicU64::new(1);

/// Returns the next numeric extHost request identifier for drop/paste edit
/// provider calls.
pub(crate) fn NextRequestIdentifier() -> u64 {
	RequestIdentifierCounter.fetch_add(1, Ordering::Relaxed)
}

/// Computes code actions for a range or selection.
pub(super) async fn ProvideCodeActions(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_or_selection_dto:Value,

	context_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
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
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideCodeLenses::Fn(Environment, document_uri).await
}

/// Computes completion items at a position.
pub(super) async fn ProvideCompletions(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	context_dto:CompletionContext::Struct,

	cancellation_token_value:Option<Value>,
) -> Result<Option<CompletionList::Struct>, Error_Common::Enum> {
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
) -> Result<Option<Vec<Location::Struct>>, Error_Common::Enum> {
	ProvideDefinition::Fn(Environment, document_uri, position_dto).await
}

/// Provides type-definition locations at a position.
pub(super) async fn ProvideTypeDefinition(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Vec<Location::Struct>>, Error_Common::Enum> {
	ProvideTypeDefinition::Fn(Environment, document_uri, position_dto).await
}

/// Provides implementation locations at a position.
pub(super) async fn ProvideImplementation(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Vec<Location::Struct>>, Error_Common::Enum> {
	ProvideImplementation::Fn(Environment, document_uri, position_dto).await
}

/// Provides declaration locations at a position.
pub(super) async fn ProvideDeclaration(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Vec<Location::Struct>>, Error_Common::Enum> {
	ProvideDeclaration::Fn(Environment, document_uri, position_dto).await
}

/// Computes whole-document formatting edits.
pub(super) async fn ProvideDocumentFormattingEdits(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	options_dto:Value,
) -> Result<Option<Vec<TextEdit::Struct>>, Error_Common::Enum> {
	ProvideDocumentFormattingEdits::Fn(Environment, document_uri, options_dto)
		.await
}

/// Computes document highlights at a position.
pub(super) async fn ProvideDocumentHighlights(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideDocumentHighlights::Fn(Environment, document_uri, position_dto).await
}

/// Computes document links for a document.
pub(super) async fn ProvideDocumentLinks(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideDocumentLinks::Fn(Environment, document_uri).await
}

/// Provides color information for a document.
pub(super) async fn ProvideDocumentColors(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideDocumentColors::Fn(Environment, document_uri).await
}

/// Computes range formatting edits.
pub(super) async fn ProvideDocumentRangeFormattingEdits(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_dto:Value,

	options_dto:Value,
) -> Result<Option<Vec<TextEdit::Struct>>, Error_Common::Enum> {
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
) -> Result<Option<HoverResult::Struct>, Error_Common::Enum> {
	ProvideHover::Fn(Environment, document_uri, position_dto).await
}

/// Finds reference locations for a position.
pub(super) async fn ProvideReferences(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	context_dto:Value,
) -> Result<Option<Vec<Location::Struct>>, Error_Common::Enum> {
	ProvideReferences::Fn(Environment, document_uri, position_dto, context_dto)
		.await
}

/// Prepares a rename at a document position.
pub(super) async fn PrepareRename(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Error_Common::Enum> {
	PrepareRename::Fn(Environment, document_uri, position_dto).await
}

/// Computes workspace edits for renaming a symbol.
pub(super) async fn ProvideRenameEdits(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	new_name:String,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideRenameEdits::Fn(Environment, document_uri, position_dto, new_name)
		.await
}

/// Lists document symbols (outline).
pub(super) async fn ProvideDocumentSymbols(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideDocumentSymbols::Fn(Environment, document_uri).await
}

/// Searches workspace symbols by query.
pub(super) async fn ProvideWorkSpaceSymbols(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	query:String,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideWorkSpaceSymbols::Fn(Environment, query).await
}

/// Computes signature help at a position.
pub(super) async fn ProvideSignatureHelp(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	context_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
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
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideFoldingRanges::Fn(Environment, document_uri).await
}

/// Computes selection ranges for positions.
pub(super) async fn ProvideSelectionRanges(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	positions:Vec<Position::Struct>,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideSelectionRanges::Fn(Environment, document_uri, positions).await
}

/// Computes full-document semantic tokens.
pub(super) async fn ProvideSemanticTokensFull(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	previous_result_id:Option<String>,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideSemanticTokensFull::Fn(Environment, document_uri, previous_result_id)
		.await
}

/// Provides range semantic tokens for a document.
pub(super) async fn ProvideDocumentRangeSemanticTokens(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_dto:Value,

	previous_result_id:Option<String>,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideDocumentRangeSemanticTokens::Fn(
		Environment,
		document_uri,
		range_dto,
		previous_result_id,
	)
	.await
}

/// Provides the evaluatable expression at a position.
pub(super) async fn ProvideEvaluatableExpression(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideEvaluatableExpression::Fn(Environment, document_uri, position_dto)
		.await
}

/// Provides inline values for a viewport range.
pub(super) async fn ProvideInlineValues(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_dto:Value,

	context_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideInlineValues::Fn(Environment, document_uri, range_dto, context_dto)
		.await
}

/// Computes inlay hints for a range.
pub(super) async fn ProvideInlayHints(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideInlayHints::Fn(Environment, document_uri, range_dto).await
}

/// Lists supertypes for a type hierarchy item.
pub(super) async fn ProvideTypeHierarchySupertypes(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	item_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideTypeHierarchySupertypes::Fn(Environment, item_dto).await
}

/// Lists subtypes for a type hierarchy item.
pub(super) async fn ProvideTypeHierarchySubtypes(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	item_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideTypeHierarchySubtypes::Fn(Environment, item_dto).await
}

/// Prepares a call hierarchy root at a document position.
pub(super) async fn PrepareCallHierarchy(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Error_Common::Enum> {
	PrepareCallHierarchy::Fn(Environment, document_uri, position_dto).await
}

/// Prepares a type hierarchy root at a document position.
pub(super) async fn PrepareTypeHierarchy(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Error_Common::Enum> {
	PrepareTypeHierarchy::Fn(Environment, document_uri, position_dto).await
}

/// Lists incoming calls for a call hierarchy item.
pub(super) async fn ProvideCallHierarchyIncomingCalls(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	item_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideCallHierarchyIncomingCalls::Fn(Environment, item_dto).await
}

/// Lists outgoing calls for a call hierarchy item.
pub(super) async fn ProvideCallHierarchyOutgoingCalls(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	item_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideCallHierarchyOutgoingCalls::Fn(Environment, item_dto).await
}

/// Computes linked editing ranges at a position.
pub(super) async fn ProvideLinkedEditingRanges(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Error_Common::Enum> {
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
) -> Result<Option<Vec<TextEdit::Struct>>, Error_Common::Enum> {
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
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideFileDecoration::Fn(Environment, resource_uri).await
}

/// Computes inline completion items at a position.
pub(super) async fn ProvideInlineCompletionItems(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	context_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideInlineCompletionItems::Fn(
		Environment,
		document_uri,
		position_dto,
		context_dto,
	)
	.await
}

/// Provides new symbol names for a range.
pub(super) async fn ProvideNewSymbolNames(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_dto:Value,

	trigger_kind_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideNewSymbolNames::Fn(
		Environment,
		document_uri,
		range_dto,
		trigger_kind_dto,
	)
	.await
}

/// Provides a structural diff between two documents.
pub(super) async fn ProvideStructuralDiff(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	original_uri:Url,

	original_version_dto:Value,

	modified_uri:Url,

	modified_version_dto:Value,

	context_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideStructuralDiff::Fn(
		Environment,
		original_uri,
		original_version_dto,
		modified_uri,
		modified_version_dto,
		context_dto,
	)
	.await
}

/// Provides multi-range formatting edits.
pub(super) async fn ProvideDocumentRangesFormattingEdits(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	ranges_dto:Value,

	options_dto:Value,
) -> Result<Option<Vec<TextEdit::Struct>>, Error_Common::Enum> {
	ProvideDocumentRangesFormattingEdits::Fn(
		Environment,
		document_uri,
		ranges_dto,
		options_dto,
	)
	.await
}

/// Provides color presentations for a color in a document.
pub(super) async fn ProvideColorPresentations(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	color_info_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideColorPresentations::Fn(Environment, document_uri, color_info_dto)
		.await
}

/// Provides multi-document highlights at a position.
pub(super) async fn ProvideMultiDocumentHighlights(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	other_documents_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideMultiDocumentHighlights::Fn(
		Environment,
		document_uri,
		position_dto,
		other_documents_dto,
	)
	.await
}

/// Provides document drop edits.
pub(super) async fn ProvideDocumentOnDropEdits(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	data_transfer_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvideDocumentOnDropEdits::Fn(
		Environment,
		document_uri,
		position_dto,
		data_transfer_dto,
	)
	.await
}

/// Prepares a document paste operation.
pub(super) async fn PrepareDocumentPaste(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	ranges_dto:Value,

	data_transfer_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	PrepareDocumentPaste::Fn(
		Environment,
		document_uri,
		ranges_dto,
		data_transfer_dto,
	)
	.await
}

/// Provides document paste edits.
pub(super) async fn ProvidePasteEdits(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	ranges_dto:Value,

	data_transfer_dto:Value,

	context_dto:Value,
) -> Result<Option<Value>, Error_Common::Enum> {
	ProvidePasteEdits::Fn(
		Environment,
		document_uri,
		ranges_dto,
		data_transfer_dto,
		context_dto,
	)
	.await
}
