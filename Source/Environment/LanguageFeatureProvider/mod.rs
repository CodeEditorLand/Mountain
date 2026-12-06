//! # LanguageFeatureProvider (Environment)
//!
//! Provides language feature intelligence through extension-hosted LSP
//! providers. Manages provider registration, lookup, and invocation for hover,
//! completion, definition, references, formatting, code actions, and more.
//!
//! ## Implementation Strategy
//!
//! The trait implementation is split across multiple helper modules:
//! - `Registration`: RegisterProvider, UnregisterProvider
//! - `ProviderLookup`: GetMatchingProvider (private helper)
//! - `FeatureMethods`: All LSP feature methods (Hover, Completion, etc.)
//!
//! The single `impl LanguageFeatureProviderRegistry for MountainEnvironment`
//! block in this file delegates to those helper functions. This satisfies
//! Rust's orphan rules while keeping code organized and atomic.

use CommonLibrary::{
	Error::Common,
	LanguageFeature::{
		DTO::{
			CompletionContext,
			CompletionList,
			HoverResult,
			Location,
			Position,
			ProviderType::Enum,
			TextEdit,
		},
		Registry,
	},
};
use async_trait::async_trait;
use serde_json::Value;
use url::Url;

use crate::Environment::MountainEnvironment::MountainEnvironment;

// Private helper modules (not re-exported)
mod Registration;

mod ProviderLookup;

mod FeatureMethods;

#[async_trait]
impl Registry::Trait for MountainEnvironment {
	async fn RegisterProvider(
		&self,

		SideCarIdentifier:String,

		ProviderType:Enum,

		SelectorDTO:Value,

		ExtensionIdentifierDTO:Value,

		OptionsDTO:Option<Value>,
	) -> Result<u32, Common::Enum> {
		Registration::register_provider(
			self,
			SideCarIdentifier,
			ProviderType,
			SelectorDTO,
			ExtensionIdentifierDTO,
			OptionsDTO,
		)
		.await
	}

	async fn UnregisterProvider(&self, Handle:u32) -> Result<(), Common::Enum> {
		Registration::unregister_provider(self, Handle).await
	}

	async fn ProvideCodeActions(
		&self,

		DocumentURI:Url,

		RangeOrSelectionDTO:Value,

		ContextDTO:Value,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_code_actions(
			self,
			DocumentURI,
			RangeOrSelectionDTO,
			ContextDTO,
		)
		.await
	}

	async fn ProvideCodeLenses(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_code_lenses(self, DocumentURI).await
	}

	async fn ProvideCompletions(
		&self,

		DocumentURI:Url,

		Position::Struct:Position::Struct,

		ContextDTO:CompletionContext::Struct,

		CancellationTokenValue:Option<Value>,
	) -> Result<Option<CompletionList::Struct>, Common::Enum> {
		FeatureMethods::provide_completions(
			self,
			DocumentURI,
			Position::Struct,
			ContextDTO,
			CancellationTokenValue,
		)
		.await
	}

	async fn ProvideDefinition(
		&self,

		DocumentURI:Url,

		Position::Struct:Position::Struct,
	) -> Result<Option<Vec<Location::Struct>>, Common::Enum> {
		FeatureMethods::provide_definition(self, DocumentURI, Position::Struct)
			.await
	}

	async fn ProvideDocumentFormattingEdits(
		&self,

		DocumentURI:Url,

		OptionsDTO:Value,
	) -> Result<Option<Vec<TextEdit::Struct>>, Common::Enum> {
		FeatureMethods::provide_document_formatting_edits(
			self,
			DocumentURI,
			OptionsDTO,
		)
		.await
	}

	async fn ProvideDocumentHighlights(
		&self,

		DocumentURI:Url,

		Position::Struct:Position::Struct,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_document_highlights(
			self,
			DocumentURI,
			Position::Struct,
		)
		.await
	}

	async fn ProvideDocumentLinks(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_document_links(self, DocumentURI).await
	}

	async fn ProvideDocumentRangeFormattingEdits(
		&self,

		DocumentURI:Url,

		Range::Struct:Value,

		OptionsDTO:Value,
	) -> Result<Option<Vec<TextEdit::Struct>>, Common::Enum> {
		FeatureMethods::provide_document_range_formatting_edits(
			self,
			DocumentURI,
			Range::Struct,
			OptionsDTO,
		)
		.await
	}

