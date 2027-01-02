//! # LibraryMountain::Environment::Language::LanguageFeatureProvider::Contract::ImplRegistry: registers a language provider and returns its handle

#[async_trait]
impl Registry::ContractRegistryTrait for MountainEnvironment {
	/// Registers a language provider and returns its handle.
	async fn RegisterProvider(
		&self,

		SideCarIdentifier: String,

		ProviderType: ProviderType::DTOProviderType,

		SelectorDTO: Value,

		ExtensionIdentifierDTO: Value,

		OptionsDTO: Option<Value>,
	) -> Result<u32, Error_Common::ErrorCommon> {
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

		Handle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		Registration::UnregisterProvider::Fn(self, Handle).await
	}

	/// Returns the known language ids as JSON strings: a builtin baseline plus
	/// every scanned extension's `contributes.languages[].id`.
	async fn GetLanguages(
		&self,
	) -> Result<Vec<Value>, Error_Common::ErrorCommon> {
		Ok(self.KnownLanguageIDs().into_iter().map(Value::String).collect())
	}

	/// Computes code actions for a range or selection.
	async fn ProvideCodeActions(
		&self,

		DocumentURI: Url,

		RangeOrSelectionDTO: Value,

		ContextDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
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

		DocumentURI: Url,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::ProvideCodeLenses::Fn(self, DocumentURI).await
	}

	/// Computes completion items at a position.
	async fn ProvideCompletions(
		&self,

		DocumentURI: Url,

		Position: Position::DTOPosition,

		ContextDTO: CompletionContext::DTOCompletionContext,

		CancellationTokenValue: Option<Value>,
	) -> Result<
		Option<CompletionList::DTOCompletionList>,
		Error_Common::ErrorCommon,
	> {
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

		DocumentURI: Url,

		Position: Position::DTOPosition,
	) -> Result<Option<Vec<Location::DTOLocation>>, Error_Common::ErrorCommon>
	{
		FeatureMethods::ProvideDefinition::Fn(self, DocumentURI, Position).await
	}

	/// Resolves type-definition locations at a position.
	async fn ProvideTypeDefinition(
		&self,

		DocumentURI: Url,

		Position: Position::DTOPosition,
	) -> Result<Option<Vec<Location::DTOLocation>>, Error_Common::ErrorCommon>
	{
		FeatureMethods::ProvideTypeDefinition::Fn(self, DocumentURI, Position)
			.await
	}

	/// Resolves implementation locations at a position.
	async fn ProvideImplementation(
		&self,

		DocumentURI: Url,

		Position: Position::DTOPosition,
	) -> Result<Option<Vec<Location::DTOLocation>>, Error_Common::ErrorCommon>
	{
		FeatureMethods::ProvideImplementation::Fn(self, DocumentURI, Position)
			.await
	}

	/// Resolves declaration locations at a position.
	async fn ProvideDeclaration(
		&self,

		DocumentURI: Url,

		Position: Position::DTOPosition,
	) -> Result<Option<Vec<Location::DTOLocation>>, Error_Common::ErrorCommon>
	{
		FeatureMethods::ProvideDeclaration::Fn(self, DocumentURI, Position)
			.await
	}

	/// Computes whole-document formatting edits.
	async fn ProvideDocumentFormattingEdits(
		&self,

		DocumentURI: Url,

		OptionsDTO: Value,
	) -> Result<Option<Vec<TextEdit::DTOTextEdit>>, Error_Common::ErrorCommon>
	{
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

		DocumentURI: Url,

		Position: Position::DTOPosition,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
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

		DocumentURI: Url,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::ProvideDocumentLinks::Fn(self, DocumentURI).await
	}

	/// Computes color information for a document.
	async fn ProvideDocumentColors(
		&self,

		DocumentURI: Url,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::ProvideDocumentColors::Fn(self, DocumentURI).await
	}

	/// Computes range formatting edits.
	async fn ProvideDocumentRangeFormattingEdits(
		&self,

		DocumentURI: Url,

		Range: Value,

		OptionsDTO: Value,
	) -> Result<Option<Vec<TextEdit::DTOTextEdit>>, Error_Common::ErrorCommon>
	{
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

		DocumentURI: Url,

		Position: Position::DTOPosition,
	) -> Result<Option<HoverResult::DTOHoverResult>, Error_Common::ErrorCommon>
	{
		FeatureMethods::ProvideHover::Fn(self, DocumentURI, Position).await
	}

	/// Finds reference locations for a position.
	async fn ProvideReferences(
		&self,

		DocumentURI: Url,

		Position: Position::DTOPosition,

		ContextDTO: Value,
	) -> Result<Option<Vec<Location::DTOLocation>>, Error_Common::ErrorCommon>
	{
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

		DocumentURI: Url,

		Position: Position::DTOPosition,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::PrepareRename::Fn(self, DocumentURI, Position).await
	}

