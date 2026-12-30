//! # CreateEffectForRequest::MainThread::Families::MainThreadChat::CreateEffect: chat effect constructor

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
					let ExtensionID = ValueAt(&Parameters, 1);

					let ID = KeyAt(&Parameters, 2);

					let Metadata = ValueAt(&Parameters, 3);

					let DynamicProps = ValueAt(&Parameters, 4);

					crate::MainThreadWrite!(
						State.Agents,
						Insert(
							Handle.clone(),
							json!({
								"dynamicProps": DynamicProps.clone(),
								"extensionId": ExtensionID.clone(),
								"handle": Handle,
								"id": ID.clone(),
								"metadata": Metadata.clone(),
								"registeredAt": NowMillis(),
							}),
						)
					);

					// Mirror the registration onto the workbench
					// `IChatAgentService` through Sky's `InstallChatAgents`
					// bridge: the ext host called
					// `MainThreadChatAgents2.$registerAgent`, which upstream
					// would route to the renderer; in Land Mountain owns the
					// MainThread side, so it announces the registration.
					EmitChatEvent(
						&run_time,
						SkyEvent::Enum::ChatAgentRegistered.AsStr(),
						json!({
							"dynamicProps": DynamicProps,
							"extensionId": ExtensionID,
							"handle": ValueAt(&Parameters, 0),
							"id": ID,
							"metadata": Metadata,
						}),
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.Agents,
						UpdateEntry(&Handle, move |Agent| {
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
						})
					);

					// Forward the merged metadata so the renderer's agent data
					// reflects `IChatAgentService.updateAgent`.
					if let Some(Agent) = State.Agents.Get(&Handle) {
						EmitChatEvent(
							&run_time,
							SkyEvent::Enum::ChatAgentUpdated.AsStr(),
							json!({
								"handle": ValueAt(&Parameters, 0),
								"id": Agent.get("id").cloned().unwrap_or(Value::Null),
								"metadata": Agent
									.get("metadata")
									.cloned()
									.unwrap_or_else(|| json!({})),
							}),
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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

				crate::MainThreadWrite!(State.Agents, Remove(&Handle));

				crate::MainThreadWrite!(
					State.AgentCompletionsProviders,
					Remove(&Handle)
				);

				// Drop the renderer registration as well so a participant that
				// was disposed in the extension host disappears from the
				// workbench chat UI.
				EmitChatEvent(
					&run_time,
					SkyEvent::Enum::ChatAgentUnregistered.AsStr(),
					json!({ "handle": ValueAt(&Parameters, 0) }),
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.AgentCompletionsProviders,
						Insert(
							Handle.clone(),
							json!({
								"handle": Handle,
								"id": KeyAt(&Parameters, 1),
								"triggerCharacters": ValueAt(&Parameters, 2),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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

				crate::MainThreadWrite!(
					State.AgentCompletionsProviders,
					Remove(&KeyAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.ParticipantDetectionProviders,
						Insert(Handle.clone(), json!({ "handle": Handle }))
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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

				crate::MainThreadWrite!(
					State.ParticipantDetectionProviders,
					Remove(&KeyAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.SessionCustomizationProviders,
						Insert(
							Handle.clone(),
							json!({
								"chatSessionType": KeyAt(&Parameters, 1),
								"extensionId": ValueAt(&Parameters, 3),
								"handle": Handle,
								"metadata": ValueAt(&Parameters, 2),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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

				crate::MainThreadWrite!(
					State.SessionCustomizationProviders,
					Remove(&Handle)
				);

				crate::MainThreadWrite!(State.Customizations, Remove(&Handle));

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.Customizations,
						Increment(Handle)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.PromptFileProviders,
						Insert(
							Handle.clone(),
							json!({
								"extensionId": ValueAt(&Parameters, 2),
								"handle": Handle,
								"type": Type,
							}),
						)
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

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
									crate::MainThreadWrite!(
										Registry,
										Remove(Key)
									);
								}
							}
						}
					}
				}

				crate::MainThreadWrite!(
					State.PromptFileProviders,
					Remove(&Handle)
				);

				crate::MainThreadWrite!(State.PromptFiles, Remove(&Handle));

				crate::MainThreadWrite!(
					State.PromptFiles,
					Remove(&format!("{}:resources", Handle))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.PromptFiles,
						Increment(Handle.clone())
					);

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

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.ContextProviders,
						Insert(
							Handle.clone(),
							json!({
								"handle": Handle,
								"id": KeyAt(&Parameters, 1),
								"kind": Kind,
								"selector": ValueAt(&Parameters, 2),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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

				crate::MainThreadWrite!(
					State.ContextProviders,
					Remove(&Handle)
				);

				crate::MainThreadWrite!(State.ContextItems, Remove(&Handle));

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.ContextItems,
						Insert(
							Handle,
							json!({
								"items": ValueAt(&Parameters, 1),
								"updatedAt": NowMillis(),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.ContextItems,
						Append(
							"commands",
							json!({ "itemHandle": Handle, "at": NowMillis() }),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.SessionContentProviders,
						Insert(
							Handle.clone(),
							json!({
								"handle": Handle,
								"scheme": KeyAt(&Parameters, 1),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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

				crate::MainThreadWrite!(
					State.SessionContentProviders,
					Remove(&KeyAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
						crate::MainThreadWrite!(
							State.Sessions,
							Insert(
								Resource.clone(),
								json!({ "resource": Resource }),
							)
						);
					}

					crate::MainThreadWrite!(
						State.Sessions,
						UpdateEntry(&Resource, move |Session| {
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
						})
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.SessionContentProviders,
						UpdateEntry(&Handle, |Provider| {
							Provider.insert(
								"optionsChangedAt".to_string(),
								json!(NowMillis()),
							);
						},)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.SessionItemControllers,
						Insert(
							Handle.clone(),
							json!({
								"chatSessionType": KeyAt(&Parameters, 1),
								"handle": Handle,
								"hasHandler": ValueAt(&Parameters, 2)
									.as_bool()
									.unwrap_or(false),
								"registeredAt": NowMillis(),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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

				crate::MainThreadWrite!(
					State.SessionItemControllers,
					Remove(&Handle)
				);

				let Prefix = format!("{}/", Handle);

				for Key in State.Sessions.Keys() {
					if Key.starts_with(&Prefix) {
						crate::MainThreadWrite!(State.Sessions, Remove(&Key));
					}
				}

				for Key in State.SessionInputStates.Keys() {
					if Key.starts_with(&Prefix) {
						crate::MainThreadWrite!(
							State.SessionInputStates,
							Remove(&Key)
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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

								crate::MainThreadWrite!(
									State.Sessions,
									Insert(Key, Item.clone())
								);
							}
						}
					}

					if let Some(Array) =
						Delta.get("removed").and_then(Value::as_array)
					{
						for Resource in Array {
							let Key =
								format!("{}/{}", Handle, KeyText(Resource));

							crate::MainThreadWrite!(
								State.Sessions,
								Remove(&Key)
							);
						}
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.Sessions,
						Insert(format!("{}/{}", Handle, Resource), Item)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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

					if let Some(Item) =
						crate::MainThreadWrite!(State.Sessions, Remove(&OldKey))
					{
						if !Modified.is_empty() {
							crate::MainThreadWrite!(
								State.Sessions,
								Insert(
									format!("{}/{}", Handle, Modified),
									Item,
								)
							);
						}
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.SessionInputStates,
						Insert(
							format!("{}/{}", Handle, Resource),
							json!({
								"groups": ValueAt(&Parameters, 2),
								"updatedAt": NowMillis(),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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

				crate::MainThreadWrite!(
					State.SessionItemControllers,
					UpdateEntry(&Handle, move |Controller| {
						Controller.insert(
							"hasHandler".to_string(),
							json!(
								ValueAt(&Parameters, 1)
									.as_bool()
									.unwrap_or(false)
							),
						);
					},)
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.DebugLogProviders,
						Insert(
							Handle.clone(),
							json!({ "handle": Handle, "registeredAt": NowMillis() }),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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

				crate::MainThreadWrite!(
					State.DebugLogProviders,
					Remove(&Handle)
				);

				let Prefix = format!("{}:", Handle);

				for Key in State.DebugEvents.Keys() {
					if Key.starts_with(&Prefix) {
						crate::MainThreadWrite!(
							State.DebugEvents,
							Remove(&Key)
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.DebugEvents,
						Append(
							format!("{}:{}", Handle, SessionResource),
							Event,
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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

				crate::MainThreadWrite!(
					State.CoreDebugSubscriptions,
					Insert("active".to_string(), json!(true))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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

				crate::MainThreadWrite!(
					State.CoreDebugSubscriptions,
					Insert("active".to_string(), json!(false))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.OutputRenderers,
						Insert(
							ViewType.clone(),
							json!({
								"extensionId": ValueAt(&Parameters, 1),
								"extensionLocation": ValueAt(&Parameters, 2),
								"viewType": ViewType,
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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

				crate::MainThreadWrite!(
					State.OutputRenderers,
					Remove(&KeyAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.StatusEntries,
						Insert(
							ID.clone(),
							json!({ "id": ID, "state": ValueAt(&Parameters, 1) }),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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

				crate::MainThreadWrite!(
					State.StatusEntries,
					Remove(&KeyAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
						crate::MainThreadWrite!(
							State.Quotas,
							Insert(Key.clone(), Quota.clone())
						);
					}
				} else if !Quotas.is_null() {
					crate::MainThreadWrite!(
						State.Quotas,
						Insert("current".to_string(), Quotas)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.Notifications,
						Insert(
							ID.clone(),
							json!({ "id": ID, "state": Notification }),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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

				crate::MainThreadWrite!(
					State.Notifications,
					Remove(&KeyAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					let ResolveID = ValueAt(&Parameters, 1);

					let Resolved = ValueAt(&Parameters, 2);

					crate::MainThreadWrite!(
						State.DebugEvents,
						Append(
							format!("anchor:{}", RequestID),
							json!({
								"resolveId": ResolveID.clone(),
								"resolved": Resolved.clone(),
							}),
						)
					);

					// Let the renderer resolve the inline-reference anchor on
					// its response model, matching upstream
					// `MainThreadChatAgents2.$handleAnchorResolve`.
					EmitChatEvent(
						&run_time,
						SkyEvent::Enum::ChatAnchorResolve.AsStr(),
						json!({
							"anchor": Resolved,
							"handle": ResolveID,
							"requestId": RequestID,
						}),
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					let Chunks = ValueAt(&Parameters, 1);

					crate::MainThreadWrite!(
						State.DebugEvents,
						Append(
							format!("progress:{}", RequestID),
							json!({ "chunks": Chunks.clone() }),
						)
					);

					// Stream the ext host's `$handleProgressChunk` chunks to
					// the renderer so Sky's `InstallChatAgents` bridge can feed
					// them into the pending `IChatAgentImplementation.invoke`
					// progress callback.
					EmitChatEvent(
						&run_time,
						SkyEvent::Enum::ChatProgress.AsStr(),
						json!({
							"chunks": Chunks,
							"requestId": RequestID,
						}),
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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
					crate::MainThreadWrite!(
						State.DebugEvents,
						Append(
							format!("progressComplete:{}", Handle),
							json!({
								"kind": ValueAt(&Parameters, 2),
								"sessionResource": ValueAt(&Parameters, 1),
							}),
						)
					);

					EmitChatEvent(
						&run_time,
						SkyEvent::Enum::ChatProgressComplete.AsStr(),
						json!({
							"kind": ValueAt(&Parameters, 2),
							"requestId": Handle,
							"sessionResource": ValueAt(&Parameters, 1),
						}),
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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

				crate::MainThreadWrite!(
					State.ActiveChatSession,
					Insert(
						"workspace".to_string(),
						json!({
							"transferredAt": NowMillis(),
							"workspace": ValueAt(&Parameters, 0),
						}),
					)
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadChat",
					),
				)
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

				Ok(ProvideResources(&State.CustomAgents, &Parameters).await)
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

				Ok(ProvideResources(&State.Instructions, &Parameters).await)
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

				Ok(ProvideResources(&State.Skills, &Parameters).await)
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

				Ok(ProvideResources(&State.SlashCommands, &Parameters).await)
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

				Ok(ProvideResources(&State.Hooks, &Parameters).await)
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

				Ok(ProvideResources(&State.Plugins, &Parameters).await)
			})
		},

		_ => None,
	}
}

use serde_json::{Value, json};
use tauri::Runtime;
use Common::IPC::SkyEvent;

use crate::Track::Effect::MappedEffectType::MappedEffect::Type as MappedEffect;
use super::{
	super::super::Utilities::{
		KeyAt::Fn as KeyAt,
		KeyText::Fn as KeyText,
		NowMillis::Fn as NowMillis,
		ValueAt::Fn as ValueAt,
	},
	EmitChatEvent::Fn as EmitChatEvent,
	PromptFiles::{
		EnsurePromptFileResources::Fn as EnsurePromptFileResources,
		NotifyPromptFileChange::Fn as NotifyPromptFileChange,
		PromptFileRegistry::Fn as PromptFileRegistry,
		PullPromptFileResources::Fn as PullPromptFileResources,
	},
	Resources::ProvideResources::Fn as ProvideResources,
};
