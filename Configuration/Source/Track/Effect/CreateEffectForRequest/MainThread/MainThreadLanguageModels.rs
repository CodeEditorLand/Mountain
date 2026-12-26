//! # CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels: stateful language-model and tool family
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true for the MainThread language-model, tool,
//!   embedding, AI related-information and AI settings-search methods
//!   (`registerLanguageModelProvider`, `onLMProviderChange`,
//!   `tryStartChatRequest`, `reportResponsePart`, `reportResponseDone`,
//!   `cancelLanguageModelChatRequest`, `selectChatModels`, `countTokens`,
//!   `countTokensForInvocation`, `fileIsIgnored`, `registerFileIgnoreProvider`,
//!   `unregisterFileIgnoreProvider`, `registerTool`,
//!   `registerToolWithDefinition`, `unregisterTool`, `invokeTool`,
//!   `acceptToolProgress`, `getTools`, `registerEmbeddingProvider`,
//!   `unregisterEmbeddingProvider`, `computeEmbeddings`,
//!   `registerAiEmbeddingVectorProvider`,
//!   `unregisterAiEmbeddingVectorProvider`,
//!   `registerAiRelatedInformationProvider`,
//!   `unregisterAiRelatedInformationProvider`, `getAiRelatedInformation`,
//!   `registerAiSettingsSearchProvider`, `unregisterAiSettingsSearchProvider`,
//!   `handleSearchResult` and the `startAiSettingsSearch` trigger).
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each claimed method, or returns `None`
//!   when the method is not in the set.
//! - `MUST` keep real state in
//!   `ApplicationState.Feature.MainThread.LanguageModels`: providers, tools,
//!   embedding/AI provider registrations, chat requests, streamed response
//!   parts, tool invocations and settings-search results.
//! - `MUST` answer awaited calls with typed values through the
//!   `LanguageModel::Trait` provider: `selectChatModels` returns the ext-host
//!   model identifiers matching the selector (pulled from every registered
//!   vendor through `ExtHostChatProvider$provideLanguageModelChatInfo`, which
//!   also fills the ext host's `_localModels` cache), `getTools` returns the
//!   ext-host `$getTools` DTOs (`id`, `displayName`, `modelDescription`,
//!   `inputSchema`, `tags`, `fullReferenceName`, `userDescription`,
//!   `toolReferenceName`, `legacyToolReferenceFullNames`, `source`),
//!   `fileIsIgnored` consults the registered ignored-file entries,
//!   `countTokens` asks the ext host through
//!   `ExtHostChatProvider$provideTokenLength` (falling back to a length-based
//!   estimate) and `countTokensForInvocation` asks
//!   `ExtHostLanguageModelTools$countTokensForInvocation` (falling back to the
//!   estimate); the remaining notifications return `null`.
//! - `MUST` run extension-owned callbacks through Cocoon reverse routes:
//!   `computeEmbeddings` resolves the embedding provider handle for the model
//!   and calls `ExtHostEmbeddings$provideEmbeddings(handle, input, token)`,
//!   returning the ext host's `{ values: number[] }[]` reply unchanged (an
//!   unknown model or a failed reverse call is an explicit `Err`); `invokeTool`
//!   rejects an unknown tool and otherwise calls
//!   `ExtHostLanguageModelTools$invokeTool(dto, token)` and returns its
//!   `LanguageModelToolResult` DTO (a failed reverse call is an explicit
//!   `Err`); `getAiRelatedInformation` calls
//!   `ExtHostAiRelatedInformation$provideAiRelatedInformation(handle, query,
//!   token)` for every registered provider whose `type` is in `types`, filters
//!   each reply by `type` and concatenates the results (no matching provider is
//!   an explicit `Err`). `tryStartChatRequest` hands the request to
//!   `ExtHostChatProvider$startChatRequest`; `reportResponsePart` /
//!   `reportResponseDone` forward to `ExtHostChatProvider$acceptResponsePart` /
//!   `$acceptResponseDone`; `cancelLanguageModelChatRequest` forwards to
//!   `ExtHostChatProvider$cancelLanguageModelChatRequest`; `fileIsIgnored` asks
//!   each registered `ExtHostChatProvider$isFileIgnored` provider first and
//!   falls back to the local pattern decision.
//! - `MUST` keep the chat request state machine `started -> streaming -> done |
//!   errored | cancelled`: `tryStartChatRequest` records `started` before
//!   `$startChatRequest`, `reportResponsePart` appends each part to `Responses`
//!   and moves the request to `streaming`, `reportResponseDone` records
//!   `done`/`errored` with `finishedAt`, and `cancelLanguageModelChatRequest`
//!   records `cancelled` (only while `started`/`streaming`) and notifies the
//!   provider's cancellation token; a late `reportResponseDone` after a cancel
//!   keeps `cancelled` while still delivering the terminal error to the
//!   requester.
//! - `MUST` notify the ext host of model-list and access changes:
//!   `registerLanguageModelProvider` and `onLMProviderChange` send
//!   `ExtHostChatProvider$onChatModelsChange` only when the model-id set
//!   (identifiers pulled through
//!   `ExtHostChatProvider$provideLanguageModelChatInfo`) differs from the last
//!   announced set persisted at `SelectedModels["chatModelIds"]`;
//!   `selectChatModels` sends `ExtHostChatProvider$updateModelAccesslist` for a
//!   requesting extension whose provider extension has a stored internal
//!   authentication session (`__<extension-id>/...`) and records the requester
//!   at `SelectedModels["accessRequesters"]`;
//!   `NotifyAuthenticationAccessChanged::Fn` (called by the authentication
//!   provider when a session is stored/removed) re-sends the access list with
//!   `enabled: true/false` for every recorded requester. Tool
//!   registration/unregistration sends
//!   `ExtHostLanguageModelTools$onDidChangeTools` with the current DTO list so
//!   `ExtHostLanguageModelTools._allTools` stays current after `$getTools`.
//! - `MUST` notify the ext host of embedding-model changes:
//!   `registerEmbeddingProvider` / `unregisterEmbeddingProvider` (and the
//!   `LanguageModel::RegisterEmbeddingsProvider` trait path) recompute the
//!   registered model-id set from `EmbeddingProviders` and send
//!   `ExtHostEmbeddings$acceptEmbeddingModels(models)` only when that set
//!   differs from the last announced set at
//!   `SelectedModels["embeddingModelIds"]`;
//!   `vscode.lm.onDidChangeEmbeddingModels` fires and
//!   `vscode.lm.embeddingModels` reflects the set. State machine:
//!   ProviderRegistered -> ModelsChanged -> Notified; every model-set change
//!   produces exactly one event. The
//!   `LanguageModel::RegisterLanguageModelChatProvider`, `RegisterTool` and
//!   `RegisterToolDefinition` trait paths likewise announce their changes
//!   through the same `$onChatModelsChange` / `$onDidChangeTools`
//!   notifications, and `LanguageModel::SelectChatModels` records
//!   `accessRequesters` and pushes the access list exactly like the
//!   `selectChatModels` effect.
//! - Refuses an empty id by dropping the update (mechanism: `if` guards).
//!
//! ## Limits
//!
//! - Chat-model streaming is forwarded, not buffered in Mountain: the ext host
//!   provider's `$reportResponsePart`/`$reportResponseDone` calls are recorded
//!   and immediately relayed to `$acceptResponsePart`/ `$acceptResponseDone`; a
//!   failed start/part/done reverse call is logged and swallowed (the ext-host
//!   requester then sees its own stream error), while a failed
//!   `computeEmbeddings`/`invokeTool`/`getAiRelatedInformation` call propagates
//!   as the handler's `Err` string. Reverse timeouts are 15 s for the
//!   pull/start/invoke/embedding calls and 5 s for response and ignore queries.
//!   `computeEmbeddings` calls `ExtHostEmbeddings$provideEmbeddings` for a
//!   registered embeddings provider and falls back to
//!   `ExtHostAiEmbeddingVector$provideAiEmbeddingVector(handle, strings)` for a
//!   registered AI embedding-vector provider when no embeddings provider
//!   matches the model, wrapping that route's `number[][]` rows into `{ values:
//!   number[] }[]` so `ExtHostEmbeddings.computeEmbeddings` receives the
//!   `vscode.Embedding[]` shape it expects; `countTokens` is the only caller of
//!   `ExtHostChatProvider$provideTokenLength`.
//! - AI settings search is started by the `startAiSettingsSearch` Track effect
//!   (`{ query, option }` or `[query, option]`), which sends
//!   `ExtHostAiSettingsSearch$startSearch(handle, query, option)` to every
//!   registered settings-search provider; the ext-host progress callback
//!   streams results back through the existing `handleSearchResult` effect into
//!   `SettingsSearchResults`. State machine: ProviderRegistered ->
//!   SearchStarted -> ResultsStreamed, or SearchStarted -> Cancelled (during or
//!   between provider calls) when a `searchId` is cancelled. Sky's
//!   `InstallSearch` bridge wraps the workbench `IAiSettingsSearchService`
//!   (exposed as `__CEL_SERVICES__.AiSettingsSearch` by Rest's
//!   `CELExposeAccessor`): it registers one bridge settings-search provider per
//!   extension provider announced on
//!   `sky://aiSettingsSearch/providerRegistered`/ `providerUnregistered`,
//!   dispatches `startAiSettingsSearch` through `DispatchFrontendCommand` when
//!   the workbench starts a search, and feeds `sky://aiSettingsSearch/result`
//!   payloads back into `IAiSettingsSearchService.handleSearchResult`. The
//!   effect accepts an optional `searchId`, and a `{ cancel: true, searchId }`
//!   dispatch on the same effect records the id in a process-wide cancellation
//!   set so `SettingsSearch::StartAiSettingsSearch::Fn` stops before the next
//!   provider. The cancel dispatch also wakes a per-search `watch` signal that
//!   `SettingsSearch::StartAiSettingsSearch::Fn` passes to Vine's
//!   `SendRequest::Cancellable` for the in-flight
//!   `ExtHostAiSettingsSearch$startSearch` request; Vine sends
//!   `CancelOperation` for that request id and Cocoon's request-scoped
//!   `CancellationTokenStub` fires the ext-host token, so an already running
//!   provider search is cancelled instead of continuing to completion. The
//!   cancellation marker and watch sender are removed when the fan-out
//!   finishes.
//! - `registerAiEmbeddingVectorProvider` follows the ext-host
//!   `$registerAiEmbeddingVectorProvider(model, handle)` wire order and stores
//!   `{ handle, model }` keyed by the handle;
//!   `unregisterAiEmbeddingVectorProvider` removes by handle.
//! - `fileIsIgnored` consults registered ext-host ignored-file providers
//!   through `ExtHostChatProvider$isFileIgnored` and falls back to the local
//!   pattern decision over the stored entries (`uris`/`prefixes`/`extensions`/
//!   `patterns`/`ignoreAll`) when no provider answers `true`.
//! - `countTokens` / `countTokensForInvocation` return the ext-host provider's
//!   token count when the reverse call succeeds and otherwise fall back to a
//!   byte-length estimate, not model tokenizer output.
//! - `$onChatModelsChange` is emitted on provider registration, provider change
//!   notifications and the bare `unregisterProvider` vendor branch owned by
//!   `GenericRequest::Dispatcher` (which removes the provider then calls
//!   `RefreshChatModelSetForEnvironment::Fn`); all three paths deduplicate by
//!   the model-id set. A vendor whose `provideLanguageModelChatInfo` pull fails
//!   is skipped, so its identifiers drop out of the comparison and the next
//!   successful pull re-announces the set.
//! - Chat message and response `data` parts that carry a `VSBuffer` are
//!   base64-encoded on the Cocoon `Relay` side (`EncodeChatBuffers`), stored
//!   and forwarded by this effect unchanged, and revived into real `VSBuffer`
//!   entries inside `SerializableObjectWithBuffers` by the Cocoon `Reverse`
//!   routes (`ExtHostChatProvider$startChatRequest`/`$acceptResponsePart`);
//!   text, thinking, image-url and tool-call parts share the same revival walk.
//!   Mountain verifies the binary envelope before storing or forwarding:
//!   `Values::VerifyChatBinaryParts::Fn` requires every `{ "buffer": "<base64>"
//!   }` value and every string in a `buffers` array to decode as standard
//!   base64, and `tryStartChatRequest`/`reportResponsePart` refuse a malformed
//!   envelope with the JSON path of the bad buffer. The guard checks the
//!   encoding, not the decoded payload semantics (mime type or part kind).
//! - `NotifyAuthenticationAccessChanged::Fn` only knows requesters that called
//!   `selectChatModels`; an extension that never selected models receives no
//!   push entry.
//! - `Models::ChatModels::RefreshChatModelSet::Fn` pulls every registered
//!   vendor's models (`provideLanguageModelChatInfo`) before comparing the
//!   model-id set, so `registerLanguageModelProvider`/`onLMProviderChange`/bare
//!   `unregisterProvider` await those reverse pulls before replying.
//! - Tools registered through the id-only `$registerTool` carry no definition
//!   metadata (the DTO uses the id as `displayName` and an empty
//!   `modelDescription`); `$registerToolWithDefinition` carries the full
//!   ext-host DTO.
//! - Intentional divergence: no `sky://languageModel/*` channel exists, so
//!   provider/model state is not forwarded to the renderer; Sky has no
//!   language-model UI bridge and the workbench LM services read their own
//!   state. Extension callbacks above travel through Cocoon reverse routes
//!   (`ExtHostChatProvider$*`, `ExtHostLanguageModelTools$*`,
//!   `ExtHostEmbeddings$*`, `ExtHostAiRelatedInformation$*`). AI settings
//!   search is the one LM family that pushes `sky://aiSettingsSearch/*` because
//!   `InstallSearch` provides a live Sky listener.
//!
//! ## Schema index
//!
//! - `Matches`: method predicate.
//! - `CreateEffect`: effect constructor.
//! - `NotifyAuthenticationAccessChanged`: model access-list push after an
//!   internal authentication session changes.
//! - `RefreshChatModelSetForEnvironment`: environment-based chat model-set
//!   refresh wrapper.
//! - `RefreshEmbeddingModelSetForEnvironment`: environment-based embedding
//!   model-set refresh wrapper.
//! - `Models`: chat-model, embedding-model and tool helpers (`ChatModels`,
//!   `Embeddings`, `Tools`).
//! - `SettingsSearch`: AI settings-search fan-out and cancellation state
//!   (`StartAiSettingsSearch`, `ReverseRequestCancellable`, `Cancellation`).
//! - `Values`: chat and embedding payload helpers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Language-model method predicate.
#[path = "MainThreadLanguageModels/Matches.rs"]
pub mod Matches;

/// Language-model effect constructor.
#[path = "MainThreadLanguageModels/CreateEffect.rs"]
pub mod CreateEffect;

/// Model access-list push after an internal auth-session change.
#[path = "MainThreadLanguageModels/NotifyAuthenticationAccessChanged.rs"]
pub mod NotifyAuthenticationAccessChanged;

/// Environment-based chat model-set refresh wrapper.
#[path = "MainThreadLanguageModels/RefreshChatModelSetForEnvironment.rs"]
pub mod RefreshChatModelSetForEnvironment;

/// Environment-based embedding model-set refresh wrapper.
#[path = "MainThreadLanguageModels/RefreshEmbeddingModelSetForEnvironment.rs"]
pub mod RefreshEmbeddingModelSetForEnvironment;

/// Chat-model, embedding-model and tool helpers.
#[path = "MainThreadLanguageModels/Models.rs"]
pub mod Models;

/// AI settings-search fan-out and cancellation state.
#[path = "MainThreadLanguageModels/SettingsSearch.rs"]
pub mod SettingsSearch;

/// Chat and embedding payload helpers.
#[path = "MainThreadLanguageModels/Values.rs"]
pub mod Values;
