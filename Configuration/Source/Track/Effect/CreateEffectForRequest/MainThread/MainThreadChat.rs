//! # CreateEffectForRequest::MainThread::MainThreadChat: stateful chat family
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for the MainThread chat methods: agent
//!   registration/update, participant-detection, session-customization,
//!   prompt-file, context-provider, session-item-controller, session-content,
//!   debug-log, output-renderer, status-entry, quota, input-notification and
//!   chat-progress methods.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each claimed method, or returns `None`
//!   when the method is not in the set.
//! - `MUST` keep real state in `ApplicationState.Feature.MainThread.Chat`:
//!   agents, provider registrations, session item controllers, sessions and
//!   their items, input states, context items, debug events, status entries,
//!   quotas and notifications.
//! - `MUST` remove every child record when its owner unregisters: removing a
//!   session item controller drops its sessions/input states, removing a
//!   context provider drops its items, removing a debug-log provider drops its
//!   events, and removing a session content provider drops its options.
//! - `MUST` answer every notification with `null`;
//!   `executeChatContextItemCommand` records the invocation and returns `null`.
//! - `MUST` pull prompt-file provider resources from the extension host:
//!   `registerPromptFileProvider` and `onDidChangePromptFiles` reverse-call
//!   Cocoon `ExtHostChatProvider$providePromptFiles`
//!   (`ExtHostChatAgents2.$providePromptFiles(handle, type, context, token)`),
//!   normalize each resource into the matching `Chat.*` DTO shape and merge it
//!   into `Chat.CustomAgents` (`agent`), `Chat.Instructions` (`instructions`),
//!   `Chat.Skills` (`skill`), `Chat.Hooks` (`hook`) or the per-handle
//!   `PromptFiles["<handle>:resources"]` slot (`prompt`). The `provide*`
//!   getters pull any provider that has not been pulled yet before answering,
//!   so the ext host's `getCustomAgents()`/`getInstructions()`/`getSkills()`/
//!   `getHooks()` observe real provider resources. A change also sends the
//!   matching `ExtHostChatAgents2.$onDidChangeCustomAgents`/`Instructions`/
//!   `Skills`/`Hooks` notification so the ext host clears its cache and fires
//!   the extension-facing change event.
//! - Refuses an empty handle/resource by dropping the update (mechanism: `if`
//!   guards).
//!
//! ## Limits
//!
//! - No Sky chat channel exists, so state is not forwarded to the renderer; the
//!   chat workbench UI reads from its own services.
//! - `provideCustomAgents`/`provideHooks`/`provideInstructions`/
//!   `providePlugins`/ `provideSkills`/`provideSlashCommands` return the
//!   resources stored in the matching `Chat.*` registry and merge any resource
//!   array carried by the request payload into that registry (keyed by URI,
//!   then name, then id). Mountain still has no built-in contributions. Slash
//!   commands and agent plugins have no ext-host prompt-file provider callback
//!   (their ext-host `provideSlashCommands`/`providePlugins` getters call back
//!   into these Mountain handlers), so those two registries still fill only
//!   from pushed payloads. Prompt-file pulls time out after 15 s and a failed
//!   pull leaves the provider unpulled so a later getter retries; the provider
//!   change notification is fire-and-forget.
//! - Sessions and debug events are retained until their controller/provider is
//!   removed.

use std::sync::Arc;

