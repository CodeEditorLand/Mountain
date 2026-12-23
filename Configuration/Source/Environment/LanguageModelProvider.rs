//! # LibraryMountain::Environment::LanguageModelProvider: `LanguageModel::Trait`
//!
//! ## Contract
//!
//! - `LanguageModel::Trait` for `MountainEnvironment` over
//!   `ApplicationState.Feature.MainThread.LanguageModels`:
//!   `SelectChatModels` reverse-pulls the real model descriptors from every
//!   registered vendor through
//!   `ExtHostChatProvider$provideLanguageModelChatInfo(vendor, { silent: true })`
//!   and filters them by the selector's `vendor`/`id`/`family`;
//!   `RegisterLanguageModelChatProvider` stores a provider keyed by vendor;
//!   `RegisterTool` and `RegisterToolDefinition`
//!   store tools keyed by tool name; `GetTools` returns the registered
//!   `LanguageModelToolInformation` DTOs; `InvokeTool` rejects an unknown tool
//!   and otherwise records the invocation under a generated call id and
//!   reverse-calls Cocoon `ExtHostLanguageModelTools$invokeTool` with the
//!   `{ toolId, callId, parameters }` DTO, returning the ext host's
//!   `LanguageModelToolResult` DTO; `ComputeEmbeddings` rejects an unknown
//!   embedding model and otherwise reverse-calls Cocoon
//!   `ExtHostEmbeddings$provideEmbeddings(handle, inputs, token)` for the
//!   registered provider handle and returns the real `Vec<Vec<f32>>` vectors;
//!   when no embeddings provider matches the model it falls back to a
//!   registered AI embedding-vector provider through
//!   `ExtHostAiEmbeddingVector$provideAiEmbeddingVector(handle, inputs, token)`;
//!   `RegisterEmbeddingsProvider` stores the provider keyed by handle and
//!   announces the new embedding-model set through
//!   `MainThreadLanguageModels::RefreshEmbeddingModelSetForEnvironment`.
//! - `RegisterLanguageModelProxyProvider`, `RegisterIgnoredFileProvider`,
//!   `RegisterMcpServerDefinitionProvider` store handle/sidecar registrations;
//!   `IsFileIgnored` asks each registered ext-host ignored-file provider through
//!   `ExtHostChatProvider$isFileIgnored(handle, uri, token)` first and falls
//!   back to matching the URI against the registered ignored-file entries'
//!   `uris`/`prefixes`/`extensions`/`patterns` (globset) and `ignoreAll` flag.
//!   `OnDidChangeChatModels` / `OnDidChangeEmbeddingModels` record the
//!   listener handle in `SubscriptionProvider` (bookkeeping only); the live
//!   `onDidChangeChatModels` push is
//!   `ExtHostChatProvider$onChatModelsChange` (deduplicated by model-id set in
//!   `MainThreadLanguageModels::RefreshChatModelSet`), the live
//!   `onDidChangeEmbeddingModels` push is
//!   `ExtHostEmbeddings$acceptEmbeddingModels(models)` (sent by
//!   `MainThreadLanguageModels::RefreshEmbeddingModelSet` on embedding-provider
//!   registration, removal and model change, deduplicated by model-id set;
//!   state machine ProviderRegistered -> ModelsChanged -> Notified), and
//!   `ExtHostChatProvider$updateModelAccesslist` is pushed from
//!   `MainThreadLanguageModels::selectChatModels` and
//!   `NotifyAuthenticationAccessChanged` when an internal authentication
//!   session is created or removed.
//! - Refuses empty vendor/tool/model/provider ids and unknown tools/models
//!   with `InvalidArgument` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `SelectChatModels` skips a vendor whose reverse pull fails or returns a
//!   non-array reply (matching the MainThread `selectChatModels` effect).
//!   `InvokeTool` and `ComputeEmbeddings` run the extension-owned callbacks
//!   through the reverse routes; a missing `ApplicationRunTime`, a transport
//!   failure or a malformed reply is an explicit
//!   `IPCError`/`SerializationError`.
//! - `IsFileIgnored` swallows a failed provider reverse call and continues with
//!   the remaining providers and the local pattern decision; it does not
//!   propagate an ext-host transport failure.
//! - Subscriptions only record listener handles in the reserved
//!   `SubscriptionProvider` registry (bookkeeping only, no delivery); event
//!   delivery uses the existing `sky://` channels and extension-host proxies.
//! - `ComputeEmbeddings`/`InvokeTool`/`IsFileIgnored` are the callers of the
//!   `ExtHostEmbeddings$provideEmbeddings`, `ExtHostLanguageModelTools$invokeTool`
//!   and `ExtHostChatProvider$isFileIgnored` routes; the AI embedding-vector
//!   route (`ExtHostAiEmbeddingVector$provideAiEmbeddingVector`) is called as
//!   the `ComputeEmbeddings`/`computeEmbeddings` fallback for a registered AI
//!   embedding-vector provider, and `provideTokenLength` is called by the
//!   `countTokens` effect in `MainThreadLanguageModels`.
//! - `ExtHostAiSettingsSearch$startSearch` is sent by the
//!   `startAiSettingsSearch` Track effect in `MainThreadLanguageModels` to
//!   every registered settings-search provider; the ext-host progress callback
//!   streams results back through `handleSearchResult`. Sky's `InstallSearch`
//!   bridge registers one workbench settings-search provider and dispatches
//!   `startAiSettingsSearch` through `DispatchFrontendCommand` when the
//!   workbench settings editor searches; it forwards the workbench
//!   cancellation token as a second `startAiSettingsSearch` dispatch with
//!   `{ cancel: true, searchId }`, which `StartAiSettingsSearch` links to the
//!   in-flight `$startSearch` request through Vine's cancellable send.
//! - The bare `unregisterProvider` pruning path in
//!   `RPC/CocoonService/GenericRequest/FileSystem/UnregisterProvider.rs`
//!   removes `EmbeddingProviders` entries without sending
//!   `$acceptEmbeddingModels`; the ext-host disposal path calls the dedicated
//!   `unregisterEmbeddingProvider` effect, which does notify.

