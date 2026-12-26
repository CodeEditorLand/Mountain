//! # LibraryMountain::Environment::Language::LanguageModelProvider: `LanguageModel::Trait`
//!
//! ## Contract
//!
//! - `LanguageModel::Trait` for `MountainEnvironment` over
//!   `ApplicationState.Feature.MainThread.LanguageModels`: `SelectChatModels`
//!   reverse-pulls the real model descriptors from every registered vendor
//!   through `ExtHostChatProvider$provideLanguageModelChatInfo(vendor, {
//!   silent: true })` and filters them by the selector's
//!   `vendor`/`id`/`family`; `RegisterLanguageModelChatProvider` stores a
//!   provider keyed by vendor; `RegisterTool` and `RegisterToolDefinition`
//!   store tools keyed by tool name; `GetTools` returns the registered
//!   `LanguageModelToolInformation` DTOs; `InvokeTool` rejects an unknown tool
//!   and otherwise records the invocation under a generated call id and
//!   reverse-calls Cocoon `ExtHostLanguageModelTools$invokeTool` with the `{
//!   toolId, callId, parameters }` DTO, returning the ext host's
//!   `LanguageModelToolResult` DTO; `ComputeEmbeddings` rejects an unknown
//!   embedding model and otherwise reverse-calls Cocoon
//!   `ExtHostEmbeddings$provideEmbeddings(handle, inputs, token)` for the
//!   registered provider handle and returns the real `Vec<Vec<f32>>` vectors;
//!   when no embeddings provider matches the model it falls back to a
//!   registered AI embedding-vector provider through
//!   `ExtHostAiEmbeddingVector$provideAiEmbeddingVector(handle, inputs,
//!   token)`; both the `{ values: number[] }[]` embeddings reply and the
//!   `number[][]` AI embedding-vector reply decode into the same float-vector
//!   result; `RegisterEmbeddingsProvider` stores the provider keyed by handle
//!   and announces the new embedding-model set through
//!   `MainThread::Families::MainThreadLanguageModels::RefreshEmbeddingModelSetForEnvironment::Fn`.
//!   The trait registrations mirror their Track effects: registering a chat
//!   provider calls
//!   `MainThread::Families::MainThreadLanguageModels::RefreshChatModelSetForEnvironment::Fn`
//!   (`ExtHostChatProvider$onChatModelsChange`), registering a tool through
//!   either method sends `ExtHostLanguageModelTools$onDidChangeTools` with the
//!   current DTO list, and `SelectChatModels` records every requesting
//!   extension in `SelectedModels["accessRequesters"]` and pushes the same
//!   `ExtHostChatProvider$updateModelAccesslist` entries as the
//!   `selectChatModels` Track effect.
//! - `RegisterLanguageModelProxyProvider`, `RegisterIgnoredFileProvider`,
//!   `RegisterMCPServerDefinitionProvider` store handle/sidecar registrations;
//!   `IsFileIgnored` asks each registered ext-host ignored-file provider
//!   through `ExtHostChatProvider$isFileIgnored(handle, uri, token)` first and
//!   falls back to matching the URI against the registered ignored-file
//!   entries' `uris`/`prefixes`/`extensions`/`patterns` (globset) and
//!   `ignoreAll` flag. `OnDidChangeChatModels` / `OnDidChangeEmbeddingModels`
//!   record the listener handle in `SubscriptionProvider` (bookkeeping only);
//!   the live `onDidChangeChatModels` push is
//!   `ExtHostChatProvider$onChatModelsChange` (deduplicated by model-id set in
//!   `MainThread::Families::MainThreadLanguageModels::Models::ChatModels::RefreshChatModelSet::Fn`),
//!   the live `onDidChangeEmbeddingModels` push is
//!   `ExtHostEmbeddings$acceptEmbeddingModels(models)` (sent by
//!   `MainThread::Families::MainThreadLanguageModels::Models::Embeddings::RefreshEmbeddingModelSet::Fn`
//!   on embedding-provider registration, removal and model change,
//!   deduplicated by model-id set;
//!   state machine ProviderRegistered -> ModelsChanged -> Notified), and
//!   `ExtHostChatProvider$updateModelAccesslist` is pushed from
//!   the `selectChatModels` arm of
//!   `MainThread::Families::MainThreadLanguageModels::CreateEffect::Fn` and
//!   `MainThread::Families::MainThreadLanguageModels::NotifyAuthenticationAccessChanged::Fn`
//!   when an internal authentication session is created or removed.
//! - Refuses empty vendor/tool/model/provider ids and unknown tools/models with
//!   `InvalidArgument` (mechanism: `Result`).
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
//!   `ExtHostEmbeddings$provideEmbeddings`,
//!   `ExtHostLanguageModelTools$invokeTool` and
//!   `ExtHostChatProvider$isFileIgnored` routes; the AI embedding-vector route
//!   (`ExtHostAiEmbeddingVector$provideAiEmbeddingVector`) is called as the
//!   `ComputeEmbeddings`/`computeEmbeddings` fallback for a registered AI
//!   embedding-vector provider, and `provideTokenLength` is called by the
//!   `countTokens` effect in
//!   `MainThread::Families::MainThreadLanguageModels::CreateEffect::Fn`.
//! - `ExtHostAiSettingsSearch$startSearch` is sent by the
//!   `startAiSettingsSearch` Track effect in
//!   `MainThread::Families::MainThreadLanguageModels::CreateEffect::Fn` to
//!   every registered settings-search provider. The protocol is derived from
//!   the Rest proxy, the manifest `Reverse/ExtHostAiSettingsSearch$startSearch/
//!   Request` route and the Water method, and is retained in the provider
//!   catalog through `Provider_Reverse_Request_Wires`; under
//!   `ReactorProviders` the fan-out routes both its cancellable and
//!   non-cancellable branches through `Protocols::Settings_Search_Request`.
//!   The ext-host progress callback
//!   streams results back through `handleSearchResult`. Sky's `InstallSearch`
//!   bridge registers one workbench settings-search provider and dispatches
//!   `startAiSettingsSearch` through `DispatchFrontendCommand` when the
//!   workbench settings editor searches; it forwards the workbench cancellation
//!   token as a second `startAiSettingsSearch` dispatch with `{ cancel: true,
//!   searchId }`, which
//!   `MainThread::Families::MainThreadLanguageModels::SettingsSearch::StartAiSettingsSearch::Fn`
//!   links to the in-flight `$startSearch` request through Vine's cancellable
//!   send.
//! - The bare `unregisterProvider` pruning path in
//!   `RPC/CocoonService/GenericRequest/FileSystem/UnregisterProvider.rs`
//!   removes `EmbeddingProviders` entries and then schedules the detached
//!   embedding model-set refresh through
//!   `Environment::Language::EmbeddingProviderRefresh::Schedule::Fn`, so it
//!   sends `$acceptEmbeddingModels` when the remaining model-id set changed,
//!   just like the ext-host disposal path's dedicated
//!   `unregisterEmbeddingProvider` effect. Outside a Tokio runtime the refresh
//!   is not scheduled (the prune still applies).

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
			.unwrap_or_else(|| SelectorText::Fn(&Selector, "vendor"));

		let ModelID = SelectorText::Fn(&Selector, "id");

		let Family = SelectorText::Fn(&Selector, "family");

		crate::MainThreadWrite!(
			State.SelectedModels,
			Insert(
				"selector".to_string(),
				json!({
					"selectedAt": NowMillis::Fn(),
					"selector": Selector,
				}),
			)
		);

		let Requester = Selector
			.get("extension")
			.map(
				crate::Track::Effect::CreateEffectForRequest::MainThread::Utilities::KeyText::Fn,
			)
			.unwrap_or_default();

		// Remember every extension that resolved chat models so an
		// authentication session change can push the revoked/restored access
		// list back to the ext host (`$updateModelAccesslist`), matching the
		// `selectChatModels` Track effect.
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

				crate::MainThreadWrite!(
					State.SelectedModels,
					Insert("accessRequesters".to_string(), json!(Requesters),)
				);
			}
		}

		let mut Models = Vec::new();

		let mut AccessEntries:Vec<Value> = Vec::new();

		let mut AccessSeen:Vec<String> = Vec::new();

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

			let Ok(Answer) = ReverseRequest::Fn(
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
				let Metadata =
					Model.get("metadata").cloned().unwrap_or(Value::Null);

				let ModelFamily = Metadata
					.get("family")
					.and_then(Value::as_str)
					.unwrap_or("");

				if !ModelID.is_empty()
					&& Metadata.get("id").and_then(Value::as_str).unwrap_or("")
						!= ModelID.as_str()
				{
					continue;
				}

				if !Family.is_empty() && ModelFamily != Family.as_str() {
					continue;
				}

				if let Some(Identifier) =
					Model.get("identifier").and_then(Value::as_str)
				{
					crate::MainThreadWrite!(
						State.SelectedModels,
						Insert(Identifier.to_string(), Model.clone())
					);
				}

				// Mirror vanilla MainThreadLanguageModels'
				// `_registerAuthenticationProvider`: an extension with a
				// stored internal auth session may use the provider
				// extension's models.
				if !Requester.is_empty() {
					let ProviderExtension = Metadata
						.get("extension")
						.map(
							crate::Track::Effect::CreateEffectForRequest::MainThread::Utilities::KeyText::Fn,
						)
						.unwrap_or_default();

					let HasAuth = Metadata
						.get("auth")
						.map(|Auth| !Auth.is_null())
						.unwrap_or(false);

					if HasAuth
						&& !ProviderExtension.is_empty()
						&& ProviderExtension != Requester
						&& !AccessSeen.contains(&ProviderExtension)
					{
						if let Some(RunTime) = RuntimeOf::Fn(self) {
							if crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::ChatModels::HasAuthSession::Fn(
								&RunTime,

								&ProviderExtension,
							) {
								AccessSeen.push(ProviderExtension.clone());

								AccessEntries.push(json!({
									"enabled": true,
									"from": crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::ChatModels::IdentifierRecord::Fn(&Requester),
									"to": crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::ChatModels::IdentifierRecord::Fn(&ProviderExtension),
								}));
							}
						}
					}
				}

				Models.push(Model.clone());
			}
		}

		crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::ChatModels::NotifyModelAccessChanged::Fn(
			AccessEntries,
		)
		.await;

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

		let mut Entry =
			State.Providers.Get(&Vendor).unwrap_or_else(|| json!({}));

		if let Some(Object) = Entry.as_object_mut() {
			Object.insert("handle".to_string(), json!(ProviderHandle));

			Object.insert("registeredAt".to_string(), json!(NowMillis::Fn()));

			Object.insert("sidecar".to_string(), json!(SideCarIdentifier));

			Object.insert("vendor".to_string(), json!(Vendor));
		}

		crate::MainThreadWrite!(State.Providers, Insert(Vendor, Entry));

		// ProviderRegistered -> ModelsChanged -> Notified: announce the new
		// chat-model set to the extension host just like the
		// `registerLanguageModelProvider` Track effect.
		crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::RefreshChatModelSetForEnvironment::Fn(
			self,
		)
		.await;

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

		crate::MainThreadWrite!(
			(&self.ApplicationState.Feature.MainThread.LanguageModels).Tools,
			Insert(
				ToolName.clone(),
				json!({
					"displayName": ToolName,
					"handle": ProviderHandle,
					"id": ToolName,
					"inputSchema": {},
					"registeredAt": NowMillis::Fn(),
					"sidecar": SideCarIdentifier,
					"source": { "label": "", "type": "extension" },
					"streaming": false,
				}),
			)
		);

		crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::Tools::NotifyToolsChanged::Fn(
			crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::Tools::ToolDTOs::Fn(
				&self.ApplicationState.Feature.MainThread.LanguageModels,
			),
		)
		.await;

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

		crate::MainThreadWrite!(
			State.ToolInvocations,
			Insert(
				CallID.clone(),
				json!({
					"callId": CallID,
					"chatRequestId": Value::Null,
					"knownTool": true,
					"parameters": Input,
					"startedAt": NowMillis::Fn(),
					"status": "invoked",
					"toolId": ToolName,
				}),
			)
		);

		match ReverseRequest::Fn(
			self,
			"ExtHostLanguageModelTools$invokeTool",
			json!([Request]),
			15000,
		)
		.await
		{
			Ok(Result) => {
				crate::MainThreadWrite!(
					State.ToolInvocations,
					UpdateEntry(&CallID, |Invocation| {
						Invocation
							.insert("status".to_string(), json!("completed"));

						Invocation.insert(
							"finishedAt".to_string(),
							json!(NowMillis::Fn()),
						);
					})
				);

				Ok(Result)
			},

			Err(Error) => {
				// The reactor command closure owns its captures; format the
				// error before the write so `Err(Error)` can still return it.
				let ErrorForUpdate = format!("{:?}", Error);

				crate::MainThreadWrite!(
					State.ToolInvocations,
					UpdateEntry(&CallID, move |Invocation| {
						Invocation
							.insert("error".to_string(), json!(ErrorForUpdate));

						Invocation
							.insert("status".to_string(), json!("failed"));

						Invocation.insert(
							"finishedAt".to_string(),
							json!(NowMillis::Fn()),
						);
					})
				);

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
					let Answer = ReverseRequest::Fn(
						self,
						"ExtHostAiEmbeddingVector$provideAiEmbeddingVector",
						json!([HandleValue::Fn(&Key), Inputs.clone()]),
						15000,
					)
					.await?;

					let Vectors = VectorsOf::Fn(&Answer, "computeEmbeddings")?;

					crate::MainThreadWrite!(
						State.Embeddings,
						Insert(
							ModelID.clone(),
							json!({
								"computedAt": NowMillis::Fn(),
								"count": Vectors.len(),
								"route": "aiEmbeddingVector",
							}),
						)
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

		let Answer = ReverseRequest::Fn(
			self,
			"ExtHostEmbeddings$provideEmbeddings",
			json!([HandleValue::Fn(&Handle), Inputs]),
			15000,
		)
		.await?;

		let Vectors = VectorsOf::Fn(&Answer, "computeEmbeddings")?;

		crate::MainThreadWrite!(
			State.Embeddings,
			Insert(
				ModelID,
				json!({ "computedAt": NowMillis::Fn(), "count": Count }),
			)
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

		let mut Entry =
			State.EmbeddingProviders.Get(&Key).unwrap_or_else(|| json!({}));

		if let Some(Object) = Entry.as_object_mut() {
			Object.insert("handle".to_string(), json!(ProviderHandle));

			Object.insert("model".to_string(), json!(ModelID));

			Object.insert("registeredAt".to_string(), json!(NowMillis::Fn()));

			Object.insert("sidecar".to_string(), json!(SideCarIdentifier));
		}

		crate::MainThreadWrite!(State.EmbeddingProviders, Insert(Key, Entry));

		// ProviderRegistered -> ModelsChanged -> Notified: announce the new
		// embedding-model set to the extension host.
		crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::RefreshEmbeddingModelSetForEnvironment::Fn(
			self,
		)
		.await;

		Ok(())
	}

	/// Registers an MCP server-definition provider.
	async fn RegisterMCPServerDefinitionProvider(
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

		crate::MainThreadWrite!(
			(&self.ApplicationState.Feature.MainThread.LanguageModels)
				.MCPServerDefinitionProviders,
			Insert(
				ProviderID.clone(),
				json!({
					"handle": ProviderHandle,
					"providerId": ProviderID,
					"registeredAt": NowMillis::Fn(),
					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}

	/// Registers a language-model proxy provider.
	async fn RegisterLanguageModelProxyProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		crate::MainThreadWrite!(
			(&self.ApplicationState.Feature.MainThread.LanguageModels)
				.ProxyProviders,
			Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"registeredAt": NowMillis::Fn(),
					"sidecar": SideCarIdentifier,
				}),
			)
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

		let mut Entry =
			State.FileIgnoreProviders.Get(&Key).unwrap_or_else(|| json!({}));

		if let Some(Object) = Entry.as_object_mut() {
			Object.insert("handle".to_string(), json!(ProviderHandle));

			Object.insert("registeredAt".to_string(), json!(NowMillis::Fn()));

			Object.insert("sidecar".to_string(), json!(SideCarIdentifier));

			Object.entry("patterns".to_string()).or_insert_with(|| json!([]));

			Object.entry("uris".to_string()).or_insert_with(|| json!([]));
		}

		crate::MainThreadWrite!(State.FileIgnoreProviders, Insert(Key, Entry));

		Ok(())
	}

	/// Registers a tool with its full definition.
	async fn RegisterToolDefinition(
		&self,

		Definition:DTO::Tool::LanguageModelToolDefinition::Struct,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		if Definition.Name.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Definition.Name".into(),

				Reason:"Language model tool name cannot be empty.".into(),
			});
		}

		let mut Entry = serde_json::to_value(&Definition)?;

		if let Some(Object) = Entry.as_object_mut() {
			Object.insert("handle".to_string(), json!(ProviderHandle));

			Object.insert("registeredAt".to_string(), json!(NowMillis::Fn()));

			Object.insert("sidecar".to_string(), json!(SideCarIdentifier));

			Object
				.entry("streaming".to_string())
				.or_insert_with(|| json!(false));
		}

		crate::MainThreadWrite!(
			(&self.ApplicationState.Feature.MainThread.LanguageModels).Tools,
			Insert(Definition.Name.clone(), Entry)
		);

		crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::Tools::NotifyToolsChanged::Fn(
			crate::Track::Effect::CreateEffectForRequest::MainThread::Families::MainThreadLanguageModels::Models::Tools::ToolDTOs::Fn(
				&self.ApplicationState.Feature.MainThread.LanguageModels,
			),
		)
		.await;

		Ok(())
	}

	/// Returns every registered tool's information.
	async fn GetTools(
		&self,
	) -> Result<
		Vec<DTO::Tool::LanguageModelToolInformation::Struct>,
		Error_Common::Enum,
	> {
		let mut Tools = Vec::new();

		for Entry in (&self.ApplicationState.Feature.MainThread.LanguageModels)
			.Tools
			.Values()
		{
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

			let FullReferenceName = Entry
				.get("fullReferenceName")
				.and_then(Value::as_str)
				.map(str::to_string);

			Tools.push(DTO::Tool::LanguageModelToolInformation::Struct {
				Description:Entry
					.get("modelDescription")
					.or_else(|| Entry.get("description"))
					.or_else(|| Entry.get("userDescription"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),

				FullReferenceName,

				InputSchema:Entry
					.get("inputSchema")
					.cloned()
					.filter(|Value| !Value.is_null()),

				Name,

				Tags:StringEntries::Fn(&Entry, "tags"),
			});
		}

		Tools.sort_by(|Left, Right| Left.Name.cmp(&Right.Name));

		Ok(Tools)
	}

	/// Reports whether `URI` is ignored by the registered ignored-file
	/// providers.
	async fn IsFileIgnored(&self, URI:Url) -> Result<bool, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.LanguageModels;

		let URIValue = json!({ "external": URI.as_str() });

		for Key in State.FileIgnoreProviders.Keys() {
			if !State
				.FileIgnoreProviders
				.Get(&Key)
				.and_then(|Entry| Entry.get("handle").cloned())
				.is_some()
			{
				continue;
			}

			if let Ok(Answer) = ReverseRequest::Fn(
				self,
				"ExtHostChatProvider$isFileIgnored",
				json!([HandleValue::Fn(&Key), URIValue.clone()]),
				5000,
			)
			.await
			{
				if Answer.as_bool() == Some(true) {
					return Ok(true);
				}
			}
		}

		Ok(IsURIIgnored::Fn(State, &URI))
	}

	/// Subscribes `ListenerHandle` to chat-model changes.
	async fn OnDidChangeChatModels(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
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
	/// `MainThread::Families::MainThreadLanguageModels::Models::Embeddings::RefreshEmbeddingModelSet::Fn`
	/// whenever the registered embedding-model set changes.
	async fn OnDidChangeEmbeddingModels(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::Environment::MountainEnvironment::SubscriptionProvider::Subscribe::Fn(
			"lm.onDidChangeEmbeddingModels",

			ListenerHandle,
		);

		Ok(())
	}
}

/// RuntimeOf.
pub mod RuntimeOf;

/// ReverseRequest.
pub mod ReverseRequest;

/// HandleValue.
pub mod HandleValue;

/// VectorsOf.
pub mod VectorsOf;

/// NowMillis.
pub mod NowMillis;

/// PatternMatches.
pub mod PatternMatches;

/// StringEntries.
pub mod StringEntries;

/// IsURIIgnored.
pub mod IsURIIgnored;

/// SelectorText.
pub mod SelectorText;

use std::sync::Arc;

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::Manager;

use url::Url;

use uuid::Uuid;

use Common::{
	Error::Common as Error_Common,
	LanguageModel,
	LanguageModel::DTO,
};

use super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::LanguageModelState::Struct as LanguageModelState,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
};