use Common::IPC::DTO::Target as IPCTarget;
use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	ApplicationState::State::FeatureState::MainThreadFeatures::{
		ChatState,
		Registry,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	Track::Effect::{
		CreateEffectForRequest::Utilities::Proxy::ProxyCocoon,
		MappedEffectType::MappedEffect,
	},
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
				.or_else(|| Object.get("sessionResource"))
				.or_else(|| Object.get("resource"))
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

/// Returns the registry key for one provided chat resource (URI first, then
/// name, then id); `None` when the value is not a resource record.
fn ResourceKey(Item:&Value) -> Option<String> {
	let Key = Item
		.get("uri")
		.or_else(|| Item.get("URI"))
		.map(KeyText)
		.or_else(|| Item.get("name").or_else(|| Item.get("Name")).map(KeyText))
		.or_else(|| Item.get("id").map(KeyText))
		.unwrap_or_default();

	if Key.is_empty() { None } else { Some(Key) }
}

/// Merges any resource array carried by a `provide*` payload into `Registry`
/// and returns the registry's current values.
fn ProvideResources(Registry:&Registry, Parameters:&Value) -> Value {
	let Nested = Parameters
		.get(0)
		.and_then(|First| {
			First
				.get("value")
				.and_then(Value::as_array)
				.or_else(|| First.get("items").and_then(Value::as_array))
				.or_else(|| First.as_array())
		})
		.or_else(|| Parameters.get("value").and_then(Value::as_array))
		.or_else(|| Parameters.get("items").and_then(Value::as_array));

	let Items:Vec<Value> = match Nested {
		Some(Array) => Array.clone(),

		None => Parameters.as_array().cloned().unwrap_or_default(),
	};

	for Item in &Items {
		if let Some(Key) = ResourceKey(Item) {
			Registry.Insert(Key, Item.clone());
		}
	}

	Value::Array(Registry.Values())
}

/// Converts an ext-host registry key to the numeric handle the vanilla RPC
/// expects, keeping the raw text for non-numeric keys.
fn HandleValue(Text:&str) -> Value {
	match Text.parse::<u64>() {
		Ok(Number) => json!(Number),

		Err(_) => json!(Text),
	}
}

/// Normalizes one prompt-file resource returned by the ext host into the
/// `Chat.*` DTO shape, filling the fields the ext-host provider does not send
/// (`source`, `extensionId`, `sessionTypes`, ...) with deterministic defaults.
fn NormalizePromptResource(
	Item:&Value,

	Type:&str,

	ExtensionID:&Value,
) -> Value {
	let mut Record = Item.clone();

	let ExtensionText = match ExtensionID {
		Value::String(Text) => Some(Text.clone()),

		Value::Object(Object) => {
			Object
				.get("value")
				.or_else(|| Object.get("id"))
				.and_then(Value::as_str)
				.map(str::to_string)
		},

		_ => None,
	};

	if let Some(Object) = Record.as_object_mut() {
		Object
			.entry("source".to_string())
			.or_insert_with(|| json!("extension"));

		if let Some(Text) = ExtensionText {
			Object
				.entry("extensionId".to_string())
				.or_insert_with(|| json!(Text));
		}

		match Type {
			"agent" => {
				Object
					.entry("sessionTypes".to_string())
					.or_insert_with(|| json!([]));

				Object.entry("tools".to_string()).or_insert_with(|| json!([]));

				Object.entry("model".to_string()).or_insert_with(|| json!([]));

				Object
					.entry("userInvocable".to_string())
					.or_insert_with(|| json!(true));

				Object
					.entry("disableModelInvocation".to_string())
					.or_insert_with(|| json!(false));

				Object
					.entry("enabled".to_string())
					.or_insert_with(|| json!(true));
			},

			"instructions" => {
				Object
					.entry("sessionTypes".to_string())
					.or_insert_with(|| json!([]));
			},

			"skill" => {
				Object
					.entry("sessionTypes".to_string())
					.or_insert_with(|| json!([]));

				Object
					.entry("disableModelInvocation".to_string())
					.or_insert_with(|| json!(false));
			},

			"hook" => {
				Object
					.entry("sessionTypes".to_string())
					.or_insert_with(|| json!([]));
			},

			_ => {},
		}
	}

	Record
}

/// Returns the `Chat.*` registry that stores one prompt-file type's resources.
fn PromptFileRegistry<'A>(
	State:&'A ChatState,

	Type:&str,
) -> Option<&'A Registry> {
	match Type {
		"agent" => Some(&State.CustomAgents),

		"instructions" => Some(&State.Instructions),

		"skill" => Some(&State.Skills),

		"hook" => Some(&State.Hooks),

		_ => None,
	}
}

