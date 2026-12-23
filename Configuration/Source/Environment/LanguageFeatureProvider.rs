//! # LibraryMountain::Environment::LanguageFeatureProvider: language feature provider facade
//!
//! ## Contract
//!
//! - `LanguageFeature::Registry::Trait` for `MountainEnvironment`: the impl
//!   delegates `RegisterProvider` and `UnregisterProvider` to `Registration`
//!   and every LSP feature method to `FeatureMethods`. The language-registry,
//!   inline/mapped-edit, selector-match, syntax-highlighting, status-item and
//!   subscription methods override the trait's provided defaults and delegate
//!   to the inherent `...Impl` helpers, so all of them are reachable through
//!   `Arc<dyn Registry::Trait>`.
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
//!   every scanned extension's `contributes.languages[].id`. `KnownLanguageIds`
//!   is the same synchronous registry view and `NotifyLanguageIds` pushes it
//!   to `cocoon-main` as `$acceptLanguageIds` (so the ext host's
//!   `vscode.languages.getLanguages()` reflects the real registry); it is
//!   called after the extension scan, on install/uninstall and on enablement
//!   changes.
//! - `GetEncodedLanguageID` encodes known ids as their 1-based index in the
//!   sorted language list and unknown ids as a stable non-zero hash;
//!   `SetTextDocumentLanguage` updates the open-document mirror and emits
//!   `sky://languages/setDocumentLanguage` plus Cocoon's
//!   `$acceptModelLanguageChanged(uri, languageId)` (the ext host fires
//!   document close/open around the new language id);
//!   `SetLanguageConfiguration` stores the configuration in
//!   `MainThread.Services.LanguageConfigurations` and emits
//!   `sky://language/configure`.
//! - `ProvideInlineEdits` and `ProvideMappedEdits` refuse with the honest
//!   `Error_Common::Enum::NotImplemented` because the compiled extension host
//!   has no `$provideInlineEdits`/`$provideMappedEdits` protocol method
//!   (`ExtHostLanguageFeatures` only implements the provider kinds in the
//!   generated `Provide_Method` table; mapped edits are served through
//!   `ExtHostCodeMapper.$mapCode` from the chat main thread); `Match` scores
//!   a selector through `ProviderRegistrationDTO::MatchesSelector` (1/0);
//!   `ComputeFullSyntaxHighlighting` returns one token covering the whole
//!   source with the default foreground.
//! - `CreateLanguageStatusItem`/`UpdateLanguageStatusItem`/
//!   `DisposeLanguageStatusItem`/`GetLanguageStatusItems` manage the
//!   `MainThread.Services.LanguageStatusItems` registry (handles minted from
//!   `NextLanguageStatusID`); `OnDidChangeLanguageStatus`,
//!   `OnDidChangeSyntaxHighlighting` and `OnDidChangeLanguages` record their
//!   `ListenerHandle` through `SubscriptionProvider`. Syntax-highlighting
//!   changes are delivered out-of-band: a `workbench.colorTheme` update in
//!   `ConfigurationProvider/UpdateValue` sends
//!   `$acceptSyntaxHighlightingThemeChanged` to `cocoon-main` (the ext host
//!   fires `onDidChangeSyntaxHighlighting`), and language registry changes
//!   send `$acceptLanguageIds` as above.
//! - `ProvideDocumentRangesFormattingEdits`, `ProvideColorPresentations`,
//!   `ProvideMultiDocumentHighlights`, `ProvideDocumentOnDropEdits`,
//!   `PrepareDocumentPaste` and `ProvidePasteEdits` route to the matching
//!   registered provider through the exact extHost
//!   `$provideDocumentRangesFormattingEdits`, `$provideColorPresentations`,
//!   `$provideMultiDocumentHighlights`, `$provideDocumentOnDropEdits`,
//!   `$prepareDocumentPaste` and `$providePasteEdits` methods, returning the
//!   provider reply or `None` when no provider answers.
//! - The resolve/release lifecycle (`ProviderRegistered -> ItemProvided ->
//!   ResolveRequested -> Resolved -> Released`) lives in `Lifecycle`; the
//!   resolve-capable `FeatureMethods::Provide*` calls record their extHost
//!   cache id and annotate the reply with `_providerHandle` so
//!   `FeatureMethods::Resolve` can forward `$resolve*`/`$release*` callbacks
//!   by provider handle. Inline-completion lists are tracked per
//!   `(handle, pid)` with the originating request id so
//!   `$handleInlineCompletion*`/`$freeInlineCompletionsList` notifications are
//!   validated before they reach the extension host.
//! - Full-document semantic-token replies are recorded/annotated by
//!   `ProvideSemanticTokensFull` (the reply's `id` is the extHost result id
//!   `$releaseDocumentSemanticTokens` expects); range semantic-token and
//!   hierarchy prepare replies are annotated with `_providerHandle` so Sky can
//!   route release/traversal calls by provider handle. The inherent
//!   `ProvideSemanticTokensFullWithPrevious` /
//!   `ProvideDocumentRangeSemanticTokensWithPrevious` helpers thread the
//!   renderer's string `previousResultId` to Cocoon (full tokens append it as
//!   the extHost's third positional argument); the `Registry::Trait` methods
//!   keep their original arity and pass `None`.
//! - `Metadata::RegistrationMetadata` aggregates the persisted
//!   `ProviderRegistrationDTO.Options` (semantic-token legends, completion /
//!   signature-help / on-type trigger characters, drop/paste mime types and
//!   edit kinds, code-action kinds) and is exposed through the
//!   `language:getRegistrationMetadata` IPC channel. Semantic-token replies
//!   are re-encoded from the provider legend into one process-wide extended
//!   legend (`Metadata::NormalizeSemanticTokenReply`, canonical names first
//!   plus every provider's custom types/modifiers) and carry `_legend` so
//!   Sky's `getLegend()` matches the token data.
//! - Paste/drop file data lives in `DataTransfer`: the provide forwards record
//!   the `fileData` bytes carried by the data-transfer DTO under the minted
//!   request id and release them when the forward settles, so the
//!   `resolvePasteFileData`/`resolveDocumentOnDropFileData` effect arms answer
//!   with the real bytes instead of `null`.
//! - `ProviderLookup::ReconcileLifecycle` prunes lifecycle entries whose
//!   provider handle is no longer present in
//!   `ApplicationState.Extension.ProviderRegistration.LanguageProviders` and
//!   `EnsureProvider` self-heals registrations that reached the provider map
//!   through an RPC boundary (gRPC `RegisterProvider`, generic-notification
//!   dispatch, the MainThread registration effects) instead of
//!   `Registration::RegisterProvider`.
//! - `MUST` propagate child errors as `Error_Common::Enum`.
//!
//! ## Limits
//!
//! - Nothing at this level beyond the cancellation-key task-local:
//!   `Registration` owns provider registration, `ProviderLookup` owns provider
//!   matching and `FeatureMethods` owns each LSP operation.
//! - `ProvideDocumentOnDropEdits` and `ProvidePasteEdits` mint a monotonic
//!   request id locally; the file-data resolver only sees bytes that the
//!   renderer embedded in the `fileData.data` field of the data-transfer DTO.
//!   A renderer that omits the bytes (or a file whose `data()` throws) makes
//!   `$resolvePasteFileData`/`$resolveDocumentOnDropFileData` fail explicitly
//!   instead of returning empty content.
//! - Hover release has no renderer hook: the compiled extHost exposes
//!   `$releaseHover` and Mountain forwards `language:releaseHover`, but the
//!   workbench's hover provider has no per-hover dispose (upstream's
//!   `FinalizationRegistry` hook is commented out), so Sky never sends it.
//! - `ComputeFullSyntaxHighlighting` does not run a TextMate grammar engine:
//!   the whole source is one default-foreground token.
//! - Semantic-token re-encoding starts from the canonical legend in
//!   `Metadata::CanonicalTokenTypes`/`CanonicalTokenModifiers` and appends the
//!   provider's custom token types/modifiers to the reply's `_legend` (modifier
//!   bitmasks are 64-bit, so names past bit 63 are dropped). Registration
//!   metadata is read from `ProviderRegistrationDTO.Options`; the camelCase,
//!   snake-case and JSON gRPC `RegisterLanguageProvider` registration paths
//!   now persist the sender's options (the typed gRPC
//!   `RegisterProviderRequest` proto has no options field), so metadata is
//!   only as complete as the payload that supplied it.
//! - `ProvideInlineEdits`/`ProvideMappedEdits` cannot forward: no vanilla
//!   `ExtHostLanguageFeatures` method exists for either provider kind in the
//!   compiled Rest extension host, so Mountain stops sending the
//!   non-existent `$provideInlineEdits`/`$provideMappedEdits` requests and
//!   refuses instead of returning a silent `Ok(None)`. A real mapped-edits
//!   path would adapt the chat `MainThreadCodeMapper` `$mapCode` request shape
//!   and its separate provider-handle registry.
//! - `OnDidChangeLanguageStatus`, `OnDidChangeSyntaxHighlighting` and
//!   `OnDidChangeLanguages` record listener handles in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only; real event
//!   delivery is out-of-band through `$acceptSyntaxHighlightingThemeChanged`
//!   and `$acceptLanguageIds`, not through those listener handles.
//! - `NotifyLanguageIds` is fire-and-forget: when Cocoon is not connected the
//!   notification is dropped and the next registry change (or reconnect)
//!   resends the list.
//!
//! Cohesive mechanism: the Registry::Trait impl delegates to the private child
//! modules; splitting the impl would separate one provider surface.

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
	},
};
use Common::LanguageFeature::Registry::Trait as _;
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use crate::{
	Environment::MountainEnvironment::MountainEnvironment,
	dev_log,
};

