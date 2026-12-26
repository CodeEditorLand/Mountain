//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Contract::ImplRegistry: leaf

#[async_trait]
impl Registry::Trait for MountainEnvironment {
	/// Registers a language provider and returns its handle.
	async fn RegisterProvider(
		&self,

		SideCarIdentifier:String,

		ProviderType:ProviderType::Enum,

		SelectorDTO:Value,

		ExtensionIdentifierDTO:Value,

		OptionsDTO:Option<Value>,
	) -> Result<u32, Error_Common::Enum> {
		Registration::RegisterProvider::Fn(
			self,
			SideCarIdentifier,
			ProviderType,
			SelectorDTO,
			ExtensionIdentifierDTO,
			OptionsDTO,
		)
		.await
	}

	/// Removes a language provider by handle.
	async fn UnregisterProvider(
		&self,

		Handle:u32,
	) -> Result<(), Error_Common::Enum> {
		Registration::UnregisterProvider::Fn(self, Handle).await
	}

	/// Returns the known language ids as JSON strings: a builtin baseline plus
	/// every scanned extension's `contributes.languages[].id`.
	async fn GetLanguages(&self) -> Result<Vec<Value>, Error_Common::Enum> {
		Ok(self.KnownLanguageIDs().into_iter().map(Value::String).collect())
	}

	/// Computes code actions for a range or selection.
	async fn ProvideCodeActions(
		&self,

		DocumentURI:Url,

		RangeOrSelectionDTO:Value,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideCodeActions::Fn(
			self,
			DocumentURI,
			RangeOrSelectionDTO,
			ContextDTO,
		)
		.await
	}

	/// Computes code lenses for a document.
	async fn ProvideCodeLenses(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideCodeLenses::Fn(self, DocumentURI).await
	}

	/// Computes completion items at a position.
	async fn ProvideCompletions(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,

		ContextDTO:CompletionContext::Struct,

		CancellationTokenValue:Option<Value>,
	) -> Result<Option<CompletionList::Struct>, Error_Common::Enum> {
		FeatureMethods::ProvideCompletions::Fn(
			self,
			DocumentURI,
			Position,
			ContextDTO,
			CancellationTokenValue,
		)
		.await
	}

