//! # CreateEffectForRequest::MainThread::MainThreadLanguageModels: stateful language-model and tool family
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for the MainThread language-model, tool,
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
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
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
//!   returning the ext host's `number[][]` reply (an unknown model or a failed
//!   reverse call is an explicit `Err`); `invokeTool` rejects an unknown tool
//!   and otherwise calls `ExtHostLanguageModelTools$invokeTool(dto, token)` and
//!   returns its `LanguageModelToolResult` DTO (a failed reverse call is an
//!   explicit `Err`); `getAiRelatedInformation` calls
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
//!   `NotifyAuthenticationAccessChanged` (called by the authentication provider
//!   when a session is stored/removed) re-sends the access list with `enabled:
//!   true/false` for every recorded requester. Tool registration/unregistration
//!   sends `ExtHostLanguageModelTools$onDidChangeTools` with the current DTO
//!   list so `ExtHostLanguageModelTools._allTools` stays current after
//!   `$getTools`.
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
//!   produces exactly one event.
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
//!   matches the model; `countTokens` is the only caller of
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
//!   set so `StartAiSettingsSearch` stops before the next provider. The cancel
//!   dispatch also wakes a per-search `watch` signal that
//!   `StartAiSettingsSearch` passes to Vine's `SendRequest::Cancellable` for
//!   the in-flight `ExtHostAiSettingsSearch$startSearch` request; Vine sends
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
//!   `RefreshChatModelSetForEnvironment`); all three paths deduplicate by the
//!   model-id set. A vendor whose `provideLanguageModelChatInfo` pull fails is
//!   skipped, so its identifiers drop out of the comparison and the next
//!   successful pull re-announces the set.
//! - Chat message and response `data` parts that carry a `VSBuffer` are
//!   base64-encoded on the Cocoon `Relay` side (`EncodeChatBuffers`), stored
//!   and forwarded by this effect unchanged, and revived into real `VSBuffer`
//!   entries inside `SerializableObjectWithBuffers` by the Cocoon `Reverse`
//!   routes (`ExtHostChatProvider$startChatRequest`/`$acceptResponsePart`);
//!   text, thinking, image-url and tool-call parts share the same revival walk.
//!   Mountain verifies the binary envelope before storing or forwarding:
//!   `VerifyChatBinaryParts` requires every `{ "buffer": "<base64>" }` value
//!   and every string in a `buffers` array to decode as standard base64, and
//!   `tryStartChatRequest`/`reportResponsePart` refuse a malformed envelope
//!   with the JSON path of the bad buffer. The guard checks the encoding, not
//!   the decoded payload semantics (mime type or part kind).
//! - `NotifyAuthenticationAccessChanged` only knows requesters that called
//!   `selectChatModels`; an extension that never selected models receives no
//!   push entry.
//! - `RefreshChatModelSet` pulls every registered vendor's models
//!   (`provideLanguageModelChatInfo`) before comparing the model-id set, so
//!   `registerLanguageModelProvider`/`onLMProviderChange`/bare
//!   `unregisterProvider` await those reverse pulls before replying.
//! - Tools registered through the id-only `$registerTool` carry no definition
//!   metadata (the DTO uses the id as `displayName` and an empty
//!   `modelDescription`); `$registerToolWithDefinition` carries the full
//!   ext-host DTO.