tokio::task_local! {
	/// Cancellation request identifier from the `$provide*` wire token for the
	/// provider forward currently running on this task. `None` when the wire
	/// carried no token.
	pub(crate) static ForwardRequestIdentifier: Option<String>;
}

/// Registers and unregisters language providers.
mod Registration;

/// Process-local resolve/release and inline-completion lifecycle state.
pub(crate) mod Lifecycle;

/// Process-local paste/drop file-data cache keyed by request id and data id.
pub(crate) mod DataTransfer;

/// Resolves the matching provider registration for a document and exposes the
/// generated `Water_Generated` surface/row resolution.
pub mod ProviderLookup;

/// Dispatches each LSP feature method to its child module.
pub(crate) mod FeatureMethods;

/// Reads provider registration metadata and re-encodes semantic-token legends.
pub(crate) mod Metadata;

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

	/// Provides full-document semantic tokens, forwarding the renderer's
	/// previous result id string to the matching `SemanticTokens` provider.
	///
	/// The `Registry::Trait` method has no previous-result-id parameter (the
	/// typed gRPC callers cannot supply one), so the JSON IPC and MainThread
	/// effect paths reach this inherent helper instead.
	///
	/// # Errors
	///
	/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
	pub(crate) async fn ProvideSemanticTokensFullWithPrevious(
		&self,

		DocumentURI:Url,

		PreviousResultId:Option<String>,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideSemanticTokensFull(
			self,
			DocumentURI,
			PreviousResultId,
		)
		.await
	}

	/// Provides range semantic tokens, carrying the renderer's previous result
	/// id string for the per-document-range cache invariant.
	///
	/// The compiled extHost `$provideDocumentRangeSemanticTokens(handle,
	/// resource, range, token)` has no previous-result-id parameter, so the
	/// feature method forwards only the range to Cocoon.
	///
	/// # Errors
	///
	/// Propagates provider-lookup and forward failures as `Error_Common::Enum`.
	pub(crate) async fn ProvideDocumentRangeSemanticTokensWithPrevious(
		&self,

		DocumentURI:Url,

		RangeDTO:Value,

		PreviousResultId:Option<String>,
	) -> Result<Option<Value>, Error_Common::Enum> {
		FeatureMethods::ProvideDocumentRangeSemanticTokens(
			self,
			DocumentURI,
			RangeDTO,
			PreviousResultId,
		)
		.await
	}

	/// Returns the known language ids: the builtin baseline merged with every
	/// scanned extension's `contributes.languages[].id`, sorted and
	/// deduplicated.
	pub(crate) fn KnownLanguageIds(&self) -> Vec<String> {
		LanguageIdsOf(&self.ApplicationState.Extension.ScannedExtensions)
	}

	/// Sends `$acceptLanguageIds` to `cocoon-main` with the current language
	/// registry.
	///
	/// Fire-and-forget: a missing extension host or a transport failure is
	/// logged and swallowed so the caller's registry update still succeeds.
	pub(crate) async fn NotifyLanguageIds(&self) {
		let Ids = self.KnownLanguageIds();

		if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),

			"$acceptLanguageIds".to_string(),

			json!({ "ids": Ids }),
		)
		.await
		{
			dev_log!(
				"languages",
				"warn: [LanguageFeatureProvider] $acceptLanguageIds notify \
				 failed: {:?}",
				Error
			);
		}
	}

	/// Returns the numeric language identifier encoded for `LanguageID`.
	///
	/// Known language ids are encoded as their 1-based index in the sorted
	/// `GetLanguages` list; an unknown id gets a stable non-zero hash so the
	/// encoding stays deterministic for the process lifetime.
	async fn GetEncodedLanguageIDImpl(
		&self,

		LanguageID:String,
	) -> Result<u32, Error_Common::Enum> {
		let Languages = self.GetLanguages().await?;

		let Known:Vec<String> = Languages
			.into_iter()
			.filter_map(|Each| Each.as_str().map(str::to_string))
			.collect();

		if let Some(Position) =
			Known.iter().position(|Each| Each == &LanguageID)
		{
			return Ok((Position as u32).saturating_add(1));
		}

		let mut Hasher = std::collections::hash_map::DefaultHasher::new();

		std::hash::Hash::hash(&LanguageID, &mut Hasher);

		let Digest = std::hash::Hasher::finish(&Hasher) as u32;

		Ok(Digest.max(1))
	}

	/// Changes the language identifier of the open document at
	/// `DocumentURI`, emits `sky://languages/setDocumentLanguage`, notifies
	/// Cocoon via `$acceptModelLanguageChanged` and returns the updated
	/// document DTO.
	async fn SetTextDocumentLanguageImpl(
		&self,

		DocumentURI:Url,

		LanguageID:String,
	) -> Result<Value, Error_Common::Enum> {
		let Key = DocumentURI.to_string();

		let Documents = &self.ApplicationState.Feature.Documents;

		let Some(mut Document) = Documents.Get(&Key) else {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"DocumentURI".to_string(),
				Reason:format!("Document '{}' is not open", Key),
			});
		};

		let LanguageChanged = Document.LanguageIdentifier != LanguageID;

		Document.LanguageIdentifier = LanguageID.clone();

		Documents.AddOrUpdate(Key.clone(), Document);

		let _ = self.ApplicationHandle.emit(
			SkyEvent::Enum::LanguagesSetDocumentLanguage.AsStr(),
			json!({
				"languageId": LanguageID,
				"uri": Key.clone(),
			}),
		);

		if LanguageChanged {
			crate::Environment::DocumentProvider::Notifications::NotifyModelLanguageChanged(
				self,
				&DocumentURI,
				&LanguageID,
			)
			.await;
		}

		match Documents.Get(&Key) {
			Some(Document) => Document.ToDTO(),

			None => Ok(Value::Null),
		}
	}

	/// Stores the language configuration for `LanguageID` and emits
	/// `sky://language/configure`.
	async fn SetLanguageConfigurationImpl(
		&self,

		LanguageID:String,

		Configuration:Value,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.LanguageConfigurations
			.Insert(LanguageID.clone(), Configuration.clone());

		let _ = self.ApplicationHandle.emit(
			SkyEvent::Enum::LanguageConfigure.AsStr(),
			json!({
				"configuration": Configuration,
				"languageId": LanguageID,
			}),
		);

		Ok(())
	}

	/// Provides inline edits for the range at `DocumentURI`.
	///
	/// Refuses with `NotImplemented`: the compiled extension host exposes no
	/// `$provideInlineEdits` protocol method, so there is no backend to call.
	async fn ProvideInlineEditsImpl(
		&self,

		DocumentURI:Url,

		RangeDTO:Value,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		let _ = (DocumentURI, RangeDTO, ContextDTO);

		Err(Error_Common::Enum::NotImplemented {
			FeatureName:"LanguageFeature::ProvideInlineEdits (no vanilla \
			              ExtHostLanguageFeatures.$provideInlineEdits method \
			              exists in the compiled extension host)"
				.to_string(),
		})
	}

	/// Provides mapped edits for `CodeBlocks` in the document at
	/// `DocumentURI`.
	///
	/// Refuses with `NotImplemented`: mapped edits are served by the chat
	/// `ExtHostCodeMapper.$mapCode` protocol, which has a different request
	/// shape and provider-handle registry, so this provider-kind path cannot
	/// forward.
	async fn ProvideMappedEditsImpl(
		&self,

		DocumentURI:Url,

		CodeBlocks:Vec<String>,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		let _ = (DocumentURI, CodeBlocks, ContextDTO);

		Err(Error_Common::Enum::NotImplemented {
			FeatureName:"LanguageFeature::ProvideMappedEdits (no vanilla \
			              ExtHostLanguageFeatures.$provideMappedEdits method; \
			              mapped edits use ExtHostCodeMapper.$mapCode with its \
			              own handle registry)"
				.to_string(),
		})
	}

	/// Returns the match score of `SelectorDTO` against the document at `URI`
	/// with `LanguageID`.
	async fn MatchImpl(
		&self,

		SelectorDTO:Value,

		URI:Url,

		LanguageID:String,
	) -> Result<u32, Error_Common::Enum> {
		let Registration =
			crate::ApplicationState::DTO::ProviderRegistrationDTO::ProviderRegistrationDTO {
				ExtensionIdentifier:Value::Null,

				Handle:0,

				Options:None,

				ProviderType:ProviderType::Enum::Hover,

				Selector:SelectorDTO,

				SideCarIdentifier:String::new(),
			};

		Ok(if Registration.MatchesSelector(URI.as_str(), &LanguageID) {
			1
		} else {
			0
		})
	}

	/// Computes full-document syntax highlighting for `Source`.
	///
	/// Without a TextMate grammar engine in this host, the source is returned
	/// as one token covering the whole document with the default foreground.
	async fn ComputeFullSyntaxHighlightingImpl(
		&self,

		Source:String,

		LanguageID:String,
	) -> Result<SyntaxHighlighting::Struct, Error_Common::Enum> {
		let _ = LanguageID;

		let Length = Source.encode_utf16().count() as u32;

		let mut Tokens = Vec::new();

		if Length > 0 {
			Tokens.push(SyntaxHighlighting::Token {
				FontStyle:0,

				Foreground:0,

				Length,
			});
		}

		Ok(SyntaxHighlighting::Struct {
			ColorMap:vec!["#d4d4d4".to_string()],

			Tokens,
		})
	}

	/// Creates a language status item and returns its handle.
	async fn CreateLanguageStatusItemImpl(
		&self,

		ID:String,

		SelectorDTO:Value,
	) -> Result<u32, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Handle = State.NextLanguageStatusID.Next() as u32;

		let Item = LanguageStatusItem::Struct {
			AccessibilityInformation:None,

			Busy:false,

			Command:None,

			Detail:None,

			ID,

			Name:None,

			Selector:SelectorDTO,

			Severity:LanguageStatusItem::LanguageStatusSeverity::Information,

			Text:String::new(),
		};

		State.LanguageStatusItems.Insert(
			Handle.to_string(),
			serde_json::to_value(&Item)?,
		);

		Ok(Handle)
	}

	/// Implementation helper for `Registry::Trait::UpdateLanguageStatusItem`.
	///
	/// The extension host assigns its own status-item handles through
	/// `$setLanguageStatus`, so an update inserts the item when the handle is
	/// not present yet and replaces it otherwise.
	async fn UpdateLanguageStatusItemImpl(
		&self,

		Handle:u32,

		Item:LanguageStatusItem::Struct,
	) -> Result<(), Error_Common::Enum> {
		let Serialized = serde_json::to_value(&Item)?;

		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.LanguageStatusItems
			.Insert(Handle.to_string(), Serialized);

		Ok(())
	}

	/// Disposes the language status item identified by `Handle`.
	async fn DisposeLanguageStatusItemImpl(
		&self,

		Handle:u32,
	) -> Result<(), Error_Common::Enum> {
		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.LanguageStatusItems
			.Remove(&Handle.to_string());

		Ok(())
	}

	/// Returns every language status item.
	async fn GetLanguageStatusItemsImpl(
		&self,
	) -> Result<Vec<LanguageStatusItem::Struct>, Error_Common::Enum> {
		let Items = self
			.ApplicationState
			.Feature
			.MainThread
			.Services
			.LanguageStatusItems
			.Values();

		let mut Result = Vec::new();

		for Item in Items {
			if let Ok(Parsed) =
				serde_json::from_value::<LanguageStatusItem::Struct>(Item)
			{
				Result.push(Parsed);
			}
		}

		Ok(Result)
	}

	/// Subscribes to language status item changes.
	async fn OnDidChangeLanguageStatusImpl(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"languages.onDidChangeLanguageStatus",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to syntax-highlighting changes.
	async fn OnDidChangeSyntaxHighlightingImpl(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"languages.onDidChangeSyntaxHighlighting",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to language registration changes.
	async fn OnDidChangeLanguagesImpl(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"languages.onDidChangeLanguages",
			ListenerHandle,
		);

		Ok(())
	}
}