/// Pulls one prompt-file provider's resources through Cocoon
/// `ExtHostChatProvider$providePromptFiles` (the ext host's
/// `ExtHostChatAgents2.$providePromptFiles(handle, type, context, token)`) and
/// merges them into the matching `Chat.*` registry (or the per-handle
/// `PromptFiles["<handle>:resources"]` slot for `prompt` type). Returns `true`
/// when the pull succeeded.
async fn PullPromptFileResources(
	run_time:&Arc<ApplicationRunTime>,

	State:&ChatState,

	Handle:&str,

	Type:&str,
) -> bool {
	let Provider = State.PromptFileProviders.Get(Handle).unwrap_or(Value::Null);

	let ExtensionID =
		Provider.get("extensionId").cloned().unwrap_or(Value::Null);

	let Payload = json!({
		"context": {},
		"handle": HandleValue(Handle),
		"type": Type,
	});

	let Response = ProxyCocoon(
		run_time,
		IPCTarget::Enum::ExtHostChatProvider,
		"providePromptFiles",
		Payload,
		15000,
	)
	.await;

	let Items = match Response {
		Ok(Value::Array(Items)) => Items,

		Ok(Other) => {
			Other
				.get("value")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default()
		},

		Err(Error) => {
			dev_log!(
				"chat",
				"[MainThreadChat] providePromptFiles '{}' ({}) failed: {}",
				Handle,
				Type,
				Error
			);

			return false;
		},
	};

	let Resources:Vec<Value> = Items
		.iter()
		.map(|Item| NormalizePromptResource(Item, Type, &ExtensionID))
		.collect();

	if let Some(Registry) = PromptFileRegistry(State, Type) {
		// Drop the keys from the previous pull so a shrinking provider does not
		// leave stale resources behind.
		if let Some(Previous) = State
			.PromptFileProviders
			.Get(Handle)
			.and_then(|Entry| Entry.get("resourceKeys").cloned())
			.and_then(|Keys| Keys.as_array().cloned())
		{
			for Key in Previous {
				if let Some(Key) = Key.as_str() {
					Registry.Remove(Key);
				}
			}
		}

		let mut Keys = Vec::new();

		for Resource in &Resources {
			if let Some(Key) = ResourceKey(Resource) {
				Registry.Insert(Key.clone(), Resource.clone());

				Keys.push(json!(Key));
			}
		}

		State.PromptFileProviders.UpdateEntry(Handle, |Entry| {
			Entry.insert("pulledAt".to_string(), json!(NowMillis()));

			Entry.insert("resourceCount".to_string(), json!(Resources.len()));

			Entry.insert("resourceKeys".to_string(), Value::Array(Keys));
		});
	} else if Type == "prompt" {
		State
			.PromptFiles
			.Insert(format!("{}:resources", Handle), Value::Array(Resources));
	} else {
		return false;
	}

	true
}

/// Pulls every registered prompt-file provider of `Type` that has not been
/// pulled yet (the registration-time pull failed or the ext host was not
/// ready).
async fn EnsurePromptFileResources(
	run_time:&Arc<ApplicationRunTime>,

	State:&ChatState,

	Type:&str,
) {
	let Handles:Vec<String> = State
		.PromptFileProviders
		.Keys()
		.into_iter()
		.filter(|Key| {
			State
				.PromptFileProviders
				.Get(Key)
				.and_then(|Entry| {
					Entry
						.get("type")
						.and_then(Value::as_str)
						.map(|ProviderType| ProviderType == Type)
				})
				.unwrap_or(false)
		})
		.collect();

	for Handle in Handles {
		let Pulled = State
			.PromptFileProviders
			.Get(&Handle)
			.and_then(|Entry| Entry.get("pulledAt").cloned())
			.is_some();

		if !Pulled {
			PullPromptFileResources(run_time, State, &Handle, Type).await;
		}
	}
}

/// Sends the ext-host change notification for one prompt-file type so the
/// `ExtHostChatAgents2` cached `provide*` promise is cleared and the
/// extension-facing `onDidChange*` event fires.
async fn NotifyPromptFileChange(Type:&str) {
	let Method = match Type {
		"agent" => "ExtHostChatAgents2$onDidChangeCustomAgents",

		"instructions" => "ExtHostChatAgents2$onDidChangeInstructions",

		"skill" => "ExtHostChatAgents2$onDidChangeSkills",

		"hook" => "ExtHostChatAgents2$onDidChangeHooks",

		_ => return,
	};

	let _ = crate::Vine::Client::SendNotification::Fn(
		"cocoon-main".to_string(),
		Method.to_string(),
		Value::Null,
	)
	.await;
}