use std::{
	collections::{HashMap, HashSet},
	sync::{Arc, Mutex, OnceLock},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use Common::LanguageModel::Trait as _;
use serde_json::{Value, json};
use tauri::{Emitter, Manager, Runtime};
use tokio::sync::watch;
use url::Url;

use crate::{
	ApplicationState::State::FeatureState::MainThreadFeatures::LanguageModelState,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::MappedEffectType::MappedEffect,
	dev_log,
};

/// Reads a handle-ish value (string, number or `{ external/value/path/id }`)
/// into its string form.
fn KeyText(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => Number.to_string(),

		Value::Bool(Flag) => Flag.to_string(),

		Value::Object(Object) => {
			Object
				.get("external")
				.or_else(|| Object.get("value"))
				.or_else(|| Object.get("path"))
				.or_else(|| Object.get("fsPath"))
				.or_else(|| Object.get("id"))
				.or_else(|| Object.get("handle"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		},

		_ => String::new(),
	}
}

/// Reads the positional argument at `Index` as text.
fn KeyAt(Parameters:&Value, Index:usize) -> String {
	KeyText(&Parameters.get(Index).cloned().unwrap_or(Value::Null))
}

/// Reads the positional argument at `Index` as an owned value.
fn ValueAt(Parameters:&Value, Index:usize) -> Value {
	Parameters.get(Index).cloned().unwrap_or(Value::Null)
}

/// Current wall-clock time in milliseconds since the Unix epoch.
fn NowMillis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

/// Sends one reverse request to the extension host with a raw ext-host method
/// name (`ExtHostEmbeddings$provideEmbeddings`, ...) and returns its reply.
async fn ReverseRequest(
	run_time:&Arc<ApplicationRunTime>,

	Method:&str,

	Parameters:Value,

	Timeout:u64,
) -> Result<Value, String> {
	crate::Vine::Client::SendRequest::Fn(
		"cocoon-main",
		Method.to_string(),
		Parameters,
		Timeout,
	)
	.await
	.map_err(|Error| format!("{}: {:?}", Method, Error))
}

/// Sends one reverse request that can be aborted by `CancelSignal`. On cancel
/// Vine returns `RequestCanceled` and sends `CancelOperation` for the wire
/// request id, which fires the request-scoped `CancellationTokenStub` Cocoon
/// passed to the ext host.
async fn ReverseRequestCancellable(
	run_time:&Arc<ApplicationRunTime>,

	Method:&str,

	Parameters:Value,

	Timeout:u64,

	CancelSignal:watch::Receiver<bool>,
) -> Result<Value, String> {
	let _ = run_time;

	Vine::Client::SendRequest::Cancellable::Fn(
		"cocoon-main",
		Method.to_string(),
		Parameters,
		Timeout,
		CancelSignal,
	)
	.await
	.map_err(|Error| format!("{}: {:?}", Method, Error))
}

/// Converts a stored provider handle key into the numeric handle the vanilla
/// ext-host maps expect, keeping the raw text when it is not numeric.
fn HandleValue(Text:&str) -> Value {
	match Text.parse::<u64>() {
		Ok(Number) => json!(Number),

		Err(_) => json!(Text),
	}
}

/// Builds one ext-host `$getTools` / `$onDidChangeTools` DTO from a stored
/// tool registration (`extHostLanguageModelTools.js` reads `id`,
/// `displayName`, `modelDescription`, `inputSchema`, `tags`,
/// `fullReferenceName`, `userDescription`, `toolReferenceName`,
/// `legacyToolReferenceFullNames` and `source`).
fn ToolDtoOf(Entry:&Value) -> Option<Value> {
	let Id = Entry
		.get("id")
		.or_else(|| Entry.get("name"))
		.or_else(|| Entry.get("displayName"))
		.and_then(Value::as_str)
		.unwrap_or("");

	if Id.is_empty() {
		return None;
	}

	let DisplayName =
		Entry.get("displayName").and_then(Value::as_str).unwrap_or(Id);

	let ModelDescription = Entry
		.get("modelDescription")
		.or_else(|| Entry.get("description"))
		.and_then(Value::as_str)
		.unwrap_or("");

	let InputSchema = Entry
		.get("inputSchema")
		.cloned()
		.filter(|Value_| !Value_.is_null())
		.unwrap_or_else(|| json!({}));

	let Tags = Entry
		.get("tags")
		.cloned()
		.filter(|Value_| Value_.is_array())
		.unwrap_or_else(|| json!([]));

	let mut Source = Entry
		.get("source")
		.cloned()
		.unwrap_or_else(|| json!({ "label": "", "type": "extension" }));

	if let Some(Object) = Source.as_object_mut() {
		if Object.get("type").and_then(Value::as_str) == Some("extension")
			&& !Object.contains_key("extensionId")
		{
			Object.insert("extensionId".to_string(), json!({ "value": "" }));
		}
	}

	Some(json!({
		"displayName": DisplayName,
		"fullReferenceName": Entry.get("fullReferenceName").cloned().unwrap_or(Value::Null),
		"id": Id,
		"inputSchema": InputSchema,
		"legacyToolReferenceFullNames": Entry
			.get("legacyToolReferenceFullNames")
			.cloned()
			.unwrap_or_else(|| json!([])),
		"modelDescription": ModelDescription,
		"source": Source,
		"tags": Tags,
		"toolReferenceName": Entry
			.get("toolReferenceName")
			.cloned()
			.unwrap_or(Value::Null),
		"userDescription": Entry
			.get("userDescription")
			.cloned()
			.unwrap_or(Value::Null),
	}))
}

/// Builds the sorted ext-host tool DTO list for the current registry.
fn ToolDtos(State:&LanguageModelState) -> Vec<Value> {
	let mut Tools:Vec<Value> = State
		.Tools
		.Values()
		.into_iter()
		.filter_map(|Entry| ToolDtoOf(&Entry))
		.collect();

	Tools.sort_by(|Left, Right| {
		let LeftID = Left.get("id").and_then(Value::as_str).unwrap_or("");

		let RightID = Right.get("id").and_then(Value::as_str).unwrap_or("");

		LeftID.cmp(RightID)
	});

	Tools
}

/// Serializes one extension identifier the way the ext host's
/// `ExtensionIdentifier` arrives over RPC (`{ value, _lower }`).
fn IdentifierRecord(Id:&str) -> Value {
	json!({ "_lower": Id.to_lowercase(), "value": Id })
}

/// Returns whether Mountain stores an authentication session for the internal
/// language-model auth provider (`__<provider-extension>/...`).
fn HasAuthSession(
	run_time:&Arc<ApplicationRunTime>,

	ProviderExtension:&str,
) -> bool {
	let Prefix = format!("__{}/", ProviderExtension);

	run_time
		.Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.AuthenticationSessions
		.Keys()
		.into_iter()
		.any(|Key| Key.starts_with(&Prefix))
}

/// Notifies the ext host that the chat model list may have changed.
async fn NotifyChatModelsChanged() {
	let _ = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostChatProvider$onChatModelsChange".to_string(),
		Value::Null,
	)
	.await;
}

/// Collects the current ext-host chat model identifiers across every
/// registered vendor (`ExtHostChatProvider$provideLanguageModelChatInfo`).
async fn CollectChatModelIds(run_time:&Arc<ApplicationRunTime>) -> Vec<String> {
	let State = &run_time
		.Environment
		.ApplicationState
		.Feature
		.MainThread
		.LanguageModels;

	let Vendors:Vec<String> = State.Providers.Keys();

	let mut Ids:Vec<String> = Vec::new();

	for VendorKey in Vendors {
		let VendorName = State
			.Providers
			.Get(&VendorKey)
			.and_then(|Entry| {
				Entry.get("vendor").and_then(Value::as_str).map(str::to_string)
			})
			.unwrap_or_else(|| VendorKey.clone());

		let Ok(Answer) = ReverseRequest(
			run_time,
			"ExtHostChatProvider$provideLanguageModelChatInfo",
			json!([VendorName, { "silent": true }]),
			15000,
		)
		.await
		else {
			continue;
		};

		let Some(Models) = Answer.as_array() else {
			continue;
		};

		for Model in Models {
			if let Some(Identifier) =
				Model.get("identifier").and_then(Value::as_str)
			{
				Ids.push(Identifier.to_string());
			}
		}
	}

	Ids.sort();

	Ids.dedup();

	Ids
}

/// Sends `ExtHostChatProvider$onChatModelsChange` only when the model-id set
/// changed, mirroring vanilla `MainThreadLanguageModels`' `equalSets` guard
/// that keeps metadata-only provider re-publishes from spinning listeners.
pub async fn RefreshChatModelSet(run_time:&Arc<ApplicationRunTime>) {
	let State = &run_time
		.Environment
		.ApplicationState
		.Feature
		.MainThread
		.LanguageModels;

	let Ids = CollectChatModelIds(run_time).await;

	let mut Previous:Vec<String> = State
		.SelectedModels
		.Get("chatModelIds")
		.and_then(|Value_| Value_.as_array().cloned())
		.map(|Items| {
			Items.iter().filter_map(Value::as_str).map(str::to_string).collect()
		})
		.unwrap_or_default();

	Previous.sort();

	Previous.dedup();

	if Previous == Ids {
		return;
	}

	State.SelectedModels.Insert("chatModelIds".to_string(), json!(Ids));

	NotifyChatModelsChanged().await;
}

/// Environment-based wrapper for callers that do not hold the managed
/// `ApplicationRunTime` (the generic-request dispatcher's provider
/// unregistration branch).
pub async fn RefreshChatModelSetForEnvironment(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,
) {
	if let Some(RunTime) = Environment
		.ApplicationHandle
		.try_state::<Arc<ApplicationRunTime>>()
		.map(|State| State.inner().clone())
	{
		RefreshChatModelSet(&RunTime).await;
	}
}

/// Collects the registered embedding model identifiers from every
/// `EmbeddingProviders` entry (`model` / `modelId`).
fn CollectEmbeddingModelIds(State:&LanguageModelState) -> Vec<String> {
	let mut Ids:Vec<String> = State
		.EmbeddingProviders
		.Values()
		.into_iter()
		.filter_map(|Entry| {
			Entry
				.get("model")
				.or_else(|| Entry.get("modelId"))
				.and_then(Value::as_str)
				.map(str::to_string)
		})
		.filter(|Model| !Model.is_empty())
		.collect();

	Ids.sort();

	Ids.dedup();

	Ids
}

/// Sends `ExtHostEmbeddings$acceptEmbeddingModels(models)` to the extension
/// host, which replaces its known model set and fires
/// `vscode.lm.onDidChangeEmbeddingModels`.
async fn NotifyEmbeddingModelsChanged(Models:Vec<String>) {
	let _ = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostEmbeddings$acceptEmbeddingModels".to_string(),
		json!([Models]),
	)
	.await;
}

