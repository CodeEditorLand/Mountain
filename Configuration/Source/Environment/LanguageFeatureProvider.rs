//! # LibraryMountain::Environment::LanguageFeatureProvider: language feature provider facade
//!
//! ## Contract
//!
//! - `LanguageFeature::Registry::Trait` for `MountainEnvironment`: the impl
//!   delegates `RegisterProvider` and `UnregisterProvider` to `Registration`
//!   and every LSP feature method to `FeatureMethods`.
//! - `ProvideNewSymbolNames` and `ProvideStructuralDiff` are inherent helpers
//!   for the two provider kinds the `Registry::Trait` contract does not
//!   declare; they delegate to `FeatureMethods` so the
//!   `provideNewSymbolNames`/`provideStructuralDiff` effect arms can dispatch
//!   to the registered provider.
//! - `WithRequestIdentifier(<Option<String>>, <Future>)` binds the
//!   `$provide*` wire's cancellation token as a task-local
//!   `ForwardRequestIdentifier` for the duration of the provider forward;
//!   `InvokeProvider` reads it when registering the watch sender in
//!   `LanguageProviderCancellations`, so `language:cancelRequest` can cancel
//!   the in-flight sidecar request.
//! - `GetLanguages` returns a sorted, deduplicated builtin baseline merged with
//!   every scanned extension's `contributes.languages[].id`; the other
//!   language-registry defaults (`GetEncodedLanguageID`,
//!   `SetTextDocumentLanguage`, `SetLanguageConfiguration`) keep the trait's
//!   honest `NotImplemented` refusals.
//! - `MUST` propagate child errors as `Error_Common::Enum`.
//!
//! ## Limits
//!
//! - Nothing at this level beyond the cancellation-key task-local:
//!   `Registration` owns provider registration, `ProviderLookup` owns provider
//!   matching and `FeatureMethods` owns each LSP operation.
//! - `GetEncodedLanguageID`, `SetTextDocumentLanguage`,
//!   `SetLanguageConfiguration` and the newer provider families
//!   (`ProvideDocumentRangesFormattingEdits`, `ProvideColorPresentations`,
//!   `ProvideMultiDocumentHighlights`, `ProvideDocumentOnDropEdits`,
//!   `PrepareDocumentPaste`, `ProvidePasteEdits`) keep the trait's honest
//!   defaults.
//!
//! Cohesive mechanism: the Registry::Trait impl delegates to the private child
//! modules; splitting the impl would separate one provider surface.