/// Returns whether `MethodName` belongs to the chat family.
pub fn Matches(MethodName:&str) -> bool {
	matches!(
		MethodName,
		"provideCustomAgents"
			| "provideHooks"
			| "provideInstructions"
			| "providePlugins"
			| "provideSkills"
			| "provideSlashCommands"
			| "registerAgent"
			| "updateAgent"
			| "unregisterAgent"
			| "registerAgentCompletionsProvider"
			| "unregisterAgentCompletionsProvider"
			| "registerChatParticipantDetectionProvider"
			| "unregisterChatParticipantDetectionProvider"
			| "registerChatSessionCustomizationProvider"
			| "unregisterChatSessionCustomizationProvider"
			| "onDidChangeCustomizations"
			| "registerPromptFileProvider"
			| "unregisterPromptFileProvider"
			| "onDidChangePromptFiles"
			| "registerChatExplicitContextProvider"
			| "registerChatResourceContextProvider"
			| "registerChatWorkspaceContextProvider"
			| "unregisterChatContextProvider"
			| "updateWorkspaceContextItems"
			| "executeChatContextItemCommand"
			| "registerChatSessionContentProvider"
			| "unregisterChatSessionContentProvider"
			| "onDidChangeChatSessionOptions"
			| "onDidChangeChatSessionProviderOptions"
			| "registerChatSessionItemController"
			| "unregisterChatSessionItemController"
			| "updateChatSessionItems"
			| "addOrUpdateChatSessionItem"
			| "onDidCommitChatSessionItem"
			| "updateChatSessionInputState"
			| "updateChatSessionItemControllerCapabilities"
			| "registerChatDebugLogProvider"
			| "unregisterChatDebugLogProvider"
			| "acceptChatDebugEvent"
			| "subscribeToCoreDebugEvents"
			| "unsubscribeFromCoreDebugEvents"
			| "registerChatOutputRenderer"
			| "unregisterChatOutputRenderer"
			| "setEntry"
			| "disposeEntry"
			| "updateQuotas"
			| "setNotification"
			| "disposeNotification"
			| "handleAnchorResolve"
			| "handleProgressChunk"
			| "handleProgressComplete"
			| "transferActiveChatSession"
	)
}

