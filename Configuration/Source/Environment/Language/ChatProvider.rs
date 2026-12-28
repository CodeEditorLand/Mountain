//! # LibraryMountain::Environment::Language::ChatProvider: `Chat::Trait` over live host state
//!
//! ## Contract
//!
//! - Implements `Common::Chat::Trait` for `MountainEnvironment` on top of the
//!   existing `ApplicationState.Feature.MainThread.Chat` registries (`Agents`,
//!   `ParticipantDetectionProviders`, `SessionCustomizationProviders`,
//!   `PromptFileProviders`, `SessionItemControllers`,
//!   `SessionContentProviders`, `ContextProviders`, `ContextItems`,
//!   `DebugLogProviders`, `OutputRenderers`, `StatusEntries`, `Quotas`,
//!   `CustomAgents`, `Instructions`, `Skills`, `SlashCommands`, `Hooks`,
//!   `Plugins`) and the provider registries in
//!   `ApplicationState.Feature.MainThread.Services`
//!   (`ChatCustomAgentProviders`, `ChatInstructionsProviders`,
//!   `ChatSkillProviders`, `ChatHookProviders`, `ChatMappedEditsProviders`,
//!   `RemoteAgentHosts`, `NextChatStatusID`).
//! - Every `Register*` stores a record `{ id, handle, sidecar, registeredAt,
//!   ... }` keyed by the ext-host provider handle (`ProviderHandle` as a
//!   string) for the registries the MainThread chat handler already keys by
//!   handle, and by the string identifier for the id-keyed registries
//!   (`ChatCustomAgentProviders`, `ChatInstructionsProviders`,
//!   `ChatSkillProviders`, `ChatHookProviders`, `RemoteAgentHosts`,
//!   `Chat.OutputRenderers`). `RegisterChatParticipant` keys `Chat.Agents` by
//!   `ParticipantID`.
//! - `UnregisterChatContextProvider` removes every context-provider record
//!   whose key or `id` matches `ProviderID`, together with its `ContextItems`;
//!   `UnregisterChatParticipant` removes the participant record.
//! - `CreateChatStatusItem` mints a handle from `ServiceState.NextChatStatusID`
//!   and stores a `ChatStatusItem` snapshot in `Chat.StatusEntries` keyed by
//!   that handle; `UpdateChatStatusItem` merges a serialised
//!   `DTO::ChatStatusItem` into an existing handle and `DisposeChatStatusItem`
//!   removes it. An update for an unknown handle is refused with
//!   `InvalidArgument`.
//! - `UpdateChatQuotas` stores the serialised `DTO::ChatQuotaSnapshots` under
//!   `Chat.Quotas["current"]` and mirrors each category field under its own
//!   key, matching the MainThread `updateQuotas` shape.
//! - `GetCustomAgents`/`GetInstructions`/`GetSkills`/`GetSlashCommands`/
//!   `GetHooks`/`GetPlugins` parse the corresponding `Chat.*` resource
//!   registries into their DTOs; a malformed record is a `SerializationError`
//!   naming the registry key.
//! - `RegisterMappedEditsProvider`/`RegisterMappedEditsProvider2` store version
//!   tagged records (`v1:<handle>`/`v2:<handle>`) in
//!   `Services.ChatMappedEditsProviders`; `RegisterRemoteAgentHost` stores `{
//!   id, name, address, connectionToken }` in `Services.RemoteAgentHosts`.
//! - Every `OnDid*` method records its `ListenerHandle` through
//!   `SubscriptionProvider` under the matching `chat.*` channel.
//! - Refuses an empty participant id, an empty provider id and an unknown chat
//!   status handle with `InvalidArgument` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `MainThreadChat` agent registrations (`registerAgent`/`updateAgent`/
//!   `unregisterAgent`) are forwarded to the renderer over
//!   `sky://chat/agent-registered`/`agent-updated`/`agent-unregistered` (plus
//!   `sky://chat/progress`/`anchor-resolve`/`progress-complete`), consumed by
//!   Sky's `InstallChatAgents` bridge which registers the upstream `IChatAgent`
//!   implementation on the workbench `IChatAgentService` (`ChatAgentService` in
//!   `__CEL_SERVICES__`) and forwards invoke, progress, follow-up, title,
//!   summary and cancellation through Cocoon's `ExtHostChatAgents2$*` reverse
//!   routes. `sky:chat:agents` returns the stored registrations for a
//!   late-attached bridge. `MainThreadChat.rs` owns the live ext-host path; the
//!   renderer still has no model backend, so an extension participant appears
//!   and responds only through its own handler.
//! - Resource getters return only what is stored in the `Chat.*` resource
//!   registries; Mountain contributes no built-in agents, instructions, skills,
//!   slash commands, hooks or plugins. The MainThread chat family now pulls
//!   resources from registered prompt-file providers through the Cocoon reverse
//!   route `ExtHostChatProvider$providePromptFiles`
//!   (`ExtHostChatAgents2.$providePromptFiles`) on provider registration, on
//!   provider change and on the first `provide*` getter for an unpulled
//!   provider; the `Chat.*` registries are therefore populated from the
//!   extension host. Slash commands and agent plugins have no prompt-file
//!   provider callback on this ext host, so those two registries still fill
//!   only from pushed payloads.
//! - `RegisterMappedEditsProvider(2)` only records the provider; mapped-edits
//!   execution is not performed here.
//! - `RegisterRemoteAgentHost` records the host descriptor; connecting to it is
//!   out of scope.
//! - The `OnDid*` overrides record listener handles in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only and delivers
//!   nothing; the MainThread chat handler owns the live ext-host path.
//! - Honest no-provider state: Land ships no chat model backend, no agent host
//!   and no Copilot provider extension (`extensions/copilot` stays in Rest's
//!   `Exclude/Family.rs` `BuiltIn` exclusions), and the Sky product carries no
//!   `defaultChatAgent` entry. The upstream workbench therefore hides the chat
//!   view unless an installed extension contributes a chat participant
//!   (`ChatContextKeys.Setup.hidden` / `panelParticipantRegistered`). Mountain
//!   contributes no built-in agents, models, instructions, skills, slash
//!   commands, hooks or plugins and never fabricates a provider or credentials;
//!   with no extension registrations the resource getters return empty lists
//!   and the chat status/agent registries stay empty.