/// Recomputes the embedding-model set and notifies the ext host only when it
/// changed.
///
/// State machine: ProviderRegistered -> ModelsChanged -> Notified; the last
/// announced model-id set is persisted at
/// `SelectedModels["embeddingModelIds"]` so a re-registration that leaves the
/// set unchanged does not spin listeners.
pub async fn RefreshEmbeddingModelSet(run_time:&Arc<ApplicationRunTime>) {
	let State = &run_time
		.Environment
		.ApplicationState
		.Feature
		.MainThread
		.LanguageModels;

	let Ids = CollectEmbeddingModelIds(State);

	let mut Previous:Vec<String> = State
		.SelectedModels
		.Get("embeddingModelIds")
		.and_then(|Value_| Value_.as_array().cloned())
		.map(|Items| {
			Items.iter().filter_map(Value::as_str).map(str::to_string).collect()
		})
		.unwrap_or_default();

	Previous.sort();

	Previous.dedup();

	if Previous == Ids {
		return;
	}

	State
		.SelectedModels
		.Insert("embeddingModelIds".to_string(), json!(Ids.clone()));

	NotifyEmbeddingModelsChanged(Ids).await;
}

/// Environment-based wrapper for callers that do not hold the managed
/// `ApplicationRunTime` (the `LanguageModel::RegisterEmbeddingsProvider`
/// trait path).
pub async fn RefreshEmbeddingModelSetForEnvironment(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,
) {
	if let Some(RunTime) = Environment
		.ApplicationHandle
		.try_state::<Arc<ApplicationRunTime>>()
		.map(|State| State.inner().clone())
	{
		RefreshEmbeddingModelSet(&RunTime).await;
	}
}

/// Starts one AI settings search across every registered settings-search
/// provider by sending
/// `ExtHostAiSettingsSearch$startSearch(handle, query, option, token)`.
///
/// Providers stream results back through the `handleSearchResult` effect into
/// `SettingsSearchResults`; a provider whose reverse call fails is skipped and
/// absent from the returned handle list. State machine: ProviderRegistered ->
/// SearchStarted -> ResultsStreamed. When `SearchID` is supplied, a
/// `startAiSettingsSearch` cancellation dispatch naming the same id stops the
/// fan-out before the next provider is called and wakes the watch signal of
/// the in-flight `$startSearch` request so Vine sends `CancelOperation`.
pub async fn StartAiSettingsSearch(
	run_time:&Arc<ApplicationRunTime>,

	Query:String,

	Option:Value,

	SearchID:Option<String>,
) -> Vec<Value> {
	let State = &run_time
		.Environment
		.ApplicationState
		.Feature
		.MainThread
		.LanguageModels;

	let mut Started:Vec<Value> = Vec::new();

	for Key in State.SettingsSearchProviders.Keys() {
		if let Some(ID) = SearchID.as_deref() {
			if IsSettingsSearchCancelled(ID) {
				dev_log!(
					"mainthread",
					"[MainThreadLanguageModels] AI settings search {} cancelled before provider {}",
					ID,
					Key
				);

				break;
			}
		}

		let Parameters =
			json!([HandleValue(&Key), Query.clone(), Option.clone()]);

		let Outcome = if let Some(ID) = SearchID.as_deref() {
			ReverseRequestCancellable(
				run_time,
				"ExtHostAiSettingsSearch$startSearch",
				Parameters,
				15000,
				SettingsSearchSignal(ID),
			)
			.await
		} else {
			ReverseRequest(
				run_time,
				"ExtHostAiSettingsSearch$startSearch",
				Parameters,
				15000,
			)
			.await
		};

		if Outcome.is_err() {
			if let Some(ID) = SearchID.as_deref() {
				if IsSettingsSearchCancelled(ID) {
					break;
				}
			}

			continue;
		}

		Started.push(HandleValue(&Key));
	}

	if let Some(ID) = SearchID.as_deref() {
		ForgetSettingsSearchCancellation(ID);
	}

	Started
}

/// Process-wide AI settings-search cancellation state: the ids Sky cancelled
/// (which may arrive before the start effect) plus one watch sender per search
/// currently fanning out, so a cancel dispatch can abort the in-flight
/// `$startSearch` request.
struct SettingsSearchState {
	Cancelled:HashSet<String>,

	Signals:HashMap<String, Arc<watch::Sender<bool>>>,
}

static CancelledSettingsSearches:OnceLock<Mutex<SettingsSearchState>> =
	OnceLock::new();

/// Returns the process-wide AI settings-search cancellation state.
fn SettingsSearchStates() -> &'static Mutex<SettingsSearchState> {
	CancelledSettingsSearches.get_or_init(|| {
		Mutex::new(SettingsSearchState {
			Cancelled:HashSet::new(),

			Signals:HashMap::new(),
		})
	})
}

/// Records that the settings search named `SearchID` was cancelled and wakes
/// the watch signal of an in-flight fan-out, if one exists.
fn CancelSettingsSearch(SearchID:&str) {
	if SearchID.is_empty() {
		return;
	}

	if let Ok(mut State) = SettingsSearchStates().lock() {
		State.Cancelled.insert(SearchID.to_string());

		if let Some(Sender) = State.Signals.get(SearchID) {
			let _ = Sender.send(true);
		}
	}
}

/// Returns whether the settings search named `SearchID` was cancelled.
fn IsSettingsSearchCancelled(SearchID:&str) -> bool {
	if SearchID.is_empty() {
		return false;
	}

	SettingsSearchStates()
		.lock()
		.map(|State| State.Cancelled.contains(SearchID))
		.unwrap_or(false)
}

/// Returns a fresh cancel receiver for `SearchID`, creating the search's watch
/// sender when the fan-out starts.
fn SettingsSearchSignal(SearchID:&str) -> watch::Receiver<bool> {
	let Ok(mut State) = SettingsSearchStates().lock() else {
		let (_, Receiver) = watch::channel(false);

		return Receiver;
	};

	let Cancelled = State.Cancelled.contains(SearchID);

	let Sender =
		State.Signals.entry(SearchID.to_string()).or_insert_with(|| {
			let (Sender, _) = watch::channel(Cancelled);

			Arc::new(Sender)
		});

	Sender.subscribe()
}

/// Drops the cancellation marker once the fan-out for `SearchID` finished.
fn ForgetSettingsSearchCancellation(SearchID:&str) {
	if SearchID.is_empty() {
		return;
	}

	if let Ok(mut State) = SettingsSearchStates().lock() {
		State.Cancelled.remove(SearchID);

		State.Signals.remove(SearchID);
	}
}

/// Notifies the ext host of model access-list entries.
async fn NotifyModelAccessChanged(Entries:Vec<Value>) {
	if Entries.is_empty() {
		return;
	}

	let _ = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostChatProvider$updateModelAccesslist".to_string(),
		json!([Entries]),
	)
	.await;
}

/// Re-evaluates the ext-host model access list after an internal
/// authentication session (`__<provider-extension>/...`) changes.
///
/// Called by the authentication provider when a session is stored or removed;
/// sends `ExtHostChatProvider$updateModelAccesslist` with `enabled: true/false`
/// for every extension that selected chat models so revocations reach the
/// ext host even without a new `selectChatModels` call.
pub async fn NotifyAuthenticationAccessChanged(
	Environment:&crate::Environment::MountainEnvironment::MountainEnvironment,

	AuthProviderID:&str,
) {
	let Some(ProviderExtension) = AuthProviderID
		.strip_prefix("__")
		.and_then(|Rest| Rest.split('/').next())
		.filter(|Text| !Text.is_empty())
	else {
		return;
	};

	let State = &Environment.ApplicationState.Feature.MainThread.LanguageModels;

	let Prefix = format!("__{}/", ProviderExtension);

	let Enabled = Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.AuthenticationSessions
		.Keys()
		.into_iter()
		.any(|Key| Key.starts_with(&Prefix));

	let mut Requesters:Vec<String> = State
		.SelectedModels
		.Get("accessRequesters")
		.and_then(|Value_| Value_.as_array().cloned())
		.map(|Items| {
			Items.iter().filter_map(Value::as_str).map(str::to_string).collect()
		})
		.unwrap_or_default();

	// Fallback for a selection made through the trait path (which does not
	// record `accessRequesters`): the last stored selector names its requester.
	if Requesters.is_empty() {
		if let Some(Requester) = State
			.SelectedModels
			.Get("selector")
			.and_then(|Record| {
				Record
					.get("selector")
					.and_then(|Selector| Selector.get("extension"))
					.map(KeyText)
			})
			.filter(|Text| !Text.is_empty())
		{
			Requesters.push(Requester);
		}
	}

	let mut Entries:Vec<Value> = Vec::new();

	for Requester in Requesters {
		if Requester == ProviderExtension {
			continue;
		}

		Entries.push(json!({
			"enabled": Enabled,
			"from": IdentifierRecord(&Requester),
			"to": IdentifierRecord(ProviderExtension),
		}));
	}

	NotifyModelAccessChanged(Entries).await;
}