/// Builtin language ids every Mountain language registry starts with.
const BuiltinLanguageIds: &[&str] = &[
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
];

/// Returns the known language ids from one scanned-extension collection: the
/// builtin baseline plus every `contributes.languages[].id`, sorted and
/// deduplicated.
pub(crate) fn LanguageIdsOf(
	Scanned:&crate::ApplicationState::State::ExtensionState::ScannedExtensions::ScannedExtensionCollection,
) -> Vec<String> {
	let mut Languages:Vec<String> = BuiltinLanguageIds
		.iter()
		.map(|Text| (*Text).to_string())
		.collect();

	for (_, Extension) in Scanned.ScannedExtensions.range_cloned::<String, _>(..)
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

	Languages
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
		Ok(self
			.KnownLanguageIds()
			.into_iter()
			.map(Value::String)
			.collect())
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
		FeatureMethods::ProvideSemanticTokensFull(self, DocumentURI, None)
			.await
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

	/// Provides multi-range formatting edits through the matching
	/// `DocumentRangeFormatting` provider (trait override of the `Ok(None)`
	/// default).
	async fn ProvideDocumentRangesFormattingEdits(
		&self,

		DocumentURI:Url,

		RangesDTO:Value,

		OptionsDTO:Value,
	) -> Result<Option<Vec<TextEdit::Struct>>, Error_Common::Enum> {
		FeatureMethods::ProvideDocumentRangesFormattingEdits(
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
		FeatureMethods::ProvideColorPresentations(self, DocumentURI, ColorInfoDTO)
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
		FeatureMethods::ProvideMultiDocumentHighlights(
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
		FeatureMethods::ProvideDocumentOnDropEdits(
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
		FeatureMethods::PrepareDocumentPaste(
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
		FeatureMethods::ProvidePasteEdits(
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
	/// compiled extension host has no inline-edits protocol method).
	async fn ProvideInlineEdits(
		&self,

		DocumentURI:Url,

		RangeDTO:Value,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		self.ProvideInlineEditsImpl(DocumentURI, RangeDTO, ContextDTO)
			.await
	}

	/// Provides mapped edits for `CodeBlocks` in the document at
	/// `DocumentURI` (trait override of the `Ok(None)` default; refuses with
	/// `NotImplemented` because mapped edits use the chat
	/// `ExtHostCodeMapper.$mapCode` protocol).
	async fn ProvideMappedEdits(
		&self,

		DocumentURI:Url,

		CodeBlocks:Vec<String>,

		ContextDTO:Value,
	) -> Result<Option<Value>, Error_Common::Enum> {
		self.ProvideMappedEditsImpl(DocumentURI, CodeBlocks, ContextDTO)
			.await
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
		self.ComputeFullSyntaxHighlightingImpl(Source, LanguageID)
			.await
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