	/// Resolves definition locations at a position.
	async fn ProvideDefinition(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Vec<Location::Struct>>, Error_Common::Enum> {
		FeatureMethods::ProvideDefinition::Fn(self, DocumentURI, Position).await
	}

	/// Resolves type-definition locations at a position.
	async fn ProvideTypeDefinition(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Vec<Location::Struct>>, Error_Common::Enum> {
		FeatureMethods::ProvideTypeDefinition::Fn(self, DocumentURI, Position)
			.await
	}

	/// Resolves implementation locations at a position.
	async fn ProvideImplementation(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Vec<Location::Struct>>, Error_Common::Enum> {
		FeatureMethods::ProvideImplementation::Fn(self, DocumentURI, Position)
			.await
	}

	/// Resolves declaration locations at a position.
	async fn ProvideDeclaration(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Vec<Location::Struct>>, Error_Common::Enum> {
		FeatureMethods::ProvideDeclaration::Fn(self, DocumentURI, Position)
			.await
	}

	/// Computes whole-document formatting edits.
	async fn ProvideDocumentFormattingEdits(
		&self,

		DocumentURI:Url,

		OptionsDTO:Value,
	) -> Result<Option<Vec<TextEdit::Struct>>, Error_Common::Enum> {
		FeatureMethods::ProvideDocumentFormattingEdits::Fn(
			self,
			DocumentURI,
			OptionsDTO,
		)
		.await
	}

	/// Computes document highlights at a position.
	async fn ProvideDocumentHighlights(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideDocumentHighlights::Fn(
			self,
			DocumentURI,
			Position,
		)
		.await
	}

	/// Computes document links for a document.
	async fn ProvideDocumentLinks(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideDocumentLinks::Fn(self, DocumentURI).await
	}

	/// Computes color information for a document.
	async fn ProvideDocumentColors(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideDocumentColors::Fn(self, DocumentURI).await
	}

	/// Computes range formatting edits.
	async fn ProvideDocumentRangeFormattingEdits(
		&self,

		DocumentURI:Url,

		Range:Value,

		OptionsDTO:Value,
	) -> Result<Option<Vec<TextEdit::Struct>>, Error_Common::Enum> {
		FeatureMethods::ProvideDocumentRangeFormattingEdits::Fn(
			self,
			DocumentURI,
			Range,
			OptionsDTO,
		)
		.await
	}

	/// Computes hover information at a position.
	async fn ProvideHover(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<HoverResult::Struct>, Error_Common::Enum> {
		FeatureMethods::ProvideHover::Fn(self, DocumentURI, Position).await
	}

	/// Finds reference locations for a position.
	async fn ProvideReferences(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,

		ContextDTO:Value,
	) -> Result<Option<Vec<Location::Struct>>, Error_Common::Enum> {
		FeatureMethods::ProvideReferences::Fn(
			self,
			DocumentURI,
			Position,
			ContextDTO,
		)
		.await
	}

	/// Checks whether a rename is valid at a position.
	async fn PrepareRename(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::PrepareRename::Fn(self, DocumentURI, Position).await
	}

	/// Computes workspace edits for renaming a symbol.
	async fn ProvideRenameEdits(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,

		NewName:String,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideRenameEdits::Fn(
			self,
			DocumentURI,
			Position,
			NewName,
		)
		.await
	}

	/// Lists document symbols (outline).
	async fn ProvideDocumentSymbols(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideDocumentSymbols::Fn(self, DocumentURI).await
	}

	/// Searches workspace symbols by query.
	async fn ProvideWorkSpaceSymbols(
		&self,

		Query:String,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideWorkSpaceSymbols::Fn(self, Query).await
	}

	/// Computes signature help at a position.
	async fn ProvideSignatureHelp(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideSignatureHelp::Fn(
			self,
			DocumentURI,
			Position,
			ContextDTO,
		)
		.await
	}

	/// Computes folding ranges for a document.
	async fn ProvideFoldingRanges(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideFoldingRanges::Fn(self, DocumentURI).await
	}

	/// Computes selection ranges for positions.
	async fn ProvideSelectionRanges(
		&self,

		DocumentURI:Url,

		Positions:Vec<Position::Struct>,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideSelectionRanges::Fn(self, DocumentURI, Positions)
			.await
	}

	/// Computes full-document semantic tokens.
	async fn ProvideSemanticTokensFull(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideSemanticTokensFull::Fn(self, DocumentURI, None)
			.await
	}

	/// Computes range semantic tokens for a document.
	async fn ProvideDocumentRangeSemanticTokens(
		&self,

		DocumentURI:Url,

		RangeDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideDocumentRangeSemanticTokens::Fn(
			self,
			DocumentURI,
			RangeDTO,
			None,
		)
		.await
	}

	/// Computes the evaluatable expression at a position.
	async fn ProvideEvaluatableExpression(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideEvaluatableExpression::Fn(
			self,
			DocumentURI,
			Position,
		)
		.await
	}

	/// Computes inline values for a viewport range and context.
	async fn ProvideInlineValues(
		&self,

		DocumentURI:Url,

		RangeDTO:Value,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideInlineValues::Fn(
			self,
			DocumentURI,
			RangeDTO,
			ContextDTO,
		)
		.await
	}

	/// Computes inlay hints for a range.
	async fn ProvideInlayHints(
		&self,

		DocumentURI:Url,

		Range:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideInlayHints::Fn(self, DocumentURI, Range).await
	}

	/// Establishes the call hierarchy root at a position.
	async fn PrepareCallHierarchy(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::PrepareCallHierarchy::Fn(self, DocumentURI, Position)
			.await
	}

	/// Establishes the type hierarchy root at a position.
	async fn PrepareTypeHierarchy(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::PrepareTypeHierarchy::Fn(self, DocumentURI, Position)
			.await
	}

	/// Lists supertypes for a type hierarchy item.
	async fn ProvideTypeHierarchySupertypes(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideTypeHierarchySupertypes::Fn(self, ItemDTO).await
	}

	/// Lists subtypes for a type hierarchy item.
	async fn ProvideTypeHierarchySubtypes(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideTypeHierarchySubtypes::Fn(self, ItemDTO).await
	}

	/// Lists incoming calls for a call hierarchy item.
	async fn ProvideCallHierarchyIncomingCalls(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideCallHierarchyIncomingCalls::Fn(self, ItemDTO)
			.await
	}

	/// Lists outgoing calls for a call hierarchy item.
	async fn ProvideCallHierarchyOutgoingCalls(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideCallHierarchyOutgoingCalls::Fn(self, ItemDTO)
			.await
	}

	/// Computes linked editing ranges at a position.
	async fn ProvideLinkedEditingRanges(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideLinkedEditingRanges::Fn(
			self,
			DocumentURI,
			Position,
		)
		.await
	}

	/// Computes file decoration for a resource URI.
	async fn ProvideFileDecoration(
		&self,

		ResourceURI:Url,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideFileDecoration::Fn(self, ResourceURI).await
	}

	/// Computes inline completion items at a position.
	async fn ProvideInlineCompletionItems(
		&self,

		DocumentURI:Url,

		PositionDTO_:Position::Struct,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideInlineCompletionItems::Fn(
			self,
			DocumentURI,
			PositionDTO_,
			ContextDTO,
		)
		.await
	}

	/// Computes on-type formatting edits.
	async fn ProvideOnTypeFormattingEdits(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,

		Character:String,

		OptionsDTO:Value,
	) -> Result<Option<Vec<TextEdit::Struct>>, Error_Common::Enum> {
		FeatureMethods::ProvideOnTypeFormattingEdits::Fn(
			self,
			DocumentURI,
			Position,
			Character,
			OptionsDTO,
		)
		.await
	}

	/// Provides candidate new symbol names through the matching
	/// `NewSymbolNames` provider (trait override of the `Ok(None)` default).
	async fn ProvideNewSymbolNames(
		&self,

		DocumentURI:Url,

		RangeDTO:Value,

		TriggerKindDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideNewSymbolNames::Fn(
			self,
			DocumentURI,
			RangeDTO,
			TriggerKindDTO,
		)
		.await
	}

	/// Provides a structural diff through the matching `StructuralDiff`
	/// provider (trait override of the `Ok(None)` default).
	async fn ProvideStructuralDiff(
		&self,

		OriginalURI:Url,

		OriginalVersionDTO:Value,

		ModifiedURI:Url,

		ModifiedVersionDTO:Value,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideStructuralDiff::Fn(
			self,
			OriginalURI,
			OriginalVersionDTO,
			ModifiedURI,
			ModifiedVersionDTO,
			ContextDTO,
		)
		.await
	}

	/// Provides multi-range formatting edits through the matching
	/// `DocumentRangeFormatting` provider (trait override of the `Ok(None)`
	/// default).
	async fn ProvideDocumentRangesFormattingEdits(
		&self,

		DocumentURI:Url,

		RangesDTO:Value,

		OptionsDTO:Value,
	) -> Result<Option<Vec<TextEdit::Struct>>, Error_Common::Enum> {
		FeatureMethods::ProvideDocumentRangesFormattingEdits::Fn(
			self,
			DocumentURI,
			RangesDTO,
			OptionsDTO,
		)
		.await
	}

	/// Provides color presentations through the matching `Color` provider
	/// (trait override of the `Ok(None)` default).
	async fn ProvideColorPresentations(
		&self,

		DocumentURI:Url,

		ColorInfoDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideColorPresentations::Fn(
			self,
			DocumentURI,
			ColorInfoDTO,
		)
		.await
	}

	/// Provides multi-document highlights through the matching
	/// `MultiDocumentHighlight` provider (trait override of the `Ok(None)`
	/// default).
	async fn ProvideMultiDocumentHighlights(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,

		OtherDocumentsDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideMultiDocumentHighlights::Fn(
			self,
			DocumentURI,
			Position,
			OtherDocumentsDTO,
		)
		.await
	}

	/// Provides document drop edits through the matching `DocumentDropEdit`
	/// provider (trait override of the `Ok(None)` default).
	async fn ProvideDocumentOnDropEdits(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,

		DataTransferDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideDocumentOnDropEdits::Fn(
			self,
			DocumentURI,
			Position,
			DataTransferDTO,
		)
		.await
	}

	/// Prepares a document paste operation through the matching
	/// `DocumentPasteEdit` provider (trait override of the `Ok(None)` default).
	async fn PrepareDocumentPaste(
		&self,

		DocumentURI:Url,

		RangesDTO:Value,

		DataTransferDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::PrepareDocumentPaste::Fn(
			self,
			DocumentURI,
			RangesDTO,
			DataTransferDTO,
		)
		.await
	}

	/// Provides document paste edits through the matching `DocumentPasteEdit`
	/// provider (trait override of the `Ok(None)` default).
	async fn ProvidePasteEdits(
		&self,

		DocumentURI:Url,

		RangesDTO:Value,

		DataTransferDTO:Value,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvidePasteEdits::Fn(
			self,
			DocumentURI,
			RangesDTO,
			DataTransferDTO,
			ContextDTO,
		)
		.await
	}

	/// Returns the numeric language identifier encoded for `LanguageID`
	/// (trait override of the `NotImplemented` default).
	async fn GetEncodedLanguageID(
		&self,

		LanguageID:String,
	) -> Result<u32, Error_Common::Enum> {
		self.GetEncodedLanguageIDImpl(LanguageID).await
	}

	/// Changes the language identifier of the document at `DocumentURI`
	/// (trait override of the `NotImplemented` default).
	async fn SetTextDocumentLanguage(
		&self,

		DocumentURI:Url,

		LanguageID:String,
	) -> Result<Value, Error_Common::Enum> {
		self.SetTextDocumentLanguageImpl(DocumentURI, LanguageID).await
	}

	/// Stores the language configuration for `LanguageID` (trait override of
	/// the `NotImplemented` default).
	async fn SetLanguageConfiguration(
		&self,

		LanguageID:String,

		Configuration:Value,
	) -> Result<(), Error_Common::Enum> {
		self.SetLanguageConfigurationImpl(LanguageID, Configuration).await
	}

	/// Provides inline edits for the range at `DocumentURI` (trait override of
	/// the `Ok(None)` default; refuses with `NotImplemented` because the
	/// compiled extension host has no inline-edits protocol method and Cocoon
	/// has no `$provideInlineEdits` reverse route).
	async fn ProvideInlineEdits(
		&self,

		DocumentURI:Url,

		RangeDTO:Value,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		self.ProvideInlineEditsImpl(DocumentURI, RangeDTO, ContextDTO).await
	}

	/// Provides mapped edits for `CodeBlocks` in the document at
	/// `DocumentURI` (trait override of the `Ok(None)` default; refuses with
	/// `NotImplemented` because mapped edits use the chat
	/// `ExtHostCodeMapper.$mapCode` protocol, which has no Cocoon reverse
	/// route and a different request/handle shape).
	async fn ProvideMappedEdits(
		&self,

		DocumentURI:Url,

		CodeBlocks:Vec<String>,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		self.ProvideMappedEditsImpl(DocumentURI, CodeBlocks, ContextDTO).await
	}

	/// Returns the match score of `SelectorDTO` against the document at `URI`
	/// (trait override of the `0` default).
	async fn Match(
		&self,

		SelectorDTO:Value,

		URI:Url,

		LanguageID:String,
	) -> Result<u32, Error_Common::Enum> {
		self.MatchImpl(SelectorDTO, URI, LanguageID).await
	}

	/// Computes full-document syntax highlighting for `Source` (trait override
	/// of the `NotImplemented` default).
	async fn ComputeFullSyntaxHighlighting(
		&self,

		Source:String,

		LanguageID:String,
	) -> Result<SyntaxHighlighting::Struct, Error_Common::Enum> {
		self.ComputeFullSyntaxHighlightingImpl(Source, LanguageID).await
	}

	/// Creates a language status item and returns its handle (trait override
	/// of the `NotImplemented` default).
	async fn CreateLanguageStatusItem(
		&self,

		ID:String,

		SelectorDTO:Value,
	) -> Result<u32, Error_Common::Enum> {
		self.CreateLanguageStatusItemImpl(ID, SelectorDTO).await
	}

	/// Updates the language status item identified by `Handle` (trait
	/// override of the `NotImplemented` default).
	async fn UpdateLanguageStatusItem(
		&self,

		Handle:u32,

		Item:LanguageStatusItem::Struct,
	) -> Result<(), Error_Common::Enum> {
		self.UpdateLanguageStatusItemImpl(Handle, Item).await
	}

	/// Disposes the language status item identified by `Handle` (trait
	/// override of the `NotImplemented` default).
	async fn DisposeLanguageStatusItem(
		&self,

		Handle:u32,
	) -> Result<(), Error_Common::Enum> {
		self.DisposeLanguageStatusItemImpl(Handle).await
	}

	/// Returns every language status item (trait override of the empty-list
	/// default).
	async fn GetLanguageStatusItems(
		&self,
	) -> Result<Vec<LanguageStatusItem::Struct>, Error_Common::Enum> {
		self.GetLanguageStatusItemsImpl().await
	}

	/// Subscribes to language status item changes (trait override of the
	/// `NotImplemented` default).
	async fn OnDidChangeLanguageStatus(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		self.OnDidChangeLanguageStatusImpl(ListenerHandle).await
	}

	/// Subscribes to syntax-highlighting changes (trait override of the
	/// `NotImplemented` default).
	async fn OnDidChangeSyntaxHighlighting(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		self.OnDidChangeSyntaxHighlightingImpl(ListenerHandle).await
	}

	/// Subscribes to language registration changes (trait override of the
	/// `NotImplemented` default).
	async fn OnDidChangeLanguages(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		self.OnDidChangeLanguagesImpl(ListenerHandle).await
	}
}

use Common::{
	Error::Common as Error_Common,
	IPC::SkyEvent,
	LanguageFeature::{
		DTO::{
			CompletionContext,
			CompletionList,
			HoverResult,
			LanguageStatusItem,
			Location,
			Position,
			ProviderType,
			SyntaxHighlighting,
			TextEdit,
		},
		Registry,
		Registry::Trait as _,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
use super::super::Support::{FeatureMethods, Registration};