/// Builds the chat effect for `MethodName`, or `None` when not matched.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		"registerAgent" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.Agents.Insert(
						Handle.clone(),
						json!({
							"extensionId": ValueAt(&Parameters, 1),
							"handle": Handle,
							"id": KeyAt(&Parameters, 2),
							"metadata": ValueAt(&Parameters, 3),
							"registeredAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"updateAgent" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				let Update = ValueAt(&Parameters, 1);

				if !Handle.is_empty() && State.Agents.Contains(&Handle) {
					State.Agents.UpdateEntry(&Handle, |Agent| {
						let Metadata = Agent
							.entry("metadata".to_string())
							.or_insert_with(|| json!({}));

						if let (Some(Target), Some(Source)) =
							(Metadata.as_object_mut(), Update.as_object())
						{
							for (Name, Value_) in Source {
								Target.insert(Name.clone(), Value_.clone());
							}
						}
					});
				}

				Ok(json!(null))
			})
		},

		"unregisterAgent" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				State.Agents.Remove(&Handle);

				State.AgentCompletionsProviders.Remove(&Handle);

				Ok(json!(null))
			})
		},

		"registerAgentCompletionsProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.AgentCompletionsProviders.Insert(
						Handle.clone(),
						json!({
							"handle": Handle,
							"id": KeyAt(&Parameters, 1),
							"triggerCharacters": ValueAt(&Parameters, 2),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterAgentCompletionsProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				State.AgentCompletionsProviders.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"registerChatParticipantDetectionProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State
						.ParticipantDetectionProviders
						.Insert(Handle.clone(), json!({ "handle": Handle }));
				}

				Ok(json!(null))
			})
		},

		"unregisterChatParticipantDetectionProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				State
					.ParticipantDetectionProviders
					.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"registerChatSessionCustomizationProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.SessionCustomizationProviders.Insert(
						Handle.clone(),
						json!({
							"chatSessionType": KeyAt(&Parameters, 1),
							"extensionId": ValueAt(&Parameters, 3),
							"handle": Handle,
							"metadata": ValueAt(&Parameters, 2),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterChatSessionCustomizationProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				State.SessionCustomizationProviders.Remove(&Handle);

				State.Customizations.Remove(&Handle);

				Ok(json!(null))
			})
		},

		"onDidChangeCustomizations" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.Customizations.Increment(Handle);
				}

				Ok(json!(null))
			})
		},

		"registerPromptFileProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				let Type = KeyAt(&Parameters, 1);

				if !Handle.is_empty() {
					State.PromptFileProviders.Insert(
						Handle.clone(),
						json!({
							"extensionId": ValueAt(&Parameters, 2),
							"handle": Handle,
							"type": Type,
						}),
					);

					// Pull the provider's resources right away so the ext-host
					// `getCustomAgents()`/`getInstructions()`/... getters
					// answer real resources instead of an empty list.
					if !Type.is_empty() {
						PullPromptFileResources(
							&run_time, State, &Handle, &Type,
						)
						.await;
					}
				}

				Ok(json!(null))
			})
		},

		"unregisterPromptFileProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				// Drop the resources this provider contributed to its type's
				// registry before forgetting the provider.
				if let Some(Provider) = State.PromptFileProviders.Get(&Handle) {
					let Type = Provider
						.get("type")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string();

					if let Some(Registry) = PromptFileRegistry(State, &Type) {
						if let Some(Keys) = Provider
							.get("resourceKeys")
							.and_then(Value::as_array)
						{
							for Key in Keys {
								if let Some(Key) = Key.as_str() {
									Registry.Remove(Key);
								}
							}
						}
					}
				}

				State.PromptFileProviders.Remove(&Handle);

				State.PromptFiles.Remove(&Handle);

				State.PromptFiles.Remove(&format!("{}:resources", Handle));

				Ok(json!(null))
			})
		},

		"onDidChangePromptFiles" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.PromptFiles.Increment(Handle.clone());

					let Type = State
						.PromptFileProviders
						.Get(&Handle)
						.and_then(|Entry| {
							Entry
								.get("type")
								.and_then(Value::as_str)
								.map(str::to_string)
						})
						.unwrap_or_default();

					if !Type.is_empty() {
						// Re-pull the changed provider and tell the ext host so
						// its cached `provide*` promise is cleared and the
						// extension-facing `onDidChange*` event fires.
						PullPromptFileResources(
							&run_time, State, &Handle, &Type,
						)
						.await;

						NotifyPromptFileChange(&Type).await;
					}
				}

				Ok(json!(null))
			})
		},

		"registerChatExplicitContextProvider"
		| "registerChatResourceContextProvider"
		| "registerChatWorkspaceContextProvider" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				let Kind = match MethodNameOwned.as_str() {
					"registerChatExplicitContextProvider" => "explicit",

					"registerChatResourceContextProvider" => "resource",

					_ => "workspace",
				};

				if !Handle.is_empty() {
					State.ContextProviders.Insert(
						Handle.clone(),
						json!({
							"handle": Handle,
							"id": KeyAt(&Parameters, 1),
							"kind": Kind,
							"selector": ValueAt(&Parameters, 2),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterChatContextProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				State.ContextProviders.Remove(&Handle);

				State.ContextItems.Remove(&Handle);

				Ok(json!(null))
			})
		},

		"updateWorkspaceContextItems" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.ContextItems.Insert(
						Handle,
						json!({
							"items": ValueAt(&Parameters, 1),
							"updatedAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"executeChatContextItemCommand" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.ContextItems.Append(
						"commands",
						json!({ "itemHandle": Handle, "at": NowMillis() }),
					);
				}

				Ok(json!(null))
			})
		},

		"registerChatSessionContentProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.SessionContentProviders.Insert(
						Handle.clone(),
						json!({
							"handle": Handle,
							"scheme": KeyAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterChatSessionContentProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				State.SessionContentProviders.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"onDidChangeChatSessionOptions" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				let Resource = KeyText(&ValueAt(&Parameters, 1));

				let Updates = ValueAt(&Parameters, 2);

				if !Resource.is_empty() {
					if !State.Sessions.Contains(&Resource) {
						State.Sessions.Insert(
							Resource.clone(),
							json!({ "resource": Resource }),
						);
					}

					State.Sessions.UpdateEntry(&Resource, |Session| {
						let Options = Session
							.entry("options".to_string())
							.or_insert_with(|| json!({}));

						if let Some(Object) = Options.as_object_mut() {
							if let Some(Array) = Updates.as_array() {
								for Update in Array {
									let OptionID = Update
										.get("optionId")
										.and_then(Value::as_str)
										.unwrap_or("")
										.to_string();

									if !OptionID.is_empty() {
										Object.insert(
											OptionID,
											Update
												.get("value")
												.cloned()
												.unwrap_or(Value::Null),
										);
									}
								}
							}
						}

						Session.insert(
							"optionsProvider".to_string(),
							json!(Handle),
						);
					});
				}

				Ok(json!(null))
			})
		},

		"onDidChangeChatSessionProviderOptions" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.SessionContentProviders.UpdateEntry(
						&Handle,
						|Provider| {
							Provider.insert(
								"optionsChangedAt".to_string(),
								json!(NowMillis()),
							);
						},
					);
				}

				Ok(json!(null))
			})
		},

		"registerChatSessionItemController" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.SessionItemControllers.Insert(
						Handle.clone(),
						json!({
							"chatSessionType": KeyAt(&Parameters, 1),
							"handle": Handle,
							"hasHandler": ValueAt(&Parameters, 2)
								.as_bool()
								.unwrap_or(false),
							"registeredAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterChatSessionItemController" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				State.SessionItemControllers.Remove(&Handle);

				let Prefix = format!("{}/", Handle);

				for Key in State.Sessions.Keys() {
					if Key.starts_with(&Prefix) {
						State.Sessions.Remove(&Key);
					}
				}

				for Key in State.SessionInputStates.Keys() {
					if Key.starts_with(&Prefix) {
						State.SessionInputStates.Remove(&Key);
					}
				}

				Ok(json!(null))
			})
		},

		"updateChatSessionItems" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				let Delta = ValueAt(&Parameters, 1);

				if !Handle.is_empty() {
					if let Some(Array) =
						Delta.get("addedOrUpdated").and_then(Value::as_array)
					{
						for Item in Array {
							let Resource = Item
								.get("resource")
								.map(KeyText)
								.unwrap_or_default();

							if !Resource.is_empty() {
								let Key = format!("{}/{}", Handle, Resource);

								State.Sessions.Insert(Key, Item.clone());
							}
						}
					}

					if let Some(Array) =
						Delta.get("removed").and_then(Value::as_array)
					{
						for Resource in Array {
							let Key =
								format!("{}/{}", Handle, KeyText(Resource));

							State.Sessions.Remove(&Key);
						}
					}
				}

				Ok(json!(null))
			})
		},

		"addOrUpdateChatSessionItem" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				let Item = ValueAt(&Parameters, 1);

				let Resource =
					Item.get("resource").map(KeyText).unwrap_or_default();

				if !Handle.is_empty() && !Resource.is_empty() {
					State
						.Sessions
						.Insert(format!("{}/{}", Handle, Resource), Item);
				}

				Ok(json!(null))
			})
		},

		"onDidCommitChatSessionItem" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				let Original = KeyText(&ValueAt(&Parameters, 1));

				let Modified = KeyText(&ValueAt(&Parameters, 2));

				if !Handle.is_empty() && !Original.is_empty() {
					let OldKey = format!("{}/{}", Handle, Original);

					if let Some(Item) = State.Sessions.Remove(&OldKey) {
						if !Modified.is_empty() {
							State.Sessions.Insert(
								format!("{}/{}", Handle, Modified),
								Item,
							);
						}
					}
				}

				Ok(json!(null))
			})
		},

		"updateChatSessionInputState" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				let Resource = KeyText(&ValueAt(&Parameters, 1));

				if !Handle.is_empty() && !Resource.is_empty() {
					State.SessionInputStates.Insert(
						format!("{}/{}", Handle, Resource),
						json!({
							"groups": ValueAt(&Parameters, 2),
							"updatedAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"updateChatSessionItemControllerCapabilities" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				State.SessionItemControllers.UpdateEntry(
					&Handle,
					|Controller| {
						Controller.insert(
							"hasHandler".to_string(),
							json!(
								ValueAt(&Parameters, 1)
									.as_bool()
									.unwrap_or(false)
							),
						);
					},
				);

				Ok(json!(null))
			})
		},

		"registerChatDebugLogProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.DebugLogProviders.Insert(
						Handle.clone(),
						json!({ "handle": Handle, "registeredAt": NowMillis() }),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterChatDebugLogProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				State.DebugLogProviders.Remove(&Handle);

				let Prefix = format!("{}:", Handle);

				for Key in State.DebugEvents.Keys() {
					if Key.starts_with(&Prefix) {
						State.DebugEvents.Remove(&Key);
					}
				}

				Ok(json!(null))
			})
		},

		"acceptChatDebugEvent" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				let Event = ValueAt(&Parameters, 1);

				let SessionResource = Event
					.get("sessionResource")
					.map(KeyText)
					.unwrap_or_default();

				if !Handle.is_empty() {
					State.DebugEvents.Append(
						format!("{}:{}", Handle, SessionResource),
						Event,
					);
				}

				Ok(json!(null))
			})
		},

		"subscribeToCoreDebugEvents" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				State
					.CoreDebugSubscriptions
					.Insert("active".to_string(), json!(true));

				Ok(json!(null))
			})
		},

		"unsubscribeFromCoreDebugEvents" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				State
					.CoreDebugSubscriptions
					.Insert("active".to_string(), json!(false));

				Ok(json!(null))
			})
		},

		"registerChatOutputRenderer" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let ViewType = KeyAt(&Parameters, 0);

				if !ViewType.is_empty() {
					State.OutputRenderers.Insert(
						ViewType.clone(),
						json!({
							"extensionId": ValueAt(&Parameters, 1),
							"extensionLocation": ValueAt(&Parameters, 2),
							"viewType": ViewType,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterChatOutputRenderer" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				State.OutputRenderers.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"setEntry" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let ID = KeyAt(&Parameters, 0);

				if !ID.is_empty() {
					State.StatusEntries.Insert(
						ID.clone(),
						json!({ "id": ID, "state": ValueAt(&Parameters, 1) }),
					);
				}

				Ok(json!(null))
			})
		},

		"disposeEntry" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				State.StatusEntries.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"updateQuotas" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Quotas = ValueAt(&Parameters, 0);

				if let Some(Object) = Quotas.as_object() {
					for (Key, Quota) in Object {
						State.Quotas.Insert(Key.clone(), Quota.clone());
					}
				} else if !Quotas.is_null() {
					State.Quotas.Insert("current".to_string(), Quotas);
				}

				Ok(json!(null))
			})
		},

		"setNotification" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Notification = ValueAt(&Parameters, 0);

				let ID =
					Notification.get("id").map(KeyText).unwrap_or_default();

				if !ID.is_empty() {
					State.Notifications.Insert(
						ID.clone(),
						json!({ "id": ID, "state": Notification }),
					);
				}

				Ok(json!(null))
			})
		},

		"disposeNotification" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				State.Notifications.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"handleAnchorResolve" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let RequestID = KeyAt(&Parameters, 0);

				if !RequestID.is_empty() {
					State.DebugEvents.Append(
						format!("anchor:{}", RequestID),
						json!({
							"resolveId": ValueAt(&Parameters, 1),
							"resolved": ValueAt(&Parameters, 2),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"handleProgressChunk" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let RequestID = KeyAt(&Parameters, 0);

				if !RequestID.is_empty() {
					State.DebugEvents.Append(
						format!("progress:{}", RequestID),
						json!({ "chunks": ValueAt(&Parameters, 1) }),
					);
				}

				Ok(json!(null))
			})
		},

		"handleProgressComplete" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.DebugEvents.Append(
						format!("progressComplete:{}", Handle),
						json!({
							"kind": ValueAt(&Parameters, 2),
							"sessionResource": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"transferActiveChatSession" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				State.ActiveChatSession.Insert(
					"workspace".to_string(),
					json!({
						"transferredAt": NowMillis(),
						"workspace": ValueAt(&Parameters, 0),
					}),
				);

				Ok(json!(null))
			})
		},

		// `ExtHostChatAgents2.$provide*` results: pull any not-yet-pulled
		// prompt-file provider of the matching type, merge pushed resources
		// into the matching Chat.* registry and answer with the registry's
		// values so the ext host `getCustomAgents()`/`getInstructions()`/...
		// calls observe real resources instead of a hard-coded empty list.
		"provideCustomAgents" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				EnsurePromptFileResources(&run_time, State, "agent").await;

				Ok(ProvideResources(&State.CustomAgents, &Parameters))
			})
		},

		"provideInstructions" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				EnsurePromptFileResources(&run_time, State, "instructions")
					.await;

				Ok(ProvideResources(&State.Instructions, &Parameters))
			})
		},

		"provideSkills" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				EnsurePromptFileResources(&run_time, State, "skill").await;

				Ok(ProvideResources(&State.Skills, &Parameters))
			})
		},

		"provideSlashCommands" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				Ok(ProvideResources(&State.SlashCommands, &Parameters))
			})
		},

		"provideHooks" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				EnsurePromptFileResources(&run_time, State, "hook").await;

				Ok(ProvideResources(&State.Hooks, &Parameters))
			})
		},

		"providePlugins" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Chat;

				Ok(ProvideResources(&State.Plugins, &Parameters))
			})
		},

		_ => None,
	}
}
