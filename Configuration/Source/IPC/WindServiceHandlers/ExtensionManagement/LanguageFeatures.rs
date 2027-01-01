//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::LanguageFeatures: Sky language-feature IPC bridge
//!
//! ## Contract
//!
//! - `Matches(<Command>) -> bool`: true for the `language:provide*` /
//!   `language:prepareRename` channels, the `language:prepare*Hierarchy` /
//!   `language:provide*Hierarchy*` traversal channels, and the lifecycle
//!   resolve/release channels that Sky's Monaco language-feature providers
//!   call; `language:cancelRequest` stays with its own dispatch arm and reads
//!   the payload's `requestId` key, matching what Sky sends and what
//!   `Payload::RequestIDOf` binds around every provider forward.
//! - `Route(<RunTime>, <Command>, <Arguments>) -> Result<Value, String>`: reads
//!   the single object payload from `Arguments[0]`, resolves `uri` and
//!   `position` (`{line, character}` is zero-based, `{lineNumber, column}` is
//!   1-based) into the zero-based `Position::DTOPosition` DTO, and forwards to
//!   the matching `Environment::LanguageFeatureProvider` method. The
//!   FeatureMethods layer converts the DTO to the extension host's 1-based wire
//!   position; the raw forwards build that wire shape themselves through
//!   `WirePosition`.
//! - `MUST` route `language:provideCompletions`, `language:provideHover`,
//!   `language:provideDefinition`, `language:provideTypeDefinition`,
//!   `language:provideDeclaration`, `language:provideImplementation`,
//!   `language:provideReferences`, `language:provideDocumentFormattingEdits`,
//!   `language:provideDocumentRangeFormattingEdits`,
//!   `language:provideDocumentRangesFormattingEdits` and
//!   `language:provideOnTypeFormattingEdits` through
//!   `ProviderLookup::Lookup::ProvideRawValue::Fn` because their extension-host
//!   replies carry `$mid` URI components, the compressed suggest DTO, or the `{
//!   range, text }` formatting edit shape, which the typed
//!   `Common::LanguageFeature` DTOs do not deserialise; hover is raw so the
//!   extHost `canIncreaseVerbosity`/`canDecreaseVerbosity` fields survive, and
//!   `language:provideHover` forwards the payload's `context` object
//!   (`includeDeclaration`, `verbosity`) as the provider's context argument,
//!   defaulting to `{}` when absent. Those raw argument vectors carry
//!   `WirePosition` (`lineNumber`/`column` one-based) and Monaco flat ranges
//!   because they bypass the FeatureMethods conversion.
//!   `language:provideDocumentRangesFormattingEdits` forwards through
//!   `Forward::Request_Method` with the explicit
//!   `$provideDocumentRangesFormattingEdits` method because its provider kind
//!   maps to the single-range method.
//! - `MUST` route `language:provideColorPresentations`,
//!   `language:provideMultiDocumentHighlights`,
//!   `language:provideDocumentOnDropEdits`, `language:prepareDocumentPaste` and
//!   `language:providePasteEdits` to the matching
//!   `Registry::ContractRegistryTrait` method; the drop/paste payloads default
//!   a missing `dataTransfer` to `{ items: [] }`.
//! - `MUST` bind the payload's `requestId` as
//!   `MountainEnvironment::WithRequestIdentifier` around every provider forward
//!   so `language:cancelRequest` can cancel it.
//! - Semantic-token channels forward the renderer's `previousResultId` (a
//!   string) to `ProvideSemanticTokensFullWithPrevious` /
//!   `ProvideDocumentRangeSemanticTokensWithPrevious`. The full-token feature
//!   method appends it as the extHost `$provideDocumentSemanticTokens` third
//!   positional argument (Cocoon coerces the numeric string to the number the
//!   compiled extHost adapter keys its previous results by); range tokens
//!   forward the normalized range only because the compiled
//!   `$provideDocumentRangeSemanticTokens(handle, resource, range, token)`
//!   takes no previous result id.
//! - `MUST` answer a missing URI or a provider error with `Value::Null` rather
//!   than failing the renderer's provider call; the error is logged under the
//!   `language` tag.
//! - `MUST` answer the six newer channels that Sky's `InstallLanguageFeatures`
//!   bridge calls and the Wind channel enum declares:
//!   `language:provideDocumentRangesFormattingEdits`,
//!   `language:provideColorPresentations`,
//!   `language:provideMultiDocumentHighlights`,
//!   `language:provideDocumentOnDropEdits`, `language:prepareDocumentPaste` and
//!   `language:providePasteEdits`.
//! - `MUST` route the two-phase resolve/release channels by the provider handle
//!   carried in the payload: `language:resolveCompletionItem`,
//!   `language:resolveCodeAction`, `language:resolveInlayHint`,
//!   `language:resolveDocumentLink`, `language:resolveWorkspaceSymbol`,
//!   `language:resolvePasteEdit`, `language:resolveDropEdit`,
//!   `language:resolveCodeLens`, their `language:release*` counterparts, and
//!   the `$releaseHover`/`$releaseSignatureHelp`/
//!   `$releaseDocumentSemanticTokens`/`$releaseCallHierarchy`/
//!   `$releaseTypeHierarchy` notifications. Resolve calls answer the extHost
//!   reply (`Value::Null` when the provider is unknown or answers `null`);
//!   release calls answer `Value::Null`.
//! - `MUST` route the hierarchy channels `language:prepareCallHierarchy`,
//!   `language:provideCallHierarchyIncomingCalls`,
//!   `language:provideCallHierarchyOutgoingCalls`,
//!   `language:prepareTypeHierarchy`, `language:provideTypeHierarchySupertypes`
//!   and `language:provideTypeHierarchySubtypes` to the matching
//!   `Registry::ContractRegistryTrait` method so Sky's workbench hierarchy
//!   providers reach the registered Cocoon provider (the prepare replies are
//!   annotated with `_providerHandle`, and traversal payloads carry `{ handle,
//!   sessionId, itemId }`).
//! - `MUST` reconcile the provider lifecycle against the live
//!   `LanguageProviders` map at the start of every route call so RPC-boundary
//!   registrations/unregistrations cannot leave stale provider, session or
//!   inline-completion entries behind.
//! - `MUST` route the inline-completion lifecycle channels
//!   `language:handleInlineCompletionDidShow`,
//!   `language:handleInlineCompletionPartialAccept`,
//!   `language:handleInlineCompletionEndOfLifetime`,
//!   `language:handleInlineCompletionRejection`,
//!   `language:freeInlineCompletionsList`,
//!   `language:handleInlineCompletionSetCurrentModelId` and
//!   `language:handleInlineCompletionSetProviderOption` as notifications to the
//!   `$handleInlineCompletion*`/`$freeInlineCompletionsList` extHost methods,
//!   validating the list against the recorded `(handle, pid)` state.
//! - `MUST` answer `language:getRegistrationMetadata` with the aggregated
//!   `LanguageFeatureProvider::Metadata::RegistrationMetadata` object
//!   (canonical semantic-token legend, trigger characters, drop/paste mime
//!   types and edit kinds, code-action kinds, and per-provider entries) so
//!   Sky's wildcard providers can expose the real registration metadata.
//! - Refuses an unknown channel with `Err("Method not found: ...")`.
//!
//! ## Limits
//!
//! - Call/type hierarchy and linked-editing channels route here natively from
//!   the generated `LanguageFeatureChannels::Const` key table; the former
//!   duplicate `DispatchMatch` hierarchy/linked-editing arms that forwarded
//!   them to Cocoon were deleted so one route owns every `language:*` channel.
//! - Semantic-token data is re-encoded by
//!   `FeatureMethods::ProvideSemanticTokensFull`/
//!   `ProvideDocumentRangeSemanticTokens` from the provider legend into the
//!   process-wide extended legend (`Metadata::NormalizeSemanticTokenReply`), so
//!   custom types/modifiers round-trip; a token type absent from both legends
//!   still maps to `variable`. Range semantic-token `previousResultId` values
//!   are accepted from the payload but not forwarded (the compiled extHost
//!   range method has no such parameter and always answers result id `0`).
//! - Does not declare `language:provideInlineEdits` or
//!   `language:provideMappedEdits`: the compiled extension host exposes no such
//!   `ExtHostLanguageFeatures` methods, so those provider kinds are refused by
//!   `LanguageFeatureProvider` and no channel can produce a real reply. A
//!   mapped-edits channel would target the chat `ExtHostCodeMapper.$mapCode`
//!   protocol instead.
//! - Resolve/release payloads carry the provider handle explicitly (`handle` or
//!   the item's `_providerHandle`); a missing handle answers `Value::Null`
//!   rather than guessing a provider. Release notifications are
//!   fire-and-forget; delivery failures are logged, not returned.

pub mod Routing;

pub mod Position;

pub mod Payload;