use Common::{
	Error::Common as Error_Common,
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

tokio::task_local! {
	/// Cancellation request identifier from the `$provide*` wire token for the
	/// provider forward currently running on this task. `None` when the wire
	/// carried no token.
	pub(crate) static ForwardRequestIdentifier: Option<String>;
}

/// Registers and unregisters language providers.
mod Registration;

/// Resolves the matching provider registration for a document and exposes the
/// generated `Water_Generated` surface/row resolution.
pub mod ProviderLookup;

/// Dispatches each LSP feature method to its child module.
pub(crate) mod FeatureMethods;

impl MountainEnvironment {
	/// Runs `Future` with `RequestIdentifier` bound as the current provider
	/// forward's cancellation key.
	///
	/// `InvokeProvider` reads the bound key through
	/// `ForwardRequestIdentifier` and registers its watch sender in
	/// `LanguageProviderCancellations` under that key, so
	/// `language:cancelRequest` can flip it while the sidecar request is in
	/// flight.
	pub(crate) async fn WithRequestIdentifier<F:std::future::Future>(
		&self,

		RequestIdentifier:Option<String>,

		Future:F,
	) -> F::Output {
		ForwardRequestIdentifier.scope(RequestIdentifier, Future).await
	}

	/// Provides new symbol names for a range through the matching
	/// `NewSymbolNames` provider.
	///
	/// The `Registry::Trait` contract does not declare this provider kind, so
	/// the effect layer reaches the dispatch through this inherent helper.
	///
	/// # Errors
	///
	/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
	pub(crate) async fn ProvideNewSymbolNames(
		&self,

		DocumentURI:Url,

		RangeDTO:Value,

		TriggerKindDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideNewSymbolNames(
			self,
			DocumentURI,
			RangeDTO,
			TriggerKindDTO,
		)
		.await
	}

	/// Provides a structural diff between two documents through the matching
	/// `StructuralDiff` provider.
	///
	/// The `Registry::Trait` contract does not declare this provider kind, so
	/// the effect layer reaches the dispatch through this inherent helper.
	///
	/// # Errors
	///
	/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
	pub(crate) async fn ProvideStructuralDiff(
		&self,

		OriginalURI:Url,

		OriginalVersionDTO:Value,

		ModifiedURI:Url,

		ModifiedVersionDTO:Value,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideStructuralDiff(
			self,
			OriginalURI,
			OriginalVersionDTO,
			ModifiedURI,
			ModifiedVersionDTO,
			ContextDTO,
		)
		.await
	}
}

#[cfg(test)]
mod Test {
	use super::ForwardRequestIdentifier;

	/// The cancellation identifier is bound to the current task and does not
	/// leak to a sibling task.
	#[tokio::test]
	async fn request_identifier_is_task_local() {
		let Bound = ForwardRequestIdentifier
			.scope(Some("request-1".to_string()), async {
				ForwardRequestIdentifier
					.try_with(|Each| Each.clone())
					.ok()
					.flatten()
			})
			.await;

		assert_eq!(Bound.as_deref(), Some("request-1"));

		let Unbound = tokio::spawn(async {
			ForwardRequestIdentifier
				.try_with(|Each| Each.clone())
				.ok()
				.flatten()
		})
		.await
		.expect("task");

		assert_eq!(Unbound, None);
	}
}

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
		Registration::RegisterProvider(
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
		Registration::UnregisterProvider(self, Handle).await
	}

	/// Returns the known language ids as JSON strings: a builtin baseline plus
	/// every scanned extension's `contributes.languages[].id`.
	async fn GetLanguages(
		&self,
	) -> Result<Vec<Value>, Error_Common::Enum> {
		let mut Languages:Vec<String> = [
			"plaintext",
			"typescript",
			"javascript",
			"rust",
			"python",
			"go",
			"java",
			"cpp",
			"c",
			"html",
			"css",
			"json",
			"yaml",
			"markdown",
		]
		.iter()
		.map(|Text| (*Text).to_string())
		.collect();

		for (_, Extension) in self
			.ApplicationState
			.Extension
			.ScannedExtensions
			.ScannedExtensions
			.range_cloned::<String, _>(..)
		{
			if let Some(Contributed) = Extension
				.Contributes
				.as_ref()
				.and_then(|Contributes| Contributes.get("languages"))
				.and_then(Value::as_array)
			{
				for Entry in Contributed {
					if let Some(ID) = Entry.get("id").and_then(Value::as_str) {
						Languages.push(ID.to_string());
					}
				}
			}
		}

		Languages.sort();

		Languages.dedup();

		Ok(Languages.into_iter().map(Value::String).collect())
	}

	/// Computes code actions for a range or selection.
	async fn ProvideCodeActions(
		&self,

		DocumentURI:Url,

		RangeOrSelectionDTO:Value,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideCodeActions(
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
		FeatureMethods::ProvideCodeLenses(self, DocumentURI).await
	}

	/// Computes completion items at a position.
	async fn ProvideCompletions(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,

		ContextDTO:CompletionContext::Struct,

		CancellationTokenValue:Option<Value>,
	) -> Result<Option<CompletionList::Struct>, Error_Common::Enum> {
		FeatureMethods::ProvideCompletions(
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
		FeatureMethods::ProvideDefinition(self, DocumentURI, Position).await
	}

	/// Resolves type-definition locations at a position.
	async fn ProvideTypeDefinition(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Vec<Location::Struct>>, Error_Common::Enum> {
		FeatureMethods::ProvideTypeDefinition(self, DocumentURI, Position).await
	}

	/// Resolves implementation locations at a position.
	async fn ProvideImplementation(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Vec<Location::Struct>>, Error_Common::Enum> {
		FeatureMethods::ProvideImplementation(self, DocumentURI, Position).await
	}

	/// Resolves declaration locations at a position.
	async fn ProvideDeclaration(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Vec<Location::Struct>>, Error_Common::Enum> {
		FeatureMethods::ProvideDeclaration(self, DocumentURI, Position).await
	}

	/// Computes whole-document formatting edits.
	async fn ProvideDocumentFormattingEdits(
		&self,

		DocumentURI:Url,

		OptionsDTO:Value,
	) -> Result<Option<Vec<TextEdit::Struct>>, Error_Common::Enum> {
		FeatureMethods::ProvideDocumentFormattingEdits(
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
		FeatureMethods::ProvideDocumentHighlights(self, DocumentURI, Position)
			.await
	}

	/// Computes document links for a document.
	async fn ProvideDocumentLinks(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideDocumentLinks(self, DocumentURI).await
	}

	/// Computes color information for a document.
	async fn ProvideDocumentColors(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideDocumentColors(self, DocumentURI).await
	}

	/// Computes range formatting edits.
	async fn ProvideDocumentRangeFormattingEdits(
		&self,

		DocumentURI:Url,

		Range:Value,

		OptionsDTO:Value,
	) -> Result<Option<Vec<TextEdit::Struct>>, Error_Common::Enum> {
		FeatureMethods::ProvideDocumentRangeFormattingEdits(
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
		FeatureMethods::ProvideHover(self, DocumentURI, Position).await
	}

	/// Finds reference locations for a position.
	async fn ProvideReferences(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,

		ContextDTO:Value,
	) -> Result<Option<Vec<Location::Struct>>, Error_Common::Enum> {
		FeatureMethods::ProvideReferences(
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
		FeatureMethods::PrepareRename(self, DocumentURI, Position).await
	}

	/// Computes workspace edits for renaming a symbol.
	async fn ProvideRenameEdits(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,

		NewName:String,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideRenameEdits(self, DocumentURI, Position, NewName)
			.await
	}

	/// Lists document symbols (outline).
	async fn ProvideDocumentSymbols(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideDocumentSymbols(self, DocumentURI).await
	}

	/// Searches workspace symbols by query.
	async fn ProvideWorkSpaceSymbols(
		&self,

		Query:String,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideWorkSpaceSymbols(self, Query).await
	}

	/// Computes signature help at a position.
	async fn ProvideSignatureHelp(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideSignatureHelp(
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
		FeatureMethods::ProvideFoldingRanges(self, DocumentURI).await
	}

	/// Computes selection ranges for positions.
	async fn ProvideSelectionRanges(
		&self,

		DocumentURI:Url,

		Positions:Vec<Position::Struct>,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideSelectionRanges(self, DocumentURI, Positions)
			.await
	}

	/// Computes full-document semantic tokens.
	async fn ProvideSemanticTokensFull(
		&self,

		DocumentURI:Url,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideSemanticTokensFull(self, DocumentURI).await
	}

	/// Computes range semantic tokens for a document.
	async fn ProvideDocumentRangeSemanticTokens(
		&self,

		DocumentURI:Url,

		RangeDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideDocumentRangeSemanticTokens(
			self,
			DocumentURI,
			RangeDTO,
		)
		.await
	}

	/// Computes the evaluatable expression at a position.
	async fn ProvideEvaluatableExpression(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideEvaluatableExpression(self, DocumentURI, Position)
			.await
	}

	/// Computes inline values for a viewport range and context.
	async fn ProvideInlineValues(
		&self,

		DocumentURI:Url,

		RangeDTO:Value,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideInlineValues(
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
		FeatureMethods::ProvideInlayHints(self, DocumentURI, Range).await
	}

	/// Establishes the call hierarchy root at a position.
	async fn PrepareCallHierarchy(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::PrepareCallHierarchy(self, DocumentURI, Position).await
	}

	/// Establishes the type hierarchy root at a position.
	async fn PrepareTypeHierarchy(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::PrepareTypeHierarchy(self, DocumentURI, Position).await
	}

	/// Lists supertypes for a type hierarchy item.
	async fn ProvideTypeHierarchySupertypes(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideTypeHierarchySupertypes(self, ItemDTO).await
	}

	/// Lists subtypes for a type hierarchy item.
	async fn ProvideTypeHierarchySubtypes(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideTypeHierarchySubtypes(self, ItemDTO).await
	}

	/// Lists incoming calls for a call hierarchy item.
	async fn ProvideCallHierarchyIncomingCalls(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideCallHierarchyIncomingCalls(self, ItemDTO).await
	}

	/// Lists outgoing calls for a call hierarchy item.
	async fn ProvideCallHierarchyOutgoingCalls(
		&self,

		ItemDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideCallHierarchyOutgoingCalls(self, ItemDTO).await
	}

	/// Computes linked editing ranges at a position.
	async fn ProvideLinkedEditingRanges(
		&self,

		DocumentURI:Url,

		Position:Position::Struct,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideLinkedEditingRanges(self, DocumentURI, Position)
			.await
	}

	/// Computes file decoration for a resource URI.
	async fn ProvideFileDecoration(
		&self,

		ResourceURI:Url,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideFileDecoration(self, ResourceURI).await
	}

	/// Computes inline completion items at a position.
	async fn ProvideInlineCompletionItems(
		&self,

		DocumentURI:Url,

		PositionDTO_:Position::Struct,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideInlineCompletionItems(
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
		FeatureMethods::ProvideOnTypeFormattingEdits(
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
		FeatureMethods::ProvideNewSymbolNames(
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
		FeatureMethods::ProvideStructuralDiff(
			self,
			OriginalURI,
			OriginalVersionDTO,
			ModifiedURI,
			ModifiedVersionDTO,
			ContextDTO,
		)
		.await
	}
}