#[async_trait]
impl Chat::Trait for MountainEnvironment {

	/// Registers a chat participant keyed by `ParticipantID`.
	async fn RegisterChatParticipant(
		&self,

		ParticipantID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Options:Option<Value>,
	) -> Result<(), Error_Common::Enum> {
		if ParticipantID.is_empty() {
			return Err(Invalid::Fn(
				"ParticipantID",

				"A chat participant requires a non-empty id".to_string(),
			));
		}

		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Chat.Registrations,

			&format!("participant:{}", ParticipantID),

			&SideCarIdentifier,

			"ChatParticipant",
		)?;

		crate::MainThreadWrite!(
			(&self.ApplicationState.Feature.MainThread.Chat).Agents,

			Insert(
				ParticipantID.clone(),

				json!({
					"extensionId": Options
				.as_ref()
				.and_then(|Options| {
					Options
						.get("extensionId")
						.or_else(|| Options.get("extension"))
						.and_then(Value::as_str)
				})
				.map(str::to_string),

					"handle": ProviderHandle,

					"id": ParticipantID,

					"metadata": Options.unwrap_or(Value::Null),

					"registeredAt": NowMillis::Fn(),

					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}

	/// Removes the chat participant registered for `ParticipantID`.
	async fn UnregisterChatParticipant(
		&self,

		ParticipantID:String,
	) -> Result<(), Error_Common::Enum> {
		let _ = self
			.ApplicationState
			.Feature
			.MainThread
			.Chat
			.Registrations
			.Release_Chat(&format!("participant:{}", ParticipantID));

		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Chat.Agents,

			Remove(&ParticipantID)
		);

		Ok(())
	}

	/// Registers a chat session item provider.
	async fn RegisterChatSessionItemProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Chat.Registrations,

			&format!("sessionItem:{}", ProviderHandle),

			&SideCarIdentifier,

			"ChatSessionItemProvider",
		)?;

		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Chat
				.SessionItemControllers,

			Insert(
				ProviderHandle.to_string(),

				json!({
					"chatSessionType": ProviderID,

					"handle": ProviderHandle,

					"hasHandler": false,

					"id": ProviderID,

					"registeredAt": NowMillis::Fn(),

					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}

	/// Registers a chat session content provider.
	async fn RegisterChatSessionContentProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Chat.Registrations,

			&format!("sessionContent:{}", ProviderHandle),

			&SideCarIdentifier,

			"ChatSessionContentProvider",
		)?;

		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Chat
				.SessionContentProviders,

			Insert(
				ProviderHandle.to_string(),

				json!({
					"handle": ProviderHandle,

					"id": ProviderID,

					"registeredAt": NowMillis::Fn(),

					"scheme": ProviderID,

					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}

	/// Registers a chat output renderer for `ViewType`.
	async fn RegisterChatOutputRenderer(
		&self,

		ViewType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Chat.Registrations,

			&format!("outputRenderer:{}", ViewType),

			&SideCarIdentifier,

			"ChatOutputRenderer",
		)?;

		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Chat.OutputRenderers,

			Insert(
				ViewType.clone(),

				json!({
					"handle": ProviderHandle,

					"registeredAt": NowMillis::Fn(),

					"sidecar": SideCarIdentifier,

					"viewType": ViewType,
				}),
			)
		);

		Ok(())
	}

	/// Registers a chat debug-log provider.
	async fn RegisterChatDebugLogProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Chat.Registrations,

			&format!("debugLog:{}", ProviderHandle),

			&SideCarIdentifier,

			"ChatDebugLogProvider",
		)?;

		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Chat.DebugLogProviders,

			Insert(
				ProviderHandle.to_string(),

				json!({
					"handle": ProviderHandle,

					"id": ProviderID,

					"registeredAt": NowMillis::Fn(),

					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}

	/// Registers a chat resource-context provider.
	async fn RegisterChatResourceContextProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Chat.Registrations,

			&format!("context:{}", ProviderHandle),

			"cocoon-main",

			"ChatResourceContextProvider",
		)?;

		InsertContextProvider::Fn(
			&self.ApplicationState.Feature.MainThread.Chat,

			ProviderID,

			ProviderHandle,

			"cocoon-main".to_string(),

			"resource",

			Value::Null,
		);

		Ok(())
	}

	/// Registers a custom-agent provider.
	async fn RegisterChatCustomAgentProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		if ProviderID.is_empty() {
			return Err(Invalid::Fn(
				"ProviderID",

				"A custom-agent provider requires a non-empty id".to_string(),
			));
		}

		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Services.Registrations,

			&format!("customAgent:{}", ProviderID),

			&SideCarIdentifier,

			"ChatCustomAgentProvider",
		)?;

		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.ChatCustomAgentProviders,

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