	/// Computes workspace edits for renaming a symbol.
	async fn ProvideRenameEdits(
		&self,

		DocumentURI: Url,

		Position: Position::DTOPosition,

		NewName: String,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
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

		DocumentURI: Url,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::ProvideDocumentSymbols::Fn(self, DocumentURI).await
	}

	/// Searches workspace symbols by query.
	async fn ProvideWorkSpaceSymbols(
		&self,

		Query: String,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::ProvideWorkSpaceSymbols::Fn(self, Query).await
	}

	/// Computes signature help at a position.
	async fn ProvideSignatureHelp(
		&self,

		DocumentURI: Url,

		Position: Position::DTOPosition,

		ContextDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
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

		DocumentURI: Url,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::ProvideFoldingRanges::Fn(self, DocumentURI).await
	}

	/// Computes selection ranges for positions.
	async fn ProvideSelectionRanges(
		&self,

		DocumentURI: Url,

		Positions: Vec<Position::DTOPosition>,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::ProvideSelectionRanges::Fn(self, DocumentURI, Positions)
			.await
	}

	/// Computes full-document semantic tokens.
	async fn ProvideSemanticTokensFull(
		&self,

		DocumentURI: Url,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::ProvideSemanticTokensFull::Fn(self, DocumentURI, None)
			.await
	}

	/// Computes range semantic tokens for a document.
	async fn ProvideDocumentRangeSemanticTokens(
		&self,

		DocumentURI: Url,

		RangeDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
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

		DocumentURI: Url,

		Position: Position::DTOPosition,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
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

		DocumentURI: Url,

		RangeDTO: Value,

		ContextDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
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

		DocumentURI: Url,

		Range: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::ProvideInlayHints::Fn(self, DocumentURI, Range).await
	}

	/// Establishes the call hierarchy root at a position.
	async fn PrepareCallHierarchy(
		&self,

		DocumentURI: Url,

		Position: Position::DTOPosition,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::PrepareCallHierarchy::Fn(self, DocumentURI, Position)
			.await
	}

	/// Establishes the type hierarchy root at a position.
	async fn PrepareTypeHierarchy(
		&self,

		DocumentURI: Url,

		Position: Position::DTOPosition,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::PrepareTypeHierarchy::Fn(self, DocumentURI, Position)
			.await
	}

	/// Lists supertypes for a type hierarchy item.
	async fn ProvideTypeHierarchySupertypes(
		&self,

		ItemDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::ProvideTypeHierarchySupertypes::Fn(self, ItemDTO).await
	}

	/// Lists subtypes for a type hierarchy item.
	async fn ProvideTypeHierarchySubtypes(
		&self,

		ItemDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::ProvideTypeHierarchySubtypes::Fn(self, ItemDTO).await
	}

	/// Lists incoming calls for a call hierarchy item.
	async fn ProvideCallHierarchyIncomingCalls(
		&self,

		ItemDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::ProvideCallHierarchyIncomingCalls::Fn(self, ItemDTO)
			.await
	}

	/// Lists outgoing calls for a call hierarchy item.
	async fn ProvideCallHierarchyOutgoingCalls(
		&self,

		ItemDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::ProvideCallHierarchyOutgoingCalls::Fn(self, ItemDTO)
			.await
	}

	/// Computes linked editing ranges at a position.
	async fn ProvideLinkedEditingRanges(
		&self,

		DocumentURI: Url,

		Position: Position::DTOPosition,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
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

		ResourceURI: Url,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		FeatureMethods::ProvideFileDecoration::Fn(self, ResourceURI).await
	}

	/// Computes inline completion items at a position.
	async fn ProvideInlineCompletionItems(
		&self,

		DocumentURI: Url,

		PositionDTO_: Position::DTOPosition,

		ContextDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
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

		DocumentURI: Url,

		Position: Position::DTOPosition,

		Character: String,

		OptionsDTO: Value,
	) -> Result<Option<Vec<TextEdit::DTOTextEdit>>, Error_Common::ErrorCommon>
	{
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

		DocumentURI: Url,

		RangeDTO: Value,

		TriggerKindDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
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

		OriginalURI: Url,

		OriginalVersionDTO: Value,

		ModifiedURI: Url,

		ModifiedVersionDTO: Value,

		ContextDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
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

		DocumentURI: Url,

		RangesDTO: Value,

		OptionsDTO: Value,
	) -> Result<Option<Vec<TextEdit::DTOTextEdit>>, Error_Common::ErrorCommon>
	{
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

		DocumentURI: Url,

		ColorInfoDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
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

		DocumentURI: Url,

		Position: Position::DTOPosition,

		OtherDocumentsDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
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

		DocumentURI: Url,

		Position: Position::DTOPosition,

		DataTransferDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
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

		DocumentURI: Url,

		RangesDTO: Value,

		DataTransferDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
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

		DocumentURI: Url,

		RangesDTO: Value,

		DataTransferDTO: Value,

		ContextDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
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

		LanguageID: String,
	) -> Result<u32, Error_Common::ErrorCommon> {
		self.GetEncodedLanguageIDImpl(LanguageID).await
	}

