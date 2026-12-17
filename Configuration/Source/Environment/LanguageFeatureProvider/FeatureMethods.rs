//! # Mountain::Environment::LanguageFeatureProvider::FeatureMethods
//!
//! ## What this is
//!
//! All LSP feature method entry points, one module per operation under
//! `FeatureMethods/` (`InvokeProvider`, `InvokeProviderMethod`,
//! `PrepareCallHierarchy`, `PrepareRename`, `PrepareTypeHierarchy`, and the
//! `Provide*` family: calls, code actions/lenses, completions, definition,
//! formatting, highlights, links, symbols, decorations, folding, hover, inlay
//! hints, inline completions, linked editing, on-type formatting, references,
//! rename, selection ranges, semantic tokens, signature help, hierarchy
//! subtypes/supertypes, workspace symbols); thin delegators keep the trait
//! impl call sites stable.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   method.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Invoke provider registration and dispatch.
pub mod InvokeProvider;

/// Invoke provider method registration and dispatch.
pub mod InvokeProviderMethod;

/// Call hierarchy preparation registration and dispatch.
pub mod PrepareCallHierarchy;

/// Rename preparation registration and dispatch.
pub mod PrepareRename;

/// Type hierarchy preparation registration and dispatch.
pub mod PrepareTypeHierarchy;

/// Call hierarchy incoming calls provider registration and dispatch.
pub mod ProvideCallHierarchyIncomingCalls;

/// Call hierarchy outgoing calls provider registration and dispatch.
pub mod ProvideCallHierarchyOutgoingCalls;

/// Code actions provider registration and dispatch.
pub mod ProvideCodeActions;

/// Code lenses provider registration and dispatch.
pub mod ProvideCodeLenses;

/// Completions provider registration and dispatch.
pub mod ProvideCompletions;

/// Go-to-definition provider registration and dispatch.
pub mod ProvideDefinition;

/// Document formatting edits provider registration and dispatch.
pub mod ProvideDocumentFormattingEdits;

/// Document highlights provider registration and dispatch.
pub mod ProvideDocumentHighlights;

/// Document links provider registration and dispatch.
pub mod ProvideDocumentLinks;

/// Document range formatting edits provider registration and dispatch.
pub mod ProvideDocumentRangeFormattingEdits;

/// Document symbols provider registration and dispatch.
pub mod ProvideDocumentSymbols;

/// File decoration provider registration and dispatch.
pub mod ProvideFileDecoration;

/// Folding ranges provider registration and dispatch.
pub mod ProvideFoldingRanges;

/// Hover provider registration and dispatch.
pub mod ProvideHover;

/// Inlay hints provider registration and dispatch.
pub mod ProvideInlayHints;

/// Inline completion items provider registration and dispatch.
pub mod ProvideInlineCompletionItems;

/// Linked editing ranges provider registration and dispatch.
pub mod ProvideLinkedEditingRanges;

/// On-type formatting edits provider registration and dispatch.
pub mod ProvideOnTypeFormattingEdits;

/// References provider registration and dispatch.
pub mod ProvideReferences;

/// Rename edits provider registration and dispatch.
pub mod ProvideRenameEdits;

/// Selection ranges provider registration and dispatch.
pub mod ProvideSelectionRanges;

/// Semantic tokens full provider registration and dispatch.
pub mod ProvideSemanticTokensFull;

/// Signature help provider registration and dispatch.
pub mod ProvideSignatureHelp;

/// Type hierarchy subtypes provider registration and dispatch.
pub mod ProvideTypeHierarchySubtypes;

/// Type hierarchy supertypes provider registration and dispatch.
pub mod ProvideTypeHierarchySupertypes;

/// Workspace symbols provider registration and dispatch.
pub mod ProvideWorkSpaceSymbols;