	/// Registers an instructions provider.
	async fn RegisterChatInstructionsProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		if ProviderID.is_empty() {
			return Err(Invalid::Fn(
				"ProviderID",

				"An instructions provider requires a non-empty id".to_string(),
			));
		}

		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Services.Registrations,

			&format!("instructions:{}", ProviderID),

			&SideCarIdentifier,

			"ChatInstructionsProvider",
		)?;

		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.ChatInstructionsProviders,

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

	/// Registers a prompt-file provider.
	async fn RegisterChatPromptFileProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Chat.Registrations,

			&format!("promptFile:{}", ProviderHandle),

			&SideCarIdentifier,

			"ChatPromptFileProvider",
		)?;

		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Chat.PromptFileProviders,

			Insert(
				ProviderHandle.to_string(),

				json!({
					"handle": ProviderHandle,

					"id": ProviderID,

					"registeredAt": NowMillis::Fn(),

					"sidecar": SideCarIdentifier,

					"type": ProviderID,
				}),
			)
		);

		Ok(())
	}

	/// Registers a skill provider.
	async fn RegisterChatSkillProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		if ProviderID.is_empty() {
			return Err(Invalid::Fn(
				"ProviderID",

				"A skill provider requires a non-empty id".to_string(),
			));
		}

		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Services.Registrations,

			&format!("skill:{}", ProviderID),

			&SideCarIdentifier,

			"ChatSkillProvider",
		)?;

		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.ChatSkillProviders,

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

	/// Registers a hook provider.
	async fn RegisterChatHookProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		if ProviderID.is_empty() {
			return Err(Invalid::Fn(
				"ProviderID",

				"A hook provider requires a non-empty id".to_string(),
			));
		}

		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Services.Registrations,

			&format!("hook:{}", ProviderID),

			&SideCarIdentifier,

			"ChatHookProvider",
		)?;

		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Services.ChatHookProviders,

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

	/// Registers a chat participant-detection provider.
	async fn RegisterChatParticipantDetectionProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Chat.Registrations,

			&format!("participantDetection:{}", ProviderHandle),

			&SideCarIdentifier,

			"ChatParticipantDetectionProvider",
		)?;

		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Chat
				.ParticipantDetectionProviders,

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

	/// Registers a chat-session customization provider for `SessionType`.
	async fn RegisterChatSessionCustomizationProvider(
		&self,

		SessionType:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		Metadata:Value,
	) -> Result<(), Error_Common::Enum> {
		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Chat.Registrations,

			&format!("sessionCustomization:{}", ProviderHandle),

			&SideCarIdentifier,

			"ChatSessionCustomizationProvider",
		)?;

		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Chat
				.SessionCustomizationProviders,

			Insert(
				ProviderHandle.to_string(),

				json!({
					"chatSessionType": SessionType,

					"handle": ProviderHandle,

					"id": SessionType,

					"metadata": Metadata,

					"registeredAt": NowMillis::Fn(),

					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}

	/// Registers a chat-session item controller.
	async fn RegisterChatSessionItemController(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Chat.Registrations,

			&format!("sessionItemController:{}", ProviderHandle),

			&SideCarIdentifier,

			"ChatSessionItemController",
		)?;

		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Chat
				.SessionItemControllers,

			Insert(
				ProviderHandle.to_string(),

				json!({
					"chatSessionType": ProviderID,

					"handle": ProviderHandle,

					"hasHandler": false,

					"id": ProviderID,

					"registeredAt": NowMillis::Fn(),

					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}

	/// Registers a chat workspace-context provider.
	async fn RegisterChatWorkspaceContextProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Chat.Registrations,

			&format!("context:{}", ProviderHandle),

			&SideCarIdentifier,

			"ChatWorkspaceContextProvider",
		)?;

		InsertContextProvider::Fn(
			&self.ApplicationState.Feature.MainThread.Chat,

			ProviderID,

			ProviderHandle,

			SideCarIdentifier,

			"workspace",

			Value::Null,
		);

		Ok(())
	}

	/// Registers a chat attach-context provider.
	async fn RegisterChatAttachContextProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Chat.Registrations,

			&format!("context:{}", ProviderHandle),

			&SideCarIdentifier,

			"ChatAttachContextProvider",
		)?;

		InsertContextProvider::Fn(
			&self.ApplicationState.Feature.MainThread.Chat,

			ProviderID,

			ProviderHandle,

			SideCarIdentifier,

			"attach",

			Value::Null,
		);

		Ok(())
	}

	/// Registers a chat explicit-context provider.
	async fn RegisterChatExplicitContextProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Chat.Registrations,

			&format!("context:{}", ProviderHandle),

			&SideCarIdentifier,

			"ChatExplicitContextProvider",
		)?;

		InsertContextProvider::Fn(
			&self.ApplicationState.Feature.MainThread.Chat,

			ProviderID,

			ProviderHandle,

			SideCarIdentifier,

			"explicit",

			Value::Null,
		);

		Ok(())
	}

	/// Registers a chat tab-context provider for `SelectorDTO`.
	async fn RegisterChatTabContextProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,

		SelectorDTO:Value,
	) -> Result<(), Error_Common::Enum> {
		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Chat.Registrations,

			&format!("context:{}", ProviderHandle),

			&SideCarIdentifier,

			"ChatTabContextProvider",
		)?;

		InsertContextProvider::Fn(
			&self.ApplicationState.Feature.MainThread.Chat,

			ProviderID,

			ProviderHandle,

			SideCarIdentifier,

			"tab",

			SelectorDTO,
		);

		Ok(())
	}

	/// Removes every chat context provider matching `ProviderID` and its items.
	async fn UnregisterChatContextProvider(
		&self,

		ProviderID:String,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Chat;

		for Key in State.ContextProviders.Keys() {
			if Key == ProviderID
				|| State
					.ContextProviders
					.Get(&Key)
					.and_then(|Provider| {
						Provider
							.get("id")
							.and_then(Value::as_str)
							.map(|Text| Text == ProviderID.as_str())
					})
					.unwrap_or(false)

			{
				let _ = State.Registrations.Release_Chat(&Key);

				crate::MainThreadWrite!(State.ContextProviders, Remove(&Key));

				crate::MainThreadWrite!(State.ContextItems, Remove(&Key));
			}
		}

		Ok(())
	}

	/// Registers the legacy mapped-edits provider for `SelectorDTO`.
	async fn RegisterMappedEditsProvider(
		&self,

		SelectorDTO:Value,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Services.Registrations,

			&format!("mappedEdits:v1:{}", ProviderHandle),

			&SideCarIdentifier,

			"ChatMappedEditsProvider",
		)?;

		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.ChatMappedEditsProviders,

			Insert(
				format!("v1:{}", ProviderHandle),

				json!({
					"handle": ProviderHandle,

					"registeredAt": NowMillis::Fn(),

					"selector": SelectorDTO,

					"sidecar": SideCarIdentifier,

					"version": 1,
				}),
			)
		);

		Ok(())
	}

	/// Registers a mapped-edits provider (v2).
	async fn RegisterMappedEditsProvider2(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RegisterChatProvider(
			&self.ApplicationState.Feature.MainThread.Services.Registrations,

			&format!("mappedEdits:v2:{}", ProviderHandle),

			&SideCarIdentifier,

			"ChatMappedEditsProvider2",
		)?;

		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.ChatMappedEditsProviders,

			Insert(
				format!("v2:{}", ProviderHandle),

				json!({
					"handle": ProviderHandle,

					"registeredAt": NowMillis::Fn(),

					"selector": Value::Null,

					"sidecar": SideCarIdentifier,

					"version": 2,
				}),
			)
		);

		Ok(())
	}

	/// Registers a remote agent host.
	async fn RegisterRemoteAgentHost(
		&self,

		Name:String,

		Address:String,

		ConnectionToken:Option<String>,
	) -> Result<(), Error_Common::Enum> {
		if Name.is_empty() {
			return Err(Invalid::Fn(
				"Name",

				"A remote agent host requires a non-empty name".to_string(),
			));
		}

		if Address.is_empty() {
			return Err(Invalid::Fn(
				"Address",

				"A remote agent host requires a non-empty address".to_string(),
			));
		}

		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Services.RemoteAgentHosts,

			Insert(
				Name.clone(),

				json!({
					"address": Address,

					"connectionToken": ConnectionToken,

					"id": Name,

					"name": Name,

					"registeredAt": NowMillis::Fn(),
				}),
			)
		);

		Ok(())
	}

	/// Creates a chat status item and returns its handle.
	async fn CreateChatStatusItem(
		&self,

		ID:String,
	) -> Result<u32, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Chat;

		let Handle = crate::MainThreadNext!(
			self.ApplicationState.Feature.MainThread.Services.NextChatStatusID
		) as u32;

		crate::MainThreadWrite!(
			State.StatusEntries,

			Insert(
				Handle.to_string(),

				json!({
					"accessibilityInformation": Value::Null,

					"busy": false,

					"command": Value::Null,

					"createdAt": NowMillis::Fn(),

					"detail": Value::Null,

					"handle": Handle,

					"id": ID,

					"severity": Value::Null,

					"text": Value::Null,
				}),
			)
		);

		Ok(Handle)
	}

	/// Updates the chat status item identified by `Handle`.
	async fn UpdateChatStatusItem(
		&self,

		Handle:u32,

		Item:Chat::DTO::Resource::ChatStatusItem::Struct,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Chat;

		let Key = Handle.to_string();

		if !State.StatusEntries.Contains(&Key) {
			return Err(Invalid::Fn(
				"Handle",

				format!("Unknown chat status item {}", Handle),
			));
		}

		let Serialized = serde_json::to_value(&Item).map_err(|Error| {
			Error_Common::Enum::SerializationError {
				Description:format!("ChatStatusItem: {}", Error),
			}
		})?;

		crate::MainThreadWrite!(
			State.StatusEntries,

			UpdateEntry(&Key, move |Entry| {
				if let Some(Object) = Serialized.as_object() {
					for (Name, Value_) in Object {
						Entry.insert(Name.clone(), Value_.clone());
					}
				}

				Entry.insert("handle".to_string(), json!(Handle));

				Entry.insert("updatedAt".to_string(), json!(NowMillis::Fn()));
			})
		);

		Ok(())
	}

	/// Disposes the chat status item identified by `Handle`.
	async fn DisposeChatStatusItem(
		&self,

		Handle:u32,
	) -> Result<(), Error_Common::Enum> {
		crate::MainThreadWrite!(
			self.ApplicationState.Feature.MainThread.Chat.StatusEntries,

			Remove(&Handle.to_string())
		);

		Ok(())
	}

	/// Pushes quota snapshot data from the extension host.
	async fn UpdateChatQuotas(
		&self,

		Quotas:Chat::DTO::Quota::ChatQuotaSnapshots::Struct,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Chat;

		let Serialized = serde_json::to_value(&Quotas).map_err(|Error| {
			Error_Common::Enum::SerializationError {
				Description:format!("ChatQuotaSnapshots: {}", Error),
			}
		})?;

		crate::MainThreadWrite!(
			State.Quotas,

			Insert("current".to_string(), Serialized.clone())
		);

		if let Some(Object) = Serialized.as_object() {
			for (Name, Value_) in Object {
				crate::MainThreadWrite!(
					State.Quotas,

					Insert(Name.clone(), Value_.clone())
				);
			}
		}

		Ok(())
	}

	/// Returns every custom agent stored in `Chat.CustomAgents`.
	async fn GetCustomAgents(
		&self,
	) -> Result<
		Vec<Chat::DTO::Resource::ChatCustomAgent::Struct>,

		Error_Common::Enum,

	> {
		ParseRegistry::Fn(
			&self.ApplicationState.Feature.MainThread.Chat.CustomAgents,

			"Chat.CustomAgents",
		)
	}

	/// Returns every instruction resource stored in `Chat.Instructions`.
	async fn GetInstructions(
		&self,
	) -> Result<
		Vec<Chat::DTO::Resource::ChatInstruction::Struct>,

		Error_Common::Enum,

	> {
		ParseRegistry::Fn(
			&self.ApplicationState.Feature.MainThread.Chat.Instructions,

			"Chat.Instructions",
		)
	}

	/// Returns every skill resource stored in `Chat.Skills`.
	async fn GetSkills(
		&self,
	) -> Result<Vec<Chat::DTO::Resource::ChatSkill::Struct>, Error_Common::Enum>
	{
		ParseRegistry::Fn(
			&self.ApplicationState.Feature.MainThread.Chat.Skills,

			"Chat.Skills",
		)
	}

	/// Returns every slash-command resource stored in `Chat.SlashCommands`.
	async fn GetSlashCommands(
		&self,
	) -> Result<
		Vec<Chat::DTO::Resource::ChatSlashCommand::Struct>,

		Error_Common::Enum,

	> {
		ParseRegistry::Fn(
			&self.ApplicationState.Feature.MainThread.Chat.SlashCommands,

			"Chat.SlashCommands",
		)
	}

	/// Returns every hook configuration stored in `Chat.Hooks`.
	async fn GetHooks(
		&self,
	) -> Result<Vec<Chat::DTO::Resource::ChatHook::Struct>, Error_Common::Enum>
	{
		ParseRegistry::Fn(
			&self.ApplicationState.Feature.MainThread.Chat.Hooks,

			"Chat.Hooks",
		)
	}

	/// Returns every agent plugin stored in `Chat.Plugins`.
	async fn GetPlugins(
		&self,
	) -> Result<Vec<Chat::DTO::Resource::ChatPlugin::Struct>, Error_Common::Enum>
	{
		ParseRegistry::Fn(
			&self.ApplicationState.Feature.MainThread.Chat.Plugins,

			"Chat.Plugins",
		)
	}

	/// Subscribes to custom-agent changes.
	async fn OnDidChangeCustomAgents(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe::Fn(
			"chat.onDidChangeCustomAgents",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to instruction changes.
	async fn OnDidChangeInstructions(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe::Fn(
			"chat.onDidChangeInstructions",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to skill changes.
	async fn OnDidChangeSkills(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe::Fn(
			"chat.onDidChangeSkills",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to slash-command changes.
	async fn OnDidChangeSlashCommands(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe::Fn(
			"chat.onDidChangeSlashCommands",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to hook changes.
	async fn OnDidChangeHooks(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe::Fn(
			"chat.onDidChangeHooks",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to plugin changes.
	async fn OnDidChangePlugins(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe::Fn(
			"chat.onDidChangePlugins",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to chat quota changes.
	async fn OnDidChangeChatQuotas(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe::Fn(
			"chat.onDidChangeChatQuotas",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to chat session changes.
	async fn OnDidChangeChatSessions(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe::Fn(
			"chat.onDidChangeChatSessions",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to chat debug events.
	async fn OnDidReceiveChatDebugEvent(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe::Fn(
			"chat.onDidReceiveChatDebugEvent",

			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to chat-session disposal.
	async fn OnDidDisposeChatSession(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe::Fn(
			"chat.onDidDisposeChatSession",

			ListenerHandle,
		);

		Ok(())
	}
}

/// NowMillis.
pub mod NowMillis;

/// Invalid.
pub mod Invalid;

/// InsertContextProvider.
pub mod InsertContextProvider;

/// NormalizeResourceURI.
pub mod NormalizeResourceURI;

/// ParseRegistry.
pub mod ParseRegistry;

fn RegisterChatProvider(
	Registrations:&Common::Generated::ProviderRegistration::Provider_Registration,

	ID:&str,

	Owner:&str,

	ProviderType:&str,
) -> Result<(), Error_Common::Enum> {

	Registrations.Replace_Chat(ID, Owner).map(|_| ()).map_err(|Refusal| {
		Error_Common::Enum::ProviderRegistration {
			ProviderType:ProviderType.to_string(),

			Reason:Refusal.Message,
		}
	})
}

use Common::{Chat, Error::Common as Error_Common};

use async_trait::async_trait;

use serde::de::DeserializeOwned;

use serde_json::{Value, json};

use super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ChatState::Struct as ChatState;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Struct as Registry;
