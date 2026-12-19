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

pub(super) async fn ProvideCodeLenses(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Common::Enum> {
	ProvideCodeLenses::Fn(Environment, document_uri).await
}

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

pub(super) async fn ProvideDefinition(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Vec<Location::Struct>>, Common::Enum> {
	ProvideDefinition::Fn(Environment, document_uri, position_dto).await
}

pub(super) async fn ProvideDocumentFormattingEdits(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	options_dto:Value,
) -> Result<Option<Vec<TextEdit::Struct>>, Common::Enum> {
	ProvideDocumentFormattingEdits::Fn(Environment, document_uri, options_dto)
		.await
}

pub(super) async fn ProvideDocumentHighlights(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Common::Enum> {
	ProvideDocumentHighlights::Fn(Environment, document_uri, position_dto).await
}

pub(super) async fn ProvideDocumentLinks(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Common::Enum> {
	ProvideDocumentLinks::Fn(Environment, document_uri).await
}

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

pub(super) async fn ProvideHover(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<HoverResult::Struct>, Common::Enum> {
	ProvideHover::Fn(Environment, document_uri, position_dto).await
}

pub(super) async fn ProvideReferences(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	context_dto:Value,
) -> Result<Option<Vec<Location::Struct>>, Common::Enum> {
	ProvideReferences::Fn(Environment, document_uri, position_dto, context_dto)
		.await
}

pub(super) async fn PrepareRename(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Common::Enum> {
	PrepareRename::Fn(Environment, document_uri, position_dto).await
}

pub(super) async fn ProvideRenameEdits(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,

	new_name:String,
) -> Result<Option<Value>, Common::Enum> {
	ProvideRenameEdits::Fn(Environment, document_uri, position_dto, new_name)
		.await
}

pub(super) async fn ProvideDocumentSymbols(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Common::Enum> {
	ProvideDocumentSymbols::Fn(Environment, document_uri).await
}

pub(super) async fn ProvideWorkSpaceSymbols(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	query:String,
) -> Result<Option<Value>, Common::Enum> {
	ProvideWorkSpaceSymbols::Fn(Environment, query).await
}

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

pub(super) async fn ProvideFoldingRanges(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Common::Enum> {
	ProvideFoldingRanges::Fn(Environment, document_uri).await
}

pub(super) async fn ProvideSelectionRanges(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	positions:Vec<Position::Struct>,
) -> Result<Option<Value>, Common::Enum> {
	ProvideSelectionRanges::Fn(Environment, document_uri, positions).await
}

pub(super) async fn ProvideSemanticTokensFull(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,
) -> Result<Option<Value>, Common::Enum> {
	ProvideSemanticTokensFull::Fn(Environment, document_uri).await
}

pub(super) async fn ProvideInlayHints(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	range_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideInlayHints::Fn(Environment, document_uri, range_dto).await
}

pub(super) async fn ProvideTypeHierarchySupertypes(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	item_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideTypeHierarchySupertypes::Fn(Environment, item_dto).await
}

pub(super) async fn ProvideTypeHierarchySubtypes(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	item_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideTypeHierarchySubtypes::Fn(Environment, item_dto).await
}

pub(super) async fn PrepareCallHierarchy(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Common::Enum> {
	PrepareCallHierarchy::Fn(Environment, document_uri, position_dto).await
}

pub(super) async fn PrepareTypeHierarchy(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Common::Enum> {
	PrepareTypeHierarchy::Fn(Environment, document_uri, position_dto).await
}

pub(super) async fn ProvideCallHierarchyIncomingCalls(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	item_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideCallHierarchyIncomingCalls::Fn(Environment, item_dto).await
}

pub(super) async fn ProvideCallHierarchyOutgoingCalls(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	item_dto:Value,
) -> Result<Option<Value>, Common::Enum> {
	ProvideCallHierarchyOutgoingCalls::Fn(Environment, item_dto).await
}

pub(super) async fn ProvideLinkedEditingRanges(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	document_uri:Url,

	position_dto:Position::Struct,
) -> Result<Option<Value>, Common::Enum> {
	ProvideLinkedEditingRanges::Fn(Environment, document_uri, position_dto)
		.await
}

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

pub(super) async fn ProvideFileDecoration(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	resource_uri:Url,
) -> Result<Option<Value>, Common::Enum> {
	ProvideFileDecoration::Fn(Environment, resource_uri).await
}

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