	/// Changes the language identifier of the document at `DocumentURI`
	/// (trait override of the `NotImplemented` default).
	async fn SetTextDocumentLanguage(
		&self,

		DocumentURI: Url,

		LanguageID: String,
	) -> Result<Value, Error_Common::ErrorCommon> {
		self.SetTextDocumentLanguageImpl(DocumentURI, LanguageID).await
	}

	/// Stores the language configuration for `LanguageID` (trait override of
	/// the `NotImplemented` default).
	async fn SetLanguageConfiguration(
		&self,

		LanguageID: String,

		Configuration: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		self.SetLanguageConfigurationImpl(LanguageID, Configuration).await
	}

	/// Provides inline edits for the range at `DocumentURI` (trait override of
	/// the `Ok(None)` default; refuses with `NotImplemented` because the
	/// compiled extension host has no inline-edits protocol method and Cocoon
	/// has no `$provideInlineEdits` reverse route).
	async fn ProvideInlineEdits(
		&self,

		DocumentURI: Url,

		RangeDTO: Value,

		ContextDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		self.ProvideInlineEditsImpl(DocumentURI, RangeDTO, ContextDTO).await
	}

	/// Provides mapped edits for `CodeBlocks` in the document at
	/// `DocumentURI` (trait override of the `Ok(None)` default; refuses with
	/// `NotImplemented` because mapped edits use the chat
	/// `ExtHostCodeMapper.$mapCode` protocol, which has no Cocoon reverse
	/// route and a different request/handle shape).
	async fn ProvideMappedEdits(
		&self,

		DocumentURI: Url,

		CodeBlocks: Vec<String>,

		ContextDTO: Value,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		self.ProvideMappedEditsImpl(DocumentURI, CodeBlocks, ContextDTO).await
	}

	/// Returns the match score of `SelectorDTO` against the document at `URI`
	/// (trait override of the `0` default).
	async fn Match(
		&self,

		SelectorDTO: Value,

		URI: Url,

		LanguageID: String,
	) -> Result<u32, Error_Common::ErrorCommon> {
		self.MatchImpl(SelectorDTO, URI, LanguageID).await
	}

	/// Creates a language status item and returns its handle (trait override
	/// of the `NotImplemented` default).
	async fn CreateLanguageStatusItem(
		&self,

		ID: String,

		SelectorDTO: Value,
	) -> Result<u32, Error_Common::ErrorCommon> {
		self.CreateLanguageStatusItemImpl(ID, SelectorDTO).await
	}

	/// Updates the language status item identified by `Handle` (trait
	/// override of the `NotImplemented` default).
	async fn UpdateLanguageStatusItem(
		&self,

		Handle: u32,

		Item: LanguageStatusItem::DTOLanguageStatusItem,
	) -> Result<(), Error_Common::ErrorCommon> {
		self.UpdateLanguageStatusItemImpl(Handle, Item).await
	}

	/// Disposes the language status item identified by `Handle` (trait
	/// override of the `NotImplemented` default).
	async fn DisposeLanguageStatusItem(
		&self,

		Handle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		self.DisposeLanguageStatusItemImpl(Handle).await
	}

	/// Returns every language status item (trait override of the empty-list
	/// default).
	async fn GetLanguageStatusItems(
		&self,
	) -> Result<
		Vec<LanguageStatusItem::DTOLanguageStatusItem>,
		Error_Common::ErrorCommon,
	> {
		self.GetLanguageStatusItemsImpl().await
	}

	/// Subscribes to language status item changes (trait override of the
	/// `NotImplemented` default).
	async fn OnDidChangeLanguageStatus(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		self.OnDidChangeLanguageStatusImpl(ListenerHandle).await
	}

	/// Subscribes to syntax-highlighting changes (trait override of the
	/// `NotImplemented` default).
	async fn OnDidChangeSyntaxHighlighting(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		self.OnDidChangeSyntaxHighlightingImpl(ListenerHandle).await
	}

	/// Subscribes to language registration changes (trait override of the
	/// `NotImplemented` default).
	async fn OnDidChangeLanguages(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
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
			TextEdit,
		},
		Registry,
		Registry::ContractRegistryTrait as _,
	},
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
use super::super::Support::{FeatureMethods, Registration};
