//! # CreateEffectForRequest::MainThread::Families::MainThreadChat::CreateEffect: chat effect constructor

use serde_json::{Value, json};
use tauri::Runtime;

use crate::Track::Effect::MappedEffectType::MappedEffect::Type as MappedEffect;

use super::PromptFiles::EnsurePromptFileResources::Fn as EnsurePromptFileResources;
use super::PromptFiles::NotifyPromptFileChange::Fn as NotifyPromptFileChange;
use super::PromptFiles::PromptFileRegistry::Fn as PromptFileRegistry;
use super::PromptFiles::PullPromptFileResources::Fn as PullPromptFileResources;
use super::Resources::ProvideResources::Fn as ProvideResources;
use super::super::super::Utilities::{
	KeyAt::Fn as KeyAt,
	KeyText::Fn as KeyText,
	NowMillis::Fn as NowMillis,
	ValueAt::Fn as ValueAt,
};

/// Builds the chat effect for `MethodName`, or `None` when not matched.
pub fn Fn<R:Runtime>(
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