use async_trait::async_trait;
use serde_json::{Value, json};
use url::Url;
use uuid::Uuid;

use std::sync::Arc;

use Common::{
	Error::Common as Error_Common,
	LanguageModel,
	LanguageModel::DTO,
};

use super::MountainEnvironment::MountainEnvironment;
use crate::ApplicationState::State::FeatureState::MainThreadFeatures::LanguageModelState;
use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

/// Returns the managed `ApplicationRunTime`, or `None` when it is absent.
fn RuntimeOf(
	Environment:&MountainEnvironment,
) -> Option<Arc<ApplicationRunTime>> {
	Environment
		.ApplicationHandle
		.try_state::<Arc<ApplicationRunTime>>()
		.map(|State| State.inner().clone())
}

/// Sends one reverse request to the extension host with a raw ext-host method
/// name and maps transport failures to `IPCError`.
async fn ReverseRequest(
	Environment:&MountainEnvironment,

	Method:&str,

	Parameters:Value,

	Timeout:u64,
) -> Result<Value, Error_Common::Enum> {
	let Some(RunTime) = RuntimeOf(Environment) else {
		return Err(Error_Common::Enum::IPCError {
			Description:format!(
				"{}: ApplicationRunTime is not managed; cannot reach the \
				 extension host",
				Method
			),
		});
	};

	let _ = RunTime;

	crate::Vine::Client::SendRequest::Fn(
		"cocoon-main",
		Method.to_string(),
		Parameters,
		Timeout,
	)
	.await
	.map_err(|Error| Error_Common::Enum::IPCError {
		Description:format!("{} failed: {:?}", Method, Error),
	})
}

/// Converts a stored provider handle key into the numeric handle the vanilla
/// ext-host maps expect, keeping the raw text when it is not numeric.
fn HandleValue(Text:&str) -> Value {
	match Text.parse::<u64>() {
		Ok(Number) => json!(Number),

		Err(_) => json!(Text),
	}
}

/// Parses a `number[][]` embedding reply into float vectors.
fn VectorsOf(
	Answer:&Value,

	Context:&str,
) -> Result<Vec<Vec<f32>>, Error_Common::Enum> {
	let Value::Array(Rows) = Answer else {
		return Err(Error_Common::Enum::SerializationError {
			Description:format!(
				"{}: ext host returned a non-array reply",
				Context
			),
		});
	};

	let mut Vectors:Vec<Vec<f32>> = Vec::with_capacity(Rows.len());

	for Row in Rows {
		let Some(Values) = Row.as_array() else {
			return Err(Error_Common::Enum::SerializationError {
				Description:format!(
					"{}: ext host returned a non-array vector",
					Context
				),
			});
		};

		let mut Vector = Vec::with_capacity(Values.len());

		for Value_ in Values {
			Vector.push(Value_.as_f64().unwrap_or(0.0) as f32);
		}

		Vectors.push(Vector);
	}

	Ok(Vectors)
}