use CommonLibrary::{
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

pub(super) async fn ProvideCodeActions(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_or_selection_dto:Value,

	context_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideCodeActions::Fn(
		environment,
		document_uri,
		range_or_selection_dto,
		context_dto,
	)
	.await
}

pub(super) async fn ProvideCodeLenses(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Common::Enum> {
	ProvideCodeLenses::Fn(environment, document_uri).await
}

pub(super) async fn ProvideCompletions(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	context_dto:CompletionContext::Struct,

	cancellation_token_value:Option<Value>,
) -> Result<Option<CompletionList::Struct>, Common::Enum> {
	ProvideCompletions::Fn(
		environment,
		document_uri,
		position_dto,
		context_dto,
		cancellation_token_value,
	)
	.await
}

pub(super) async fn ProvideDefinition(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Vec<Location::Struct>>, Common::Enum> {
	ProvideDefinition::Fn(environment, document_uri, position_dto).await
}

pub(super) async fn ProvideDocumentFormattingEdits(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	options_dto:Value,
) -> Result<Option<Vec<TextEdit::Struct>>, Common::Enum> {
	ProvideDocumentFormattingEdits::Fn(environment, document_uri, options_dto)
		.await
}

pub(super) async fn ProvideDocumentHighlights(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Common::Enum> {
	ProvideDocumentHighlights::Fn(environment, document_uri, position_dto).await
}

pub(super) async fn ProvideDocumentLinks(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Common::Enum> {
	ProvideDocumentLinks::Fn(environment, document_uri).await
}

pub(super) async fn ProvideDocumentRangeFormattingEdits(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_dto:Value,

	options_dto:Value,
) -> Result<Option<Vec<TextEdit::Struct>>, Common::Enum> {
	ProvideDocumentRangeFormattingEdits::Fn(
		environment,
		document_uri,
		range_dto,
		options_dto,
	)
	.await
}

pub(super) async fn ProvideHover(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<HoverResult::Struct>, Common::Enum> {
	ProvideHover::Fn(environment, document_uri, position_dto).await
}

pub(super) async fn ProvideReferences(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	context_dto:Value,
) -> Result<Option<Vec<Location::Struct>>, Common::Enum> {
	ProvideReferences::Fn(environment, document_uri, position_dto, context_dto)
		.await
}

pub(super) async fn PrepareRename(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Common::Enum> {
	PrepareRename::Fn(environment, document_uri, position_dto).await
}

pub(super) async fn ProvideRenameEdits(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	new_name:String,
) -> Result<Option<Value>, Common::Enum> {
	ProvideRenameEdits::Fn(environment, document_uri, position_dto, new_name)
		.await
}

pub(super) async fn ProvideDocumentSymbols(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Common::Enum> {
	ProvideDocumentSymbols::Fn(environment, document_uri).await
}

pub(super) async fn ProvideWorkSpaceSymbols(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	query:String,
) -> Result<Option<Value>, Common::Enum> {
	ProvideWorkSpaceSymbols::Fn(environment, query).await
}

pub(super) async fn ProvideSignatureHelp(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	context_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideSignatureHelp::Fn(
		environment,
		document_uri,
		position_dto,
		context_dto,
	)
	.await
}

pub(super) async fn ProvideFoldingRanges(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Common::Enum> {
	ProvideFoldingRanges::Fn(environment, document_uri).await
}

pub(super) async fn ProvideSelectionRanges(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	positions:Vec<Position::Struct>,
) -> Result<Option<Value>, Common::Enum> {
	ProvideSelectionRanges::Fn(environment, document_uri, positions).await
}

pub(super) async fn ProvideSemanticTokensFull(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Common::Enum> {
	ProvideSemanticTokensFull::Fn(environment, document_uri).await
}

pub(super) async fn ProvideInlayHints(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideInlayHints::Fn(environment, document_uri, range_dto).await
}

pub(super) async fn ProvideTypeHierarchySupertypes(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	item_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideTypeHierarchySupertypes::Fn(environment, item_dto).await
}

pub(super) async fn ProvideTypeHierarchySubtypes(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	item_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideTypeHierarchySubtypes::Fn(environment, item_dto).await
}

pub(super) async fn PrepareCallHierarchy(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Common::Enum> {
	PrepareCallHierarchy::Fn(environment, document_uri, position_dto).await
}

pub(super) async fn PrepareTypeHierarchy(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Common::Enum> {
	PrepareTypeHierarchy::Fn(environment, document_uri, position_dto).await
}

pub(super) async fn ProvideCallHierarchyIncomingCalls(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	item_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideCallHierarchyIncomingCalls::Fn(environment, item_dto).await
}

pub(super) async fn ProvideCallHierarchyOutgoingCalls(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	item_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideCallHierarchyOutgoingCalls::Fn(environment, item_dto).await
}

pub(super) async fn ProvideLinkedEditingRanges(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Common::Enum> {
	ProvideLinkedEditingRanges::Fn(environment, document_uri, position_dto)
		.await
}

pub(super) async fn ProvideOnTypeFormattingEdits(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	character:String,

	options_dto:Value,
) -> Result<Option<Vec<TextEdit::Struct>>, Common::Enum> {
	ProvideOnTypeFormattingEdits::Fn(
		environment,
		document_uri,
		position_dto,
		character,
		options_dto,
	)
	.await
}

pub(super) async fn ProvideFileDecoration(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	resource_uri:Url,
) -> Result<Option<Value>, Common::Enum> {
	ProvideFileDecoration::Fn(environment, resource_uri).await
}

pub(super) async fn ProvideInlineCompletionItems(
	environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	context_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideInlineCompletionItems::Fn(
		environment,
		document_uri,
		position_dto,
		context_dto,
	)
	.await
}