	async fn ProvideHover(
		&self,

		DocumentURI:Url,

		Position::Struct:Position::Struct,
	) -> Result<Option<HoverResult::Struct>, Common::Enum> {
		FeatureMethods::provide_hover(self, DocumentURI, Position::Struct).await
	}

	async fn ProvideReferences(
		&self,

		DocumentURI:Url,

		Position::Struct:Position::Struct,

		ContextDTO:Value,
	) -> Result<Option<Vec<Location::Struct>>, Common::Enum> {
		FeatureMethods::provide_references(
			self,
			DocumentURI,
			Position::Struct,
			ContextDTO,
		)
		.await
	}

	async fn PrepareRename(
		&self,

		DocumentURI:Url,

		Position::Struct:Position::Struct,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::prepare_rename(self, DocumentURI, Position::Struct)
			.await
	}

	async fn ProvideRenameEdits(
		&self,

		DocumentURI:Url,

		Position::Struct:Position::Struct,

		NewName:String,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_rename_edits(
			self,
			DocumentURI,
			Position::Struct,
			NewName,
		)
		.await
	}

	async fn ProvideDocumentSymbols(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_document_symbols(self, DocumentURI).await
	}

	async fn ProvideWorkspaceSymbols(
		&self,

		Query:String,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_workspace_symbols(self, Query).await
	}

	async fn ProvideSignatureHelp(
		&self,

		DocumentURI:Url,

		Position::Struct:Position::Struct,

		ContextDTO:Value,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_signature_help(
			self,
			DocumentURI,
			Position::Struct,
			ContextDTO,
		)
		.await
	}

	async fn ProvideFoldingRanges(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_folding_ranges(self, DocumentURI).await
	}

	async fn ProvideSelectionRanges(
		&self,

		DocumentURI:Url,

		Positions:Vec<Position::Struct>,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_selection_ranges(self, DocumentURI, Positions)
			.await
	}

	async fn ProvideSemanticTokensFull(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_semantic_tokens_full(self, DocumentURI).await
	}

	async fn ProvideInlayHints(
		&self,

		DocumentURI:Url,

		Range::Struct:Value,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_inlay_hints(self, DocumentURI, Range::Struct)
			.await
	}

	async fn PrepareCallHierarchy(
		&self,

		DocumentURI:Url,

		Position::Struct:Position::Struct,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::prepare_call_hierarchy(
			self,
			DocumentURI,
			Position::Struct,
		)
		.await
	}

	async fn PrepareTypeHierarchy(
		&self,

		DocumentURI:Url,

		Position::Struct:Position::Struct,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::prepare_type_hierarchy(
			self,
			DocumentURI,
			Position::Struct,
		)
		.await
	}

	async fn ProvideTypeHierarchySupertypes(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_type_hierarchy_supertypes(self, ItemDTO).await
	}

	async fn ProvideTypeHierarchySubtypes(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_type_hierarchy_subtypes(self, ItemDTO).await
	}

	async fn ProvideCallHierarchyIncomingCalls(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_call_hierarchy_incoming_calls(self, ItemDTO)
			.await
	}

	async fn ProvideCallHierarchyOutgoingCalls(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_call_hierarchy_outgoing_calls(self, ItemDTO)
			.await
	}

	async fn ProvideLinkedEditingRanges(
		&self,

		DocumentURI:Url,

		Position::Struct:Position::Struct,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_linked_editing_ranges(
			self,
			DocumentURI,
			Position::Struct,
		)
		.await
	}

	async fn ProvideFileDecoration(
		&self,

		ResourceURI:Url,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_file_decoration(self, ResourceURI).await
	}

	async fn ProvideInlineCompletionItems(
		&self,

		DocumentURI:Url,

		PositionDTO_:Position::Struct,

		ContextDTO:Value,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::provide_inline_completion_items(
			self,
			DocumentURI,
			PositionDTO_,
			ContextDTO,
		)
		.await
	}

	async fn ProvideOnTypeFormattingEdits(
		&self,

		DocumentURI:Url,

		Position::Struct:Position::Struct,

		Character:String,

		OptionsDTO:Value,
	) -> Result<Option<Vec<TextEdit::Struct>>, Common::Enum> {
		FeatureMethods::provide_on_type_formatting_edits(
			self,
			DocumentURI,
			Position::Struct,
			Character,
			OptionsDTO,
		)
		.await
	}
}