/// Current wall-clock time in milliseconds since the Unix epoch.
fn NowMillis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

/// Matches `Candidate` against one glob `Pattern`; invalid patterns do not
/// match.
fn PatternMatches(Pattern:&str, Candidate:&str) -> bool {
	match globset::Glob::new(Pattern) {
		Ok(Glob) => Glob.compile_matcher().is_match(Candidate),

		Err(_) => false,
	}
}

/// Returns the string entries of an array-valued field on one ignore entry.
fn StringEntries(Entry:&Value, Field:&str) -> Vec<String> {
	Entry
		.get(Field)
		.and_then(Value::as_array)
		.map(|Items| {
			Items
				.iter()
				.filter_map(Value::as_str)
				.map(str::to_string)
				.collect()
		})
		.unwrap_or_default()
}

/// Returns whether `URI` is ignored by any registered ignored-file entry.
pub(crate) fn IsUriIgnored(State:&LanguageModelState, URI:&Url) -> bool {
	let UriText = URI.as_str();

	let Path = URI.path();

	for Entry in State.FileIgnoreProviders.Values() {
		if Entry
			.get("ignoreAll")
			.and_then(Value::as_bool)
			.unwrap_or(false)
		{
			return true;
		}

		for Field in ["uris", "ignoredUris", "files"] {
			for Candidate in StringEntries(&Entry, Field) {
				if Candidate == UriText || Candidate == Path {
					return true;
				}
			}
		}

		for Field in ["prefixes", "paths"] {
			for Candidate in StringEntries(&Entry, Field) {
				if UriText.starts_with(&Candidate) || Path.starts_with(&Candidate) {
					return true;
				}
			}
		}

		for Field in ["extensions", "suffixes"] {
			for Candidate in StringEntries(&Entry, Field) {
				if Path.ends_with(&Candidate) {
					return true;
				}
			}
		}

		let Patterns:Vec<String> = ["patterns", "globs"]
			.into_iter()
			.flat_map(|Field| StringEntries(&Entry, Field))
			.collect();

		for Pattern in Patterns {
			if PatternMatches(&Pattern, Path) || PatternMatches(&Pattern, UriText) {
				return true;
			}
		}
	}

	false
}

/// Extracts a vendor/id/family selector value.
fn SelectorText(Selector:&Value, Key:&str) -> String {
	Selector
		.get(Key)
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string()
}

#[async_trait]
impl LanguageModel::Trait for MountainEnvironment {
	/// Returns registered chat providers matching `Selector`.
	async fn SelectChatModels(
		&self,

		Selector:Value,
	) -> Result<Vec<Value>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.LanguageModels;

		let Vendor = Selector
			.as_str()
			.map(str::to_string)
			.unwrap_or_else(|| SelectorText(&Selector, "vendor"));

		let ModelID = SelectorText(&Selector, "id");

		let Family = SelectorText(&Selector, "family");

		State.SelectedModels.Insert(
			"selector".to_string(),
			json!({
				"selectedAt": NowMillis(),
				"selector": Selector,
			}),
		);

		let mut Models = Vec::new();

		for VendorKey in State.Providers.Keys() {
			let EntryVendor = State
				.Providers
				.Get(&VendorKey)
				.and_then(|Entry| {
					Entry
						.get("vendor")
						.and_then(Value::as_str)
						.map(str::to_string)
				})
				.unwrap_or_else(|| VendorKey.clone());

			if !Vendor.is_empty()
				&& EntryVendor != Vendor
				&& VendorKey != Vendor
			{
				continue;
			}

			let Ok(Answer) = ReverseRequest(
				self,
				"ExtHostChatProvider$provideLanguageModelChatInfo",
				json!([EntryVendor, { "silent": true }]),
				15000,
			)
			.await
			else {
				continue;
			};

			let Some(Items) = Answer.as_array() else {
				continue;
			};

			for Model in Items {
				let Metadata = Model
					.get("metadata")
					.cloned()
					.unwrap_or(Value::Null);

				let ModelIDText = Metadata
					.get("id")
					.and_then(Value::as_str)
					.unwrap_or("");

				let ModelFamily = Metadata
					.get("family")
					.and_then(Value::as_str)
					.unwrap_or("");

				if !ModelID.is_empty() && ModelIDText != ModelID.as_str() {
					continue;
				}

				if !Family.is_empty() && ModelFamily != Family.as_str() {
					continue;
				}

				if let Some(Identifier) =
					Model.get("identifier").and_then(Value::as_str)
				{
					State
						.SelectedModels
						.Insert(Identifier.to_string(), Model.clone());
				}

				Models.push(Model.clone());
			}
		}

