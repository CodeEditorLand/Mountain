//! # LibraryMountain::Environment::Language::LanguageFeatureProvider: language feature provider facade
//!
//! ## Contract
//!
//! - `LanguageFeature::Registry::ContractRegistryTrait` for
//!   `MountainEnvironment`: the impl delegates `RegisterProvider` and
//!   `UnregisterProvider` to `Registration` and every LSP feature method to
//!   `FeatureMethods`. The language-registry, inline/mapped-edit,
//!   selector-match, syntax-highlighting, status-item and subscription methods
//!   override the trait's provided defaults and delegate to the inherent
//!   `...Impl` helpers, so all of them are reachable through `Arc<dyn
//!   Registry::ContractRegistryTrait>`.
//! - `ProvideNewSymbolNames` and `ProvideStructuralDiff` are inherent helpers
//!   for the two provider kinds the `Registry::ContractRegistryTrait` contract
//!   does not declare; they delegate to `FeatureMethods` so the
//!   `provideNewSymbolNames`/`provideStructuralDiff` effect arms can dispatch
//!   to the registered provider.
//! - `WithRequestIdentifier(<Option<String>>, <Future>)` binds the `$provide*`
//!   wire's cancellation token as a task-local `ForwardRequestIdentifier` for
//!   the duration of the provider forward; `InvokeProvider` reads it when
//!   registering the watch sender in `LanguageProviderCancellations`, so
//!   `language:cancelRequest` can cancel the in-flight sidecar request.
//! - `GetLanguages` returns a sorted, deduplicated builtin baseline merged with
//!   every scanned extension's `contributes.languages[].id`. `KnownLanguageIDs`
//!   is the same synchronous registry view and `NotifyLanguageIDs` pushes it to
//!   `cocoon-main` as `$acceptLanguageIds` (so the ext host's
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
//!   has no `$provideInlineEdits`/`$provideMappedEdits` protocol method and
//!   Cocoon has no reverse route for either (`ExtHostLanguageFeatures` only
//!   implements the provider kinds in the generated `Provide_Method` table;
//!   both wires are explicitly retired in Cocoon's reverse table, and mapped
//!   edits use the workbench-only `ExtHostCodeMapper.$mapCode` callback with
//!   its own request shape and handle registry); `Match` scores a selector
//!   through `ProviderRegistrationDTO::MatchesSelector` (1/0);
//!   `ComputeFullSyntaxHighlighting` is no longer overridden by Mountain: the
//!   native override/claim was retired so the upstream vanilla extension-host
//!   RPC path reaches the workbench `MainThreadLanguages` original (TextMate
//!   tokenizer + theme colour map). The pre-existing pure-Rust lexer in
//!   `SyntaxHighlighting` remains only as a legacy module and is not wired to
//!   the language-feature effect.
//! - `CreateLanguageStatusItem`/`UpdateLanguageStatusItem`/
//!   `DisposeLanguageStatusItem`/`GetLanguageStatusItems` manage the
//!   `MainThread.Services.LanguageStatusItems` registry (handles minted from
//!   `NextLanguageStatusID`); `OnDidChangeLanguageStatus`,
//!   `OnDidChangeSyntaxHighlighting` and `OnDidChangeLanguages` record their
//!   `ListenerHandle` through `SubscriptionProvider`. Syntax-highlighting
//!   changes are delivered out-of-band: a `workbench.colorTheme` update in
//!   `ConfigurationProvider/UpdateValue` sends
//!   `$acceptSyntaxHighlightingThemeChanged` to `cocoon-main` (the ext host
//!   fires `onDidChangeSyntaxHighlighting`), and language registry changes send
//!   `$acceptLanguageIds` as above.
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
//!   `FeatureMethods::Resolve` can forward `$resolve*`/`$release*` callbacks by
//!   provider handle. Inline-completion lists are tracked per `(handle, pid)`
//!   with the originating request id so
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
//!   the extHost's third positional argument); the
//!   `Registry::ContractRegistryTrait` methods keep their original arity and
//!   pass `None`.
//! - `Metadata::RegistrationMetadata` aggregates the persisted
//!   `ProviderRegistrationDTO.Options` (semantic-token legends, completion /
//!   signature-help / on-type trigger characters, drop/paste mime types and
//!   edit kinds, code-action kinds) and is exposed through the
//!   `language:getRegistrationMetadata` IPC channel. Semantic-token replies are
//!   re-encoded from the provider legend into one process-wide extended legend
//!   (`Metadata::NormalizeSemanticTokenReply`, canonical names first plus every
//!   provider's custom types/modifiers) and carry `_legend` so Sky's
//!   `getLegend()` matches the token data.
//! - Paste/drop file data lives in `DataTransfer`: the provide forwards record
//!   the `fileData` bytes carried by the data-transfer DTO under the minted
//!   request id and release them when the forward settles, so the
//!   `resolvePasteFileData`/`resolveDocumentOnDropFileData` effect arms answer
//!   with the real bytes instead of `null`.
//! - `ProviderLookup::Lookup::ReconcileLifecycle::Fn` prunes lifecycle entries
//!   whose provider handle is no longer present in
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
//!   renderer embedded in the `fileData.data` field of the data-transfer DTO. A
//!   renderer that omits the bytes (or a file whose `data()` throws) makes
//!   `$resolvePasteFileData`/`$resolveDocumentOnDropFileData` fail explicitly
//!   instead of returning empty content.
//! - Hover release has no renderer hook: the compiled extHost exposes
//!   `$releaseHover` and Mountain forwards `language:releaseHover`, but the
//!   workbench's hover provider has no per-hover dispose (upstream's
//!   `FinalizationRegistry` hook is commented out), so Sky never sends it.
//! - `ComputeFullSyntaxHighlighting` is owned upstream by
//!   `vs/workbench/api/browser/mainThreadLanguages.ts`
//!   (`ITextMateTokenizationService`
//!   + `vscode-textmate`); Mountain no longer claims the
//!   `computeFullSyntaxHighlighting`/`tokensAtPosition` effects. The retained
//!   `SyntaxHighlighting` lexer module is not a TextMate engine and is not
//!   called by production language-feature paths.
//! - Semantic-token re-encoding starts from the canonical legend in
//!   `Metadata::CanonicalTokenTypes::Const`/`CanonicalTokenModifiers` and
//!   appends the provider's custom token types/modifiers to the reply's
//!   `_legend` (modifier bitmasks are 64-bit, so names past bit 63 are
//!   dropped). Registration metadata is read from
//!   `ProviderRegistrationDTO.Options`; the camelCase, snake-case and JSON gRPC
//!   `RegisterLanguageProvider` registration paths now persist the sender's
//!   options (the typed gRPC `RegisterProviderRequest` proto has no options
//!   field), so metadata is only as complete as the payload that supplied it.
//! - `ProvideInlineEdits`/`ProvideMappedEdits` cannot forward: no vanilla
//!   `ExtHostLanguageFeatures` method exists for either provider kind in the
//!   compiled Rest extension host, the transport manifest declares no
//!   `Reverse/$provideInlineEdits/Request` or `Reverse/$provideMappedEdits/
//!   Request` route, and Cocoon retires both wires, so Mountain stops sending
//!   the non-existent requests and refuses instead of returning a silent
//!   `Ok(None)`. A real mapped-edits path would first need a Cocoon
//!   `ExtHostCodeMapper$mapCode` reverse route and an adapter for the chat
//!   `MainThreadCodeMapper` `$mapCode` request shape and its separate
//!   `CodeMapperProviders` handle registry.
//! - `OnDidChangeLanguageStatus`, `OnDidChangeSyntaxHighlighting` and
//!   `OnDidChangeLanguages` record listener handles in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only; real event
//!   delivery is out-of-band through `$acceptSyntaxHighlightingThemeChanged`
//!   and `$acceptLanguageIds`, not through those listener handles.
//! - `NotifyLanguageIDs` is fire-and-forget: when Cocoon is not connected the
//!   notification is dropped and the next registry change (or reconnect)
//!   resends the list.
//!
//! Cohesive mechanism: the Registry::ContractRegistryTrait impl delegates to
//! the private child modules; splitting the impl would separate one provider
//! surface.

mod Support;

/// Process-local resolve/release and inline-completion lifecycle state.
pub(crate) mod Lifecycle;

/// Process-local paste/drop file-data cache keyed by request id and data id.
pub(crate) mod DataTransfer;

/// Resolves the matching provider registration for a document and exposes the
/// generated `Surface_Generated` surface/row resolution.
pub mod ProviderLookup;

/// Reads provider registration metadata and re-encodes semantic-token legends.
pub(crate) mod Metadata;

/// Built-in deterministic lexer-based syntax highlighting for
/// `ComputeFullSyntaxHighlighting`.
#[allow(dead_code)]
pub(crate) mod SyntaxHighlighting;

pub mod Contract;

pub mod Methods;

pub mod State;

pub(crate) use Support::FeatureMethods;