/// Notifies the ext host of the current tool DTO list.
async fn NotifyToolsChanged(Tools:Vec<Value>) {
	let _ = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		"ExtHostLanguageModelTools$onDidChangeTools".to_string(),
		json!([Tools]),
	)
	.await;
}

/// Estimates a token count from the serialized size of a value.
fn EstimateTokens(Value:&Value) -> u64 {
	let Length = match Value {
		Value::String(Text) => Text.len(),

		_ => Value.to_string().len(),
	};

	((Length / 4) as u64).max(1)
}

/// Extracts an array from a bare array or a `{ value: [...] }` envelope.
fn ArrayOf(Raw:&Value) -> Vec<Value> {
	Raw.get("value")
		.and_then(Value::as_array)
		.cloned()
		.or_else(|| Raw.as_array().cloned())
		.unwrap_or_default()
}

/// Verifies the binary envelope of chat messages and response parts before
/// Mountain stores or forwards them.
///
/// The Cocoon `Relay` encodes every `VSBuffer` as `{ "buffer": "<base64>" }`
/// and may wrap a list in a `buffers` array of base64 strings. This guard walks
/// the value and requires each such string to decode as standard base64, so a
/// malformed envelope is refused at the Mountain boundary with the JSON path
/// of the bad buffer instead of reaching the ext-host revival walk. Plain
/// values without buffer markers pass unchanged.
fn VerifyChatBinaryParts(Raw:&Value, Path:&str) -> Result<(), String> {
	match Raw {
		Value::Array(Items) => {
			for (Index, Item) in Items.iter().enumerate() {
				VerifyChatBinaryParts(Item, &format!("{}[{}]", Path, Index))?;
			}
		},

		Value::Object(Object) => {
			if let Some(Value::String(Encoded)) = Object.get("buffer") {
				STANDARD.decode(Encoded).map_err(|Error| {
					format!("{}: invalid base64 buffer: {}", Path, Error)
				})?;
			}

			if let Some(Value::Array(Buffers)) = Object.get("buffers") {
				for (Index, Buffer) in Buffers.iter().enumerate() {
					if let Value::String(Encoded) = Buffer {
						STANDARD.decode(Encoded).map_err(|Error| {
							format!(
								"{}[{}]: invalid base64 buffer: {}",
								Path, Index, Error
							)
						})?;
					}
				}
			}

			for (Key, Field) in Object {
				VerifyChatBinaryParts(Field, &format!("{}.{}", Path, Key))?;
			}
		},

		_ => {},
	}

	Ok(())
}

/// Parses a URI string or component record into a `Url`.
fn UrlOfValue(Raw:&Value) -> Option<Url> {
	match Raw {
		Value::String(Text) => Url::parse(Text).ok(),

		Value::Object(Object) => {
			if let Some(Text) = Object.get("external").and_then(Value::as_str) {
				if let Ok(Parsed) = Url::parse(Text) {
					return Some(Parsed);
				}
			}

			let Scheme =
				Object.get("scheme").and_then(Value::as_str).unwrap_or("file");

			let Authority =
				Object.get("authority").and_then(Value::as_str).unwrap_or("");

			let Path = Object.get("path").and_then(Value::as_str).unwrap_or("");

			let mut Text = format!("{}://", Scheme);

			if !Authority.is_empty() {
				Text.push_str(Authority);
			}

			if !Path.starts_with('/') && !Path.is_empty() {
				Text.push('/');
			}

			Text.push_str(Path);

			if let Some(Query) = Object.get("query").and_then(Value::as_str) {
				if !Query.is_empty() {
					Text.push('?');

					Text.push_str(Query);
				}
			}

			if let Some(Fragment) =
				Object.get("fragment").and_then(Value::as_str)
			{
				if !Fragment.is_empty() {
					Text.push('#');

					Text.push_str(Fragment);
				}
			}

			Url::parse(&Text).ok()
		},

		_ => None,
	}
}

/// Returns whether `MethodName` belongs to the language-model family.
pub fn Matches(MethodName:&str) -> bool {
	matches!(
		MethodName,
		"registerLanguageModelProvider"
			| "onLMProviderChange"
			| "tryStartChatRequest"
			| "reportResponsePart"
			| "reportResponseDone"
			| "cancelLanguageModelChatRequest"
			| "selectChatModels"
			| "countTokens"
			| "countTokensForInvocation"
			| "fileIsIgnored"
			| "registerFileIgnoreProvider"
			| "unregisterFileIgnoreProvider"
			| "registerTool"
			| "registerToolWithDefinition"
			| "unregisterTool"
			| "invokeTool"
			| "acceptToolProgress"
			| "getTools"
			| "registerEmbeddingProvider"
			| "unregisterEmbeddingProvider"
			| "computeEmbeddings"
			| "registerAiEmbeddingVectorProvider"
			| "unregisterAiEmbeddingVectorProvider"
			| "registerAiRelatedInformationProvider"
			| "unregisterAiRelatedInformationProvider"
			| "getAiRelatedInformation"
			| "registerAiSettingsSearchProvider"
			| "unregisterAiSettingsSearchProvider"
			| "handleSearchResult"
			| "startAiSettingsSearch"
	)
}

