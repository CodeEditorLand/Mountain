//! # Mountain::Environment::LanguageFeatureProvider
//!
//! ## What this is
//!
//! `LanguageFeature::Registry::Trait` for `MountainEnvironment`: the single
//! impl block delegates provider registration, lookup and every LSP feature
//! method (hover, completion, definition, references, formatting, code actions,
//! symbols, semantic tokens, hierarchy, …) to private modules `Registration`,
//! `ProviderLookup` and `FeatureMethods`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: child errors propagate as `Common::Enum`.
//! Schema index: this file declares its children and holds no definition of its
//! own.

use CommonLibrary::{
	Error::Common,
	LanguageFeature::{
		DTO::{
			CompletionContext,
			CompletionList,
			HoverResult,
			Location,
			Position,
			ProviderType,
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

		ProviderType:ProviderType::Enum,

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
		FeatureMethods::ProvideCodeActions(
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
		FeatureMethods::ProvideCodeLenses(self, DocumentURI).await
	}

	async fn ProvideCompletions(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,

		ContextDTO:CompletionContext::Struct,

		CancellationTokenValue:Option<Value>,
	) -> Result<Option<CompletionList::Struct>, Common::Enum> {
		FeatureMethods::ProvideCompletions(
			self,
			DocumentURI,
			Position,
			ContextDTO,
			CancellationTokenValue,
		)
		.await
	}

	async fn ProvideDefinition(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Vec<Location::Struct>>, Common::Enum> {
		FeatureMethods::ProvideDefinition(self, DocumentURI, Position).await
	}

	async fn ProvideDocumentFormattingEdits(
		&self,

		DocumentURI:Url,

		OptionsDTO:Value,
	) -> Result<Option<Vec<TextEdit::Struct>>, Common::Enum> {
		FeatureMethods::ProvideDocumentFormattingEdits(
			self,
			DocumentURI,
			OptionsDTO,
		)
		.await
	}

	async fn ProvideDocumentHighlights(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::ProvideDocumentHighlights(self, DocumentURI, Position)
			.await
	}

	async fn ProvideDocumentLinks(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::ProvideDocumentLinks(self, DocumentURI).await
	}

	async fn ProvideDocumentRangeFormattingEdits(
		&self,

		DocumentURI:Url,

		Range:Value,

		OptionsDTO:Value,
	) -> Result<Option<Vec<TextEdit::Struct>>, Common::Enum> {
		FeatureMethods::ProvideDocumentRangeFormattingEdits(
			self,
			DocumentURI,
			Range,
			OptionsDTO,
		)
		.await
	}

	async fn ProvideHover(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<HoverResult::Struct>, Common::Enum> {
		FeatureMethods::ProvideHover(self, DocumentURI, Position).await
	}

	async fn ProvideReferences(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,

		ContextDTO:Value,
	) -> Result<Option<Vec<Location::Struct>>, Common::Enum> {
		FeatureMethods::ProvideReferences(
			self,
			DocumentURI,
			Position,
			ContextDTO,
		)
		.await
	}

	async fn PrepareRename(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::PrepareRename(self, DocumentURI, Position).await
	}

	async fn ProvideRenameEdits(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,

		NewName:String,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::ProvideRenameEdits(
			self,
			DocumentURI,
			Position,
			NewName,
		)
		.await
	}

	async fn ProvideDocumentSymbols(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::ProvideDocumentSymbols(self, DocumentURI).await
	}

	async fn ProvideWorkSpaceSymbols(
		&self,

		Query:String,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::ProvideWorkSpaceSymbols(self, Query).await
	}

	async fn ProvideSignatureHelp(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,

		ContextDTO:Value,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::ProvideSignatureHelp(
			self,
			DocumentURI,
			Position,
			ContextDTO,
		)
		.await
	}

	async fn ProvideFoldingRanges(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::ProvideFoldingRanges(self, DocumentURI).await
	}

	async fn ProvideSelectionRanges(
		&self,

		DocumentURI:Url,

		Positions:Vec<Position::Struct>,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::ProvideSelectionRanges(self, DocumentURI, Positions)
			.await
	}

	async fn ProvideSemanticTokensFull(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::ProvideSemanticTokensFull(self, DocumentURI).await
	}

	async fn ProvideInlayHints(
		&self,

		DocumentURI:Url,

		Range:Value,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::ProvideInlayHints(self, DocumentURI, Range).await
	}

	async fn PrepareCallHierarchy(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::PrepareCallHierarchy(self, DocumentURI, Position)
			.await
	}

	async fn PrepareTypeHierarchy(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::PrepareTypeHierarchy(self, DocumentURI, Position)
			.await
	}

	async fn ProvideTypeHierarchySupertypes(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::ProvideTypeHierarchySupertypes(self, ItemDTO).await
	}

	async fn ProvideTypeHierarchySubtypes(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::ProvideTypeHierarchySubtypes(self, ItemDTO).await
	}

	async fn ProvideCallHierarchyIncomingCalls(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::ProvideCallHierarchyIncomingCalls(self, ItemDTO)
			.await
	}

	async fn ProvideCallHierarchyOutgoingCalls(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::ProvideCallHierarchyOutgoingCalls(self, ItemDTO)
			.await
	}

	async fn ProvideLinkedEditingRanges(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::ProvideLinkedEditingRanges(
			self,
			DocumentURI,
			Position,
		)
		.await
	}

	async fn ProvideFileDecoration(
		&self,

		ResourceURI:Url,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::ProvideFileDecoration(self, ResourceURI).await
	}

	async fn ProvideInlineCompletionItems(
		&self,

		DocumentURI:Url,

		PositionDTO_:Position::Struct,

		ContextDTO:Value,
	) -> Result<Option<Value>, Common::Enum> {
		FeatureMethods::ProvideInlineCompletionItems(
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

		Position:Position::Struct,

		Character:String,

		OptionsDTO:Value,
	) -> Result<Option<Vec<TextEdit::Struct>>, Common::Enum> {
		FeatureMethods::ProvideOnTypeFormattingEdits(
			self,
			DocumentURI,
			Position,
			Character,
			OptionsDTO,
		)
		.await
	}
}