		Ok(Models)
	}

	/// Registers a chat provider for `Vendor`.
	async fn RegisterLanguageModelChatProvider(
		&self,

		Vendor:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		if Vendor.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Vendor".into(),

				Reason:"Language model vendor cannot be empty.".into(),
			});
		}

		let State = &self.ApplicationState.Feature.MainThread.LanguageModels;

		let mut Entry = State
			.Providers
			.Get(&Vendor)
			.unwrap_or_else(|| json!({}));

		if let Some(Object) = Entry.as_object_mut() {
			Object.insert("handle".to_string(), json!(ProviderHandle));

			Object.insert("registeredAt".to_string(), json!(NowMillis()));

			Object.insert("sidecar".to_string(), json!(SideCarIdentifier));

			Object.insert("vendor".to_string(), json!(Vendor));
		}

		State.Providers.Insert(Vendor, Entry);

		Ok(())
	}

	/// Registers a tool by name.
	async fn RegisterTool(
		&self,

		ToolName:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		if ToolName.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ToolName".into(),

				Reason:"Language model tool name cannot be empty.".into(),
			});
		}

		let State = &self.ApplicationState.Feature.MainThread.LanguageModels;

		State.Tools.Insert(
			ToolName.clone(),
			json!({
				"displayName": ToolName,
				"handle": ProviderHandle,
				"id": ToolName,
				"inputSchema": {},
				"registeredAt": NowMillis(),
				"sidecar": SideCarIdentifier,
				"source": { "label": "", "type": "extension" },
				"streaming": false,
			}),
		);

		Ok(())
	}

	/// Invokes a registered tool and records the invocation.
	async fn InvokeTool(
		&self,

		ToolName:String,

		Input:Value,
	) -> Result<Value, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.LanguageModels;

		if !State.Tools.Contains(&ToolName) {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ToolName".into(),

				Reason:format!("Unknown language model tool: {}", ToolName),
			});
		}

		let CallID = Uuid::new_v4().to_string();

		let Request = json!({
			"callId": CallID,
			"parameters": Input.clone(),
			"toolId": ToolName,
		});

		State.ToolInvocations.Insert(
			CallID.clone(),
			json!({
				"callId": CallID,
				"chatRequestId": Value::Null,
				"knownTool": true,
				"parameters": Input,
				"startedAt": NowMillis(),
				"status": "invoked",
				"toolId": ToolName,
			}),
		);

		let Answer = ReverseRequest(
			self,
			"ExtHostLanguageModelTools$invokeTool",
			json!([Request]),
			15000,
		)
		.await;

		match Answer {
			Ok(Result) => {
				State.ToolInvocations.UpdateEntry(&CallID, |Invocation| {
					Invocation.insert(
						"status".to_string(),
						json!("completed"),
					);

					Invocation.insert(
						"finishedAt".to_string(),
						json!(NowMillis()),
					);
				});

				Ok(Result)
			},

			Err(Error) => {
				State.ToolInvocations.UpdateEntry(&CallID, |Invocation| {
					Invocation.insert(
						"error".to_string(),
						json!(format!("{:?}", Error)),
					);

					Invocation.insert(
						"status".to_string(),
						json!("failed"),
					);

					Invocation.insert(
						"finishedAt".to_string(),
						json!(NowMillis()),
					);
				});

				Err(Error)
			},
		}
	}

	/// Computes embeddings for `Inputs` with `ModelID`.
	async fn ComputeEmbeddings(
		&self,

		ModelID:String,

		Inputs:Vec<String>,
	) -> Result<Vec<Vec<f32>>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.LanguageModels;

		let mut Handle:Option<String> = None;

		for Key in State.EmbeddingProviders.Keys() {
			let Matches = State
				.EmbeddingProviders
				.Get(&Key)
				.map(|Entry| {
					Entry.get("model").and_then(Value::as_str)
						== Some(ModelID.as_str())
						|| Entry.get("modelId").and_then(Value::as_str)
							== Some(ModelID.as_str())
				})
				.unwrap_or(false)
				|| Key == ModelID;

			if Matches {
				Handle = Some(Key);

				break;
			}
		}

		// Fall back to a registered AI embedding-vector provider when no
		// `vscode.lm` embeddings provider matches the model.
		if Handle.is_none() {
			for Key in State.AiEmbeddingVectorProviders.Keys() {
				let Matches = State
					.AiEmbeddingVectorProviders
					.Get(&Key)
					.map(|Entry| {
						Entry.get("model").and_then(Value::as_str)
							== Some(ModelID.as_str())
					})
					.unwrap_or(false)
					|| Key == ModelID;

				if Matches {
					let Answer = ReverseRequest(
						self,
						"ExtHostAiEmbeddingVector$provideAiEmbeddingVector",
						json!([HandleValue(&Key), Inputs.clone()]),
						15000,
					)
					.await?;

					let Vectors = VectorsOf(&Answer, "computeEmbeddings")?;

					State.Embeddings.Insert(
						ModelID.clone(),
						json!({
							"count": Vectors.len(),
							"computedAt": NowMillis(),
							"route": "aiEmbeddingVector",
						}),
					);

					return Ok(Vectors);
				}
			}
		}

		let Some(Handle) = Handle else {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ModelID".into(),

				Reason:format!("Unknown embedding model: {}", ModelID),
			});
		};

		let Count = Inputs.len();

		let Answer = ReverseRequest(
			self,
			"ExtHostEmbeddings$provideEmbeddings",
			json!([HandleValue(&Handle), Inputs]),
			15000,
		)
		.await?;

		let Vectors = VectorsOf(&Answer, "computeEmbeddings")?;

		State.Embeddings.Insert(
			ModelID,
			json!({ "count": Count, "computedAt": NowMillis() }),
		);

		Ok(Vectors)
	}

	/// Registers an embeddings provider for `ModelID`.
	async fn RegisterEmbeddingsProvider(
		&self,

		ModelID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		if ModelID.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ModelID".into(),

				Reason:"Embedding model id cannot be empty.".into(),
			});
		}

		let State = &self.ApplicationState.Feature.MainThread.LanguageModels;

		let Key = ProviderHandle.to_string();

		let mut Entry = State
			.EmbeddingProviders
			.Get(&Key)
			.unwrap_or_else(|| json!({}));

		if let Some(Object) = Entry.as_object_mut() {
			Object.insert("handle".to_string(), json!(ProviderHandle));

			Object.insert("model".to_string(), json!(ModelID));

			Object.insert("registeredAt".to_string(), json!(NowMillis()));

			Object.insert("sidecar".to_string(), json!(SideCarIdentifier));
		}

		State.EmbeddingProviders.Insert(Key, Entry);

		// ProviderRegistered -> ModelsChanged -> Notified: announce the new
		// embedding-model set to the extension host.
		crate::Track::Effect::CreateEffectForRequest::MainThread::MainThreadLanguageModels::RefreshEmbeddingModelSetForEnvironment(
			self,
		)
		.await;

		Ok(())
	}

	/// Registers an MCP server-definition provider.
	async fn RegisterMcpServerDefinitionProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		if ProviderID.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ProviderID".into(),

				Reason:"MCP server-definition provider id cannot be empty."
					.into(),
			});
		}

		let State = &self.ApplicationState.Feature.MainThread.LanguageModels;

		State.McpServerDefinitionProviders.Insert(
			ProviderID.clone(),
			json!({
				"handle": ProviderHandle,
				"providerId": ProviderID,
				"registeredAt": NowMillis(),
				"sidecar": SideCarIdentifier,
			}),
		);

		Ok(())
	}

	/// Registers a language-model proxy provider.
	async fn RegisterLanguageModelProxyProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.LanguageModels;

		State.ProxyProviders.Insert(
			ProviderHandle.to_string(),
			json!({
				"handle": ProviderHandle,
				"registeredAt": NowMillis(),
				"sidecar": SideCarIdentifier,
			}),
		);

		Ok(())
	}

	/// Registers an ignored-file provider.
	async fn RegisterIgnoredFileProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.LanguageModels;

		let Key = ProviderHandle.to_string();

		let mut Entry = State
			.FileIgnoreProviders
			.Get(&Key)
			.unwrap_or_else(|| json!({}));

		if let Some(Object) = Entry.as_object_mut() {
			Object.insert("handle".to_string(), json!(ProviderHandle));

			Object.insert("registeredAt".to_string(), json!(NowMillis()));

			Object.insert("sidecar".to_string(), json!(SideCarIdentifier));

			Object
				.entry("patterns".to_string())
				.or_insert_with(|| json!([]));

			Object
				.entry("uris".to_string())
				.or_insert_with(|| json!([]));
		}

		State.FileIgnoreProviders.Insert(Key, Entry);

		Ok(())
	}

	/// Registers a tool with its full definition.
	async fn RegisterToolDefinition(
		&self,

		Definition:DTO::LanguageModelToolDefinition,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		if Definition.Name.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Definition.Name".into(),

				Reason:"Language model tool name cannot be empty.".into(),
			});
		}

		let State = &self.ApplicationState.Feature.MainThread.LanguageModels;

		let Name = Definition.Name.clone();

		let mut Entry = serde_json::to_value(&Definition)?;

		if let Some(Object) = Entry.as_object_mut() {
			Object.insert("handle".to_string(), json!(ProviderHandle));

			Object.insert("registeredAt".to_string(), json!(NowMillis()));

			Object.insert("sidecar".to_string(), json!(SideCarIdentifier));

			Object
				.entry("streaming".to_string())
				.or_insert_with(|| json!(false));
		}

		State.Tools.Insert(Name, Entry);

		Ok(())
	}

	/// Returns every registered tool's information.
	async fn GetTools(
		&self,
	) -> Result<Vec<DTO::LanguageModelToolInformation>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.LanguageModels;

		let mut Tools = Vec::new();

		for Entry in State.Tools.Values() {
			let Name = Entry
				.get("name")
				.or_else(|| Entry.get("id"))
				.or_else(|| Entry.get("displayName"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			if Name.is_empty() {
				continue;
			}

			let Description = Entry
				.get("modelDescription")
				.or_else(|| Entry.get("description"))
				.or_else(|| Entry.get("userDescription"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			let InputSchema = Entry
				.get("inputSchema")
				.cloned()
				.filter(|Value| !Value.is_null());

			let Tags = StringEntries(&Entry, "tags");

			let FullReferenceName = Entry
				.get("fullReferenceName")
				.and_then(Value::as_str)
				.map(str::to_string);

			Tools.push(DTO::LanguageModelToolInformation {
				Description,

				FullReferenceName,

				InputSchema,

				Name,

				Tags,
			});
		}

		Tools.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

		Ok(Tools)
	}

	/// Reports whether `URI` is ignored by the registered ignored-file
	/// providers.
	async fn IsFileIgnored(
		&self,

		URI:Url,
	) -> Result<bool, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.LanguageModels;

		let UriValue = json!({ "external": URI.as_str() });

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
				self,
				"ExtHostChatProvider$isFileIgnored",
				json!([HandleValue(&Key), UriValue.clone()]),
				5000,
			)
			.await
			{
				if Answer.as_bool() == Some(true) {
					return Ok(true);
				}
			}
		}

		Ok(IsUriIgnored(State, &URI))
	}

	/// Subscribes `ListenerHandle` to chat-model changes.
	async fn OnDidChangeChatModels(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"lm.onDidChangeChatModels",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes `ListenerHandle` to embedding-model changes.
	///
	/// The listener handle is recorded in the reserved `SubscriptionProvider`
	/// registry (bookkeeping only); delivery is the
	/// `ExtHostEmbeddings$acceptEmbeddingModels(models)` push sent by
	/// `MainThreadLanguageModels::RefreshEmbeddingModelSet` whenever the
	/// registered embedding-model set changes.
	async fn OnDidChangeEmbeddingModels(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe(
			"lm.onDidChangeEmbeddingModels",
			ListenerHandle,
		);

		Ok(())
	}
}