/// Builds the language-model effect for `MethodName`, or `None` when not
/// matched.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"registerLanguageModelProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Vendor = KeyAt(&Parameters, 0);

				if !Vendor.is_empty() {
					State.Providers.Insert(
						Vendor.clone(),
						json!({
							"registeredAt": NowMillis(),
							"vendor": Vendor,
						}),
					);

					RefreshChatModelSet(&run_time).await;
				}

				Ok(json!(null))
			})
		},

		"onLMProviderChange" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Vendor = KeyAt(&Parameters, 0);

				State.Providers.UpdateEntry(&Vendor, |Provider| {
					Provider
						.insert("changedAt".to_string(), json!(NowMillis()));
				});

				RefreshChatModelSet(&run_time).await;

				Ok(json!(null))
			})
		},

		"tryStartChatRequest" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let From = ValueAt(&Parameters, 0);

				let ModelID = KeyAt(&Parameters, 1);

				let RequestID = KeyAt(&Parameters, 2);

				let MessagesRaw = ValueAt(&Parameters, 3);

				VerifyChatBinaryParts(&MessagesRaw, "messages").map_err(
					|Error| format!("tryStartChatRequest: {}", Error),
				)?;

				let Messages = ArrayOf(&MessagesRaw);

				let Options = ValueAt(&Parameters, 4);

				if !RequestID.is_empty() {
					State.ChatRequests.Insert(
						RequestID.clone(),
						json!({
							"from": From,
							"messages": Messages.clone(),
							"modelId": ModelID,
							"options": Options,
							"requestId": RequestID,
							"startedAt": NowMillis(),
							"status": "started",
						}),
					);

					// Hand the request to the extension host's model provider:
					// `ExtHostChatProvider.$startChatRequest(modelId,
					// requestId, from, messages, options, token)`;
					// `MessagesRaw` keeps the `{ value, buffers }` envelope
					// when the ext host sent one.
					// The ext host streams parts back through
					// `reportResponsePart`/`reportResponseDone`.
					let Start = ReverseRequest(
						&run_time,
						"ExtHostChatProvider$startChatRequest",
						json!([
							ModelID,
							HandleValue(&RequestID),
							From,
							MessagesRaw,
							Options,
						]),
						15000,
					)
					.await;

					if let Err(Error) = Start {
						State.ChatRequests.UpdateEntry(&RequestID, |Request| {
							Request.insert(
								"error".to_string(),
								json!(Error.clone()),
							);

							Request
								.insert("status".to_string(), json!("errored"));

							Request.insert(
								"finishedAt".to_string(),
								json!(NowMillis()),
							);
						});

						return Err(format!(
							"tryStartChatRequest failed: {}",
							Error
						));
					}
				}

				Ok(json!(null))
			})
		},

		"reportResponsePart" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let RequestID = KeyAt(&Parameters, 0);

				let ChunkRaw = ValueAt(&Parameters, 1);

				VerifyChatBinaryParts(&ChunkRaw, "responsePart").map_err(
					|Error| format!("reportResponsePart: {}", Error),
				)?;

				let Parts = ArrayOf(&ChunkRaw);

				if !RequestID.is_empty() {
					for Part in &Parts {
						State.Responses.Append(RequestID.clone(), Part.clone());
					}

					State.ChatRequests.UpdateEntry(&RequestID, |Request| {
						let Cancelled = Request
							.get("cancelled")
							.and_then(Value::as_bool)
							.unwrap_or(false);

						let Status = Request
							.get("status")
							.and_then(Value::as_str)
							.unwrap_or("");

						let Terminal =
							matches!(Status, "done" | "errored" | "cancelled");

						if !Cancelled && !Terminal {
							Request.insert(
								"status".to_string(),
								json!("streaming"),
							);
						}

						let Count = Request
							.get("partCount")
							.and_then(Value::as_u64)
							.unwrap_or(0)
							+ 1;

						Request.insert("partCount".to_string(), json!(Count));
					});

					// Deliver the chunk to the requesting extension:
					// `ExtHostChatProvider.$acceptResponsePart(requestId,
					// chunk)`; `ChunkRaw` keeps the `{ value, buffers }`
					// envelope when the ext host sent one.
					let _ = ReverseRequest(
						&run_time,
						"ExtHostChatProvider$acceptResponsePart",
						json!([HandleValue(&RequestID), ChunkRaw]),
						5000,
					)
					.await;
				}

				Ok(json!(null))
			})
		},

		"reportResponseDone" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let RequestID = KeyAt(&Parameters, 0);

				let Error = ValueAt(&Parameters, 1);

				if !RequestID.is_empty() {
					let Failed = !Error.is_null();

					let Cancelled = State
						.ChatRequests
						.Get(&RequestID)
						.and_then(|Request| {
							Request.get("cancelled").and_then(Value::as_bool)
						})
						.unwrap_or(false);

					State.ChatRequests.UpdateEntry(&RequestID, |Request| {
						Request.insert(
							"status".to_string(),
							json!(if Cancelled {
								"cancelled"
							} else if Failed {
								"errored"
							} else {
								"done"
							}),
						);

						Request.insert("error".to_string(), Error.clone());

						Request.insert(
							"finishedAt".to_string(),
							json!(NowMillis()),
						);
					});

					// Resolve/reject the requesting extension's stream:
					// `ExtHostChatProvider.$acceptResponseDone(requestId,
					// error)`.
					let _ = ReverseRequest(
						&run_time,
						"ExtHostChatProvider$acceptResponseDone",
						json!([HandleValue(&RequestID), Error]),
						5000,
					)
					.await;
				}

				Ok(json!(null))
			})
		},

		"cancelLanguageModelChatRequest" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let RequestID = KeyAt(&Parameters, 0);

				if !RequestID.is_empty() {
					State.ChatRequests.UpdateEntry(&RequestID, |Request| {
						Request.insert("cancelled".to_string(), json!(true));

						Request.insert(
							"cancelledAt".to_string(),
							json!(NowMillis()),
						);

						if Request
							.get("status")
							.and_then(Value::as_str)
							.is_some_and(|Status| {
								Status == "started" || Status == "streaming"
							}) {
							Request.insert(
								"status".to_string(),
								json!("cancelled"),
							);
						}
					});

					// Cancel the extension-owned provider token:
					// `ExtHostChatProvider.$cancelLanguageModelChatRequest`.
					let _ = crate::Vine::Client::SendNotification::Fn(
						"cocoon-main".to_string(),
						"ExtHostChatProvider$cancelLanguageModelChatRequest"
							.to_string(),
						json!([HandleValue(&RequestID)]),
					)
					.await;
				}

				Ok(json!(null))
			})
		},

		"selectChatModels" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Selector = ValueAt(&Parameters, 0);

				let Vendor = Selector
					.as_str()
					.map(str::to_string)
					.unwrap_or_else(|| {
						Selector
							.get("vendor")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					});

				let WantedID = Selector
					.get("id")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let WantedFamily = Selector
					.get("family")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Requester =
					Selector.get("extension").map(KeyText).unwrap_or_default();

				// Remember every extension that resolved chat models so an
				// authentication session change can push the revoked/restored
				// access list back to the ext host (`$updateModelAccesslist`).
				if !Requester.is_empty() {
					let mut Requesters:Vec<String> = State
						.SelectedModels
						.Get("accessRequesters")
						.and_then(|Value_| Value_.as_array().cloned())
						.map(|Items| {
							Items
								.iter()
								.filter_map(Value::as_str)
								.map(str::to_string)
								.collect()
						})
						.unwrap_or_default();

					if !Requesters.contains(&Requester) {
						Requesters.push(Requester.clone());

						State.SelectedModels.Insert(
							"accessRequesters".to_string(),
							json!(Requesters),
						);
					}
				}

				State.SelectedModels.Insert(
					"selector".to_string(),
					json!({
						"selector": Selector.clone(),
						"selectedAt": NowMillis(),
					}),
				);

				// Ask every registered vendor's ext-host model provider for its
				// models: `ExtHostChatProvider.$provideLanguageModelChatInfo`
				// also fills the ext host's `_localModels` cache, and its
				// `identifier` values are what `$selectChatModels` returns.
				let Vendors:Vec<String> = State
					.Providers
					.Keys()
					.into_iter()
					.filter(|Key| {
						if Vendor.is_empty() {
							return true;
						}

						Key == &Vendor
							|| State
								.Providers
								.Get(Key)
								.and_then(|Entry| {
									Entry
										.get("vendor")
										.and_then(Value::as_str)
										.map(|Text| Text == Vendor.as_str())
								})
								.unwrap_or(false)
					})
					.collect();

				let mut Identifiers:Vec<Value> = Vec::new();

				let mut AccessEntries:Vec<Value> = Vec::new();

				let mut AccessSeen:Vec<String> = Vec::new();

				for VendorKey in Vendors {
					let VendorName = State
						.Providers
						.Get(&VendorKey)
						.and_then(|Entry| {
							Entry
								.get("vendor")
								.and_then(Value::as_str)
								.map(str::to_string)
						})
						.unwrap_or_else(|| VendorKey.clone());

					let Ok(Answer) = ReverseRequest(
						&run_time,
						"ExtHostChatProvider$provideLanguageModelChatInfo",
						json!([VendorName, { "silent": true }]),
						15000,
					)
					.await
					else {
						continue;
					};

					let Some(Models) = Answer.as_array() else {
						continue;
					};

					for Model in Models {
						let Metadata = Model
							.get("metadata")
							.cloned()
							.unwrap_or(Value::Null);

						let ModelID = Metadata
							.get("id")
							.and_then(Value::as_str)
							.unwrap_or("");

						let Family = Metadata
							.get("family")
							.and_then(Value::as_str)
							.unwrap_or("");

						if !WantedID.is_empty() && ModelID != WantedID.as_str()
						{
							continue;
						}

						if !WantedFamily.is_empty()
							&& Family != WantedFamily.as_str()
						{
							continue;
						}

						let Some(Identifier) = Model.get("identifier") else {
							continue;
						};

						if let Some(Text) = Identifier.as_str() {
							State
								.SelectedModels
								.Insert(Text.to_string(), Model.clone());
						}

						// Mirror vanilla MainThreadLanguageModels'
						// `_registerAuthenticationProvider`: an extension
						// with a stored internal auth session may use the
						// provider extension's models.
						if !Requester.is_empty() {
							let ProviderExtension = Metadata
								.get("extension")
								.map(KeyText)
								.unwrap_or_default();

							let HasAuth = Metadata
								.get("auth")
								.map(|Auth| !Auth.is_null())
								.unwrap_or(false);

							if HasAuth
								&& !ProviderExtension.is_empty()
								&& ProviderExtension != Requester
								&& !AccessSeen.contains(&ProviderExtension)
								&& HasAuthSession(&run_time, &ProviderExtension)
							{
								AccessSeen.push(ProviderExtension.clone());

								AccessEntries.push(json!({
									"enabled": true,
									"from": IdentifierRecord(&Requester),
									"to": IdentifierRecord(&ProviderExtension),
								}));
							}
						}

						Identifiers.push(Identifier.clone());
					}
				}

				NotifyModelAccessChanged(AccessEntries).await;

				Ok(Value::Array(Identifiers))
			})
		},

		"countTokens" => {
			effect!(run_time, {
				let ModelID = KeyAt(&Parameters, 0);

				let Input = ValueAt(&Parameters, 1);

				if !ModelID.is_empty() {
					let Text = match &Input {
						Value::String(Text) => Text.clone(),

						_ => Input.to_string(),
					};

					if let Ok(Answer) = ReverseRequest(
						&run_time,
						"ExtHostChatProvider$provideTokenLength",
						json!([ModelID, Text]),
						5000,
					)
					.await
					{
						if let Some(Count) = Answer.as_u64() {
							return Ok(json!(Count));
						}

						if let Some(Count) = Answer.as_f64() {
							return Ok(json!(Count.max(0.0) as u64));
						}
					}
				}

				Ok(json!(EstimateTokens(&Input)))
			})
		},

		"countTokensForInvocation" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let CallID = KeyAt(&Parameters, 0);

				let Input = ValueAt(&Parameters, 1);

				let mut Count = EstimateTokens(&Input);

				if !CallID.is_empty() {
					if let Ok(Answer) = ReverseRequest(
						&run_time,
						"ExtHostLanguageModelTools$countTokensForInvocation",
						json!([CallID.clone(), Input.clone()]),
						5000,
					)
					.await
					{
						if let Some(Value_) = Answer.as_u64() {
							Count = Value_;
						} else if let Some(Value_) = Answer.as_f64() {
							Count = Value_.max(0.0) as u64;
						}
					}

					State.ToolInvocations.UpdateEntry(&CallID, |Invocation| {
						Invocation
							.insert("tokenCount".to_string(), json!(Count));
					});
				}

				Ok(json!(Count))
			})
		},

		"fileIsIgnored" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let URI = KeyAt(&Parameters, 0);

				let UriValue =
					Parameters.get(0).cloned().unwrap_or(Value::Null);

				State.FileIgnoreProviders.Increment("queries");

				State.FileIgnoreProviders.Append(
					"queriedUris",
					json!({ "uri": URI, "at": NowMillis() }),
				);

				// The trait impl asks every registered ext-host ignored-file
				// provider first (`ExtHostChatProvider.$isFileIgnored`) and
				// falls back to the local pattern decision. A URI that cannot
				// be parsed is still offered to the providers verbatim.
				let Ignored = match UrlOfValue(&UriValue) {
					Some(Uri) => {
						run_time
							.Environment
							.IsFileIgnored(Uri)
							.await
							.unwrap_or(false)
					},

					None => {
						let mut Matched = false;

						for Key in State.FileIgnoreProviders.Keys() {
							let IsProvider = State
								.FileIgnoreProviders
								.Get(&Key)
								.and_then(|Entry| Entry.get("handle").cloned())
								.is_some();

							if !IsProvider {
								continue;
							}

							if let Ok(Answer) = ReverseRequest(
								&run_time,
								"ExtHostChatProvider$isFileIgnored",
								json!([HandleValue(&Key), UriValue]),
								5000,
							)
							.await
							{
								if Answer.as_bool() == Some(true) {
									Matched = true;

									break;
								}
							}
						}

						Matched
					},
				};

				Ok(json!(Ignored))
			})
		},

		"registerFileIgnoreProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					let mut Entry = State
						.FileIgnoreProviders
						.Get(&Handle)
						.unwrap_or_else(|| json!({}));

					if let Some(Object) = Entry.as_object_mut() {
						Object.insert(
							"handle".to_string(),
							json!(Handle.clone()),
						);

						Object.insert(
							"registeredAt".to_string(),
							json!(NowMillis()),
						);

						Object.insert(
							"sidecar".to_string(),
							json!("cocoon-main"),
						);

						Object
							.entry("patterns".to_string())
							.or_insert_with(|| json!([]));

						Object
							.entry("uris".to_string())
							.or_insert_with(|| json!([]));

						if let Some(Options) = Parameters.get(1).cloned() {
							if let Some(Source) = Options.as_object() {
								for Key in [
									"patterns",
									"globs",
									"uris",
									"ignoredUris",
									"files",
									"prefixes",
									"paths",
									"extensions",
									"suffixes",
								] {
									if let Some(Value_) = Source.get(Key) {
										Object.insert(
											Key.to_string(),
											Value_.clone(),
										);
									}
								}

								if let Some(Flag) = Source
									.get("ignoreAll")
									.and_then(Value::as_bool)
								{
									Object.insert(
										"ignoreAll".to_string(),
										json!(Flag),
									);
								}
							} else if let Some(Array) = Options.as_array() {
								Object.insert(
									"patterns".to_string(),
									Value::Array(Array.clone()),
								);
							}
						}
					}

					State.FileIgnoreProviders.Insert(Handle, Entry);
				}

				Ok(json!(null))
			})
		},

		"unregisterFileIgnoreProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				State.FileIgnoreProviders.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"registerTool" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let ID = KeyAt(&Parameters, 0);

				let Streaming =
					ValueAt(&Parameters, 1).as_bool().unwrap_or(false);

				if !ID.is_empty() {
					State.Tools.Insert(
						ID.clone(),
						json!({
							"displayName": ID,
							"id": ID,
							"inputSchema": {},
							"registeredAt": NowMillis(),
							"source": { "label": "", "type": "extension" },
							"streaming": Streaming,
						}),
					);

					NotifyToolsChanged(ToolDtos(State)).await;
				}

				Ok(json!(null))
			})
		},

		"registerToolWithDefinition" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let ExtensionID = ValueAt(&Parameters, 0);

				let DTO = ValueAt(&Parameters, 1);

				let Streaming =
					ValueAt(&Parameters, 2).as_bool().unwrap_or(false);

				let ID = DTO
					.get("id")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !ID.is_empty() {
					let mut Entry = DTO;

					if let Some(Object) = Entry.as_object_mut() {
						Object.insert("extensionId".to_string(), ExtensionID);

						Object
							.insert("streaming".to_string(), json!(Streaming));

						Object.insert(
							"registeredAt".to_string(),
							json!(NowMillis()),
						);
					}

					State.Tools.Insert(ID, Entry);

					NotifyToolsChanged(ToolDtos(State)).await;
				}

				Ok(json!(null))
			})
		},

		"unregisterTool" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				State.Tools.Remove(&KeyAt(&Parameters, 0));

				NotifyToolsChanged(ToolDtos(State)).await;

				Ok(json!(null))
			})
		},

		"invokeTool" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Request = ValueAt(&Parameters, 0);

				let ToolID = Request
					.get("toolId")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !State.Tools.Contains(&ToolID) {
					return Err(format!(
						"Unknown language model tool: {}",
						ToolID
					));
				}

				let CallID = Request
					.get("callId")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !CallID.is_empty() {
					State.ToolInvocations.Insert(
						CallID.clone(),

						json!({
							"callId": CallID,
							"chatRequestId": Request.get("chatRequestId").cloned().unwrap_or(Value::Null),
							"knownTool": State.Tools.Contains(&ToolID),
							"parameters": Request.get("parameters").cloned().unwrap_or(Value::Null),
							"startedAt": NowMillis(),
							"status": "invoked",
							"toolId": ToolID,
						}),
					);
				}

				// Run the extension-owned tool handler through Cocoon:
				// `ExtHostLanguageModelTools.$invokeTool(dto, token)` returns
				// the serialized `LanguageModelToolResult` DTO.
				let Result = ReverseRequest(
					&run_time,
					"ExtHostLanguageModelTools$invokeTool",
					json!([Request]),
					15000,
				)
				.await;

				let Answer = match Result {
					Ok(Answer) => Answer,

					Err(Error) => {
						if !CallID.is_empty() {
							State.ToolInvocations.UpdateEntry(
								&CallID,
								|Invocation| {
									Invocation.insert(
										"error".to_string(),
										json!(Error.clone()),
									);

									Invocation.insert(
										"status".to_string(),
										json!("failed"),
									);

									Invocation.insert(
										"finishedAt".to_string(),
										json!(NowMillis()),
									);
								},
							);
						}

						return Err(format!("invokeTool failed: {}", Error));
					},
				};

				if !CallID.is_empty() {
					State.ToolInvocations.UpdateEntry(&CallID, |Invocation| {
						Invocation
							.insert("status".to_string(), json!("completed"));

						Invocation.insert(
							"finishedAt".to_string(),
							json!(NowMillis()),
						);
					});
				}

				Ok(Answer)
			})
		},

		"acceptToolProgress" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let CallID = KeyAt(&Parameters, 0);

				let Progress = ValueAt(&Parameters, 1);

				if !CallID.is_empty() {
					State.ToolInvocations.UpdateEntry(&CallID, |Invocation| {
						Invocation
							.insert("progress".to_string(), Progress.clone());

						Invocation.insert(
							"progressUpdatedAt".to_string(),
							json!(NowMillis()),
						);
					});
				}

				Ok(json!(null))
			})
		},

		"getTools" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				Ok(Value::Array(ToolDtos(State)))
			})
		},

		"registerEmbeddingProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.EmbeddingProviders.Insert(
						Handle.clone(),
						json!({
							"handle": Handle,
							"model": KeyAt(&Parameters, 1),
							"registeredAt": NowMillis(),
						}),
					);

					// ProviderRegistered -> ModelsChanged -> Notified:
					// announce the new embedding-model set to the ext host.
					RefreshEmbeddingModelSet(&run_time).await;
				}

				Ok(json!(null))
			})
		},

		"unregisterEmbeddingProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				State.EmbeddingProviders.Remove(&KeyAt(&Parameters, 0));

				RefreshEmbeddingModelSet(&run_time).await;

				Ok(json!(null))
			})
		},

		"computeEmbeddings" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Model = KeyAt(&Parameters, 0);

				let Input = ArrayOf(&ValueAt(&Parameters, 1));

				// Resolve the registered embedding provider handle for `Model`.
				let mut Handle:Option<String> = None;

				for Key in State.EmbeddingProviders.Keys() {
					let Matches = State
						.EmbeddingProviders
						.Get(&Key)
						.map(|Entry| {
							Entry.get("model").and_then(Value::as_str)
								== Some(Model.as_str())
								|| Entry.get("modelId").and_then(Value::as_str)
									== Some(Model.as_str())
						})
						.unwrap_or(false)
						|| Key == Model;

					if Matches {
						Handle = Some(Key);

						break;
					}
				}

				// Fall back to a registered AI embedding-vector provider
				// (`ExtHostAiEmbeddingVector$provideAiEmbeddingVector`) when
				// no `vscode.lm` embeddings provider matches the model.
				if Handle.is_none() {
					for Key in State.AiEmbeddingVectorProviders.Keys() {
						let Matches = State
							.AiEmbeddingVectorProviders
							.Get(&Key)
							.map(|Entry| {
								Entry.get("model").and_then(Value::as_str)
									== Some(Model.as_str())
							})
							.unwrap_or(false)
							|| Key == Model;

						if Matches {
							let Answer = ReverseRequest(
								&run_time,
								"ExtHostAiEmbeddingVector$provideAiEmbeddingVector",
								json!([HandleValue(&Key), Input.clone()]),
								15000,
							)
							.await
							.map_err(|Error| {
								format!("computeEmbeddings failed: {}", Error)
							})?;

							let Value::Array(Vectors) = Answer else {
								return Err(
									"computeEmbeddings failed: ext host \
									 returned a non-array reply"
										.to_string(),
								);
							};

							State.Embeddings.Insert(
								Model,
								json!({
									"count": Vectors.len(),
									"computedAt": NowMillis(),
									"route": "aiEmbeddingVector",
								}),
							);

							return Ok(Value::Array(Vectors));
						}
					}
				}

				let Some(Handle) = Handle else {
					return Err(format!(
						"computeEmbeddings failed: No embeddings provider \
						 registered with id: {}",
						Model
					));
				};

				// Run the extension-owned provider through Cocoon:
				// `ExtHostEmbeddings.$provideEmbeddings(handle, input, token)`
				// answers the `number[][]` vectors the ext-host
				// `computeEmbeddings` API expects.
				let Answer = ReverseRequest(
					&run_time,
					"ExtHostEmbeddings$provideEmbeddings",
					json!([HandleValue(&Handle), Input]),
					15000,
				)
				.await
				.map_err(|Error| {
					format!("computeEmbeddings failed: {}", Error)
				})?;

				let Value::Array(Vectors) = Answer else {
					return Err("computeEmbeddings failed: ext host returned \
						 a non-array reply"
						.to_string());
				};

				State.Embeddings.Insert(
					Model,
					json!({
						"count": Vectors.len(),
						"computedAt": NowMillis(),
					}),
				);

				Ok(Value::Array(Vectors))
			})
		},

		"registerAiEmbeddingVectorProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				// Ext-host wire order:
				// `$registerAiEmbeddingVectorProvider(model, handle)`.
				let Model = KeyAt(&Parameters, 0);

				let Handle = KeyAt(&Parameters, 1);

				if !Handle.is_empty() {
					State.AiEmbeddingVectorProviders.Insert(
						Handle.clone(),
						json!({
							"handle": Handle,
							"model": Model,
							"registeredAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterAiEmbeddingVectorProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				State.AiEmbeddingVectorProviders.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"registerAiRelatedInformationProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.RelatedInformationProviders.Insert(
						Handle.clone(),
						json!({
							"handle": Handle,
							"registeredAt": NowMillis(),
							"type": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterAiRelatedInformationProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				State
					.RelatedInformationProviders
					.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"getAiRelatedInformation" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Query = ValueAt(&Parameters, 0);

				let TypesRaw = ValueAt(&Parameters, 1);

				let Types:Vec<String> = TypesRaw
					.as_array()
					.map(|Items| Items.iter().map(KeyText).collect())
					.unwrap_or_default();

				State.RelatedInformation.Append(
					"queries",
					json!({
						"query": Query,
						"types": TypesRaw,
					}),
				);

				let Providers = State.RelatedInformationProviders.Keys();

				if Providers.is_empty() {
					return Err("getAiRelatedInformation failed: No related \
						 information providers registered"
						.to_string());
				}

				// Select the providers registered for the requested types
				// (vanilla `AiRelatedInformationService` filters by `type`).
				let mut Selected:Vec<String> = Vec::new();

				for Handle in Providers {
					let ProviderType = State
						.RelatedInformationProviders
						.Get(&Handle)
						.and_then(|Entry| Entry.get("type").cloned())
						.map(|Value_| KeyText(&Value_))
						.unwrap_or_default();

					let Matches = match State
						.RelatedInformationProviders
						.Get(&Handle)
						.and_then(|Entry| Entry.get("type").cloned())
					{
						Some(Value::Array(Items)) => {
							Items.iter().map(KeyText).any(|ItemType| {
								Types.iter().any(|Wanted| Wanted == &ItemType)
							})
						},

						_ => Types.iter().any(|Wanted| Wanted == &ProviderType),
					};

					if Matches {
						Selected.push(Handle);
					}
				}

				if Selected.is_empty() {
					return Err("getAiRelatedInformation failed: No related \
						 information providers registered for the given \
						 types"
						.to_string());
				}

				let mut Results:Vec<Value> = Vec::new();

				for Handle in Selected {
					// A failing provider is skipped, matching vanilla's
					// `Promise.allSettled` + per-provider try/catch.
					let Ok(Answer) = ReverseRequest(
						&run_time,
						"ExtHostAiRelatedInformation$provideAiRelatedInformation",
						json!([HandleValue(&Handle), Query]),
						10000,
					)
					.await
					else {
						continue;
					};

					let Some(Items) = Answer.as_array() else {
						continue;
					};

					for Item in Items {
						let ItemType =
							Item.get("type").map(KeyText).unwrap_or_default();

						if Types.iter().any(|Wanted| Wanted == &ItemType) {
							Results.push(Item.clone());
						}
					}
				}

				Ok(Value::Array(Results))
			})
		},

		"registerAiSettingsSearchProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.SettingsSearchProviders.Insert(
						Handle.clone(),
						json!({ "handle": Handle.clone(), "registeredAt": NowMillis() }),
					);

					let _ = run_time.Environment.ApplicationHandle.emit_to(
						"main",
						"sky://aiSettingsSearch/providerRegistered",
						json!({ "handle": Handle }),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterAiSettingsSearchProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				State.SettingsSearchProviders.Remove(&Handle);

				State.SettingsSearchResults.Remove(&Handle);

				if !Handle.is_empty() {
					let _ = run_time.Environment.ApplicationHandle.emit_to(
						"main",
						"sky://aiSettingsSearch/providerUnregistered",
						json!({ "handle": Handle }),
					);
				}

				Ok(json!(null))
			})
		},

		"handleSearchResult" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State
						.SettingsSearchResults
						.Append(Handle.clone(), ValueAt(&Parameters, 1));

					let _ = run_time.Environment.ApplicationHandle.emit_to(
						"main",
						"sky://aiSettingsSearch/result",
						json!({
							"handle": Handle,
							"result": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"startAiSettingsSearch" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.LanguageModels;

				let SearchID = match &Parameters {
					Value::Object(Object) => {
						Object
							.get("searchId")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					_ => String::new(),
				};

				// Cancellation: Sky reuses the existing
				// `startAiSettingsSearch` effect with `{ cancel: true, searchId
				// }` so no new Track claim is needed. The marker is consulted
				// by `StartAiSettingsSearch` before each provider call.
				let CancelRequested = match &Parameters {
					Value::Object(Object) => {
						Object
							.get("cancel")
							.and_then(Value::as_bool)
							.unwrap_or(false)
					},

					_ => false,
				};

				if CancelRequested {
					CancelSettingsSearch(&SearchID);

					return Ok(json!({
						"cancelled": true,
						"searchId": SearchID,
					}));
				}

				let Query = match &Parameters {
					Value::Object(Object) => {
						Object
							.get("query")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					_ => KeyAt(&Parameters, 0),
				};

				if Query.is_empty() {
					return Err("startAiSettingsSearch failed: missing query"
						.to_string());
				}

				if State.SettingsSearchProviders.Keys().is_empty() {
					return Err(
						"startAiSettingsSearch failed: No settings search \
						 providers registered"
							.to_string(),
					);
				}

				let Option = match &Parameters {
					Value::Object(Object) => {
						Object
							.get("option")
							.or_else(|| Object.get("options"))
							.cloned()
					},

					_ => Parameters.get(1).cloned(),
				}
				.filter(|Value_| !Value_.is_null())
				.unwrap_or_else(
					|| json!({ "embeddingsOnly": false, "limit": 5 }),
				);

				let Started = StartAiSettingsSearch(
					&run_time,
					Query.clone(),
					Option,
					if SearchID.is_empty() {
						None
					} else {
						Some(SearchID.clone())
					},
				)
				.await;

				let _ = run_time.Environment.ApplicationHandle.emit_to(
					"main",
					"sky://aiSettingsSearch/started",
					json!({
						"providers": Started.clone(),
						"query": Query.clone(),
						"searchId": SearchID.clone(),
					}),
				);

				Ok(json!({
					"providers": Started,
					"query": Query,
					"searchId": SearchID,
				}))
			})
		},

		_ => None,
	}
}
