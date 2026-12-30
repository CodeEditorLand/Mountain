//! # CreateEffectForRequest::MainThread::Families::MainThreadServices::CreateEffect: service effect constructor

/// Builds the service effect for `MethodName`, or `None` when not matched.
pub fn Fn<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		// ---- Power ----
		"getSystemIdleTime" => {
			effect!(_run_time, { Ok(json!(SystemIdleSeconds())) })
		},

		"getSystemIdleState" => {
			effect!(_run_time, {
				let Threshold = ValueAt(&Parameters, 0).as_u64().unwrap_or(60);

				let Idle = SystemIdleSeconds();

				Ok(json!(if Idle >= Threshold { "idle" } else { "active" }))
			})
		},

		"getCurrentThermalState" => {
			effect!(_run_time, {
				EnsurePowerMonitor(
					_run_time.Environment.ApplicationState.clone(),
				);

				PublishPowerSnapshot(
					&_run_time
						.Environment
						.ApplicationState
						.Feature
						.MainThread
						.Services,
				)
				.await;

				Ok(json!(CurrentThermalState()))
			})
		},

		"isOnBatteryPower" => {
			effect!(_run_time, {
				EnsurePowerMonitor(
					_run_time.Environment.ApplicationState.clone(),
				);

				PublishPowerSnapshot(
					&_run_time
						.Environment
						.ApplicationState
						.Feature
						.MainThread
						.Services,
				)
				.await;

				Ok(json!(IsOnBatteryPower()))
			})
		},

		"startPowerSaveBlocker" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let BlockerType = ValueAt(&Parameters, 0);

				let ID = crate::MainThreadNext!(State.NextBlockerID);

				crate::MainThreadWrite!(
					State.PowerSaveBlockers,
					Insert(
						ID.to_string(),
						json!({
							"id": ID,
							"startedAt": NowMillis(),
							"type": BlockerType,
						}),
					)
				);

				Ok(json!(ID))
			})
		},

		"stopPowerSaveBlocker" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				Ok(json!(
					crate::MainThreadWrite!(
						State.PowerSaveBlockers,
						Remove(&ID)
					)
					.is_some()
				))
			})
		},

		"isPowerSaveBlockerStarted" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				Ok(json!(!State.PowerSaveBlockers.IsEmpty()))
			})
		},

		// ---- Tunnels ----
		"getTunnels" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				Ok(Value::Array(State.Tunnels.Values()))
			})
		},

		"hasTunnelProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Active = State
					.TunnelProvider
					.Get("active")
					.and_then(|Value_| Value_.as_bool())
					.unwrap_or(false);

				Ok(json!(Active))
			})
		},

		"setTunnelProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Features = ValueAt(&Parameters, 0);

				let Active = ValueAt(&Parameters, 1).as_bool().unwrap_or(false);

				crate::MainThreadWrite!(
					State.TunnelProvider,
					Insert("active".to_string(), json!(Active))
				);

				if Active {
					crate::MainThreadWrite!(
						State.TunnelProvider,
						Insert("features".to_string(), Features.clone())
					);

					M!(crate::Vine::Client::Dispatch::SendNotification::Fn(
						"cocoon-main".to_string(),

						"ExtHostTunnelService$registerCandidateFinder"
							.to_string(),

						json!({ "enable": true }),
					)
					.await |> Best_Effort(|Error| dev_log!(
						"cocoon",

						"warn: [MainThreadServices] \
						 registerCandidateFinder failed: {:?}",
						Error
					)));
				} else {
					crate::MainThreadWrite!(
						State.TunnelProvider,
						Remove("features")
					);
				}

				// Tell the workbench renderer that the extension tunnel
				// provider appeared or disappeared. The upstream
				// `MainThreadTunnelService.$setTunnelProvider` lives in the
				// renderer and normally installs the provider on the
				// workbench `ITunnelService`; Land routes the ext-host
				// MainThread call to Mountain instead, so Sky's
				// `InstallTunnelForwarding` bridge mirrors this state onto
				// the real `ITunnelService` (`Services.TunnelService`).
				// Without this event the Ports view and forwarded-port
				// commands never see an extension tunnel provider and
				// `tunnel-forwarding` (or any other provider extension)
				// appears registered to Mountain but inert in the UI.
				{
					use tauri::Emitter;

					let Payload = json!({
						"active": Active,
						"features": Features,
					});

					if let Err(Error) =
						run_time.Environment.ApplicationHandle.emit(
							Common::IPC::SkyEvent::Enum::TunnelProviderChanged
								.AsStr(),
							Payload,
						) {
						dev_log!(
							"tunnel",
							"warn: [MainThreadServices] sky://tunnel/\
							 provider-changed emit failed: {}",
							Error
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"setRemoteTunnelService" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.TunnelProvider,
					Insert("remote".to_string(), ValueAt(&Parameters, 0))
				);

				M!(crate::Vine::Client::Dispatch::SendNotification::Fn(
					"cocoon-main".to_string(),

					"ExtHostTunnelService$registerCandidateFinder"
						.to_string(),

					json!({ "enable": true }),
				)
				.await |> Best_Effort(|Error| dev_log!(
					"cocoon",

					"warn: [MainThreadServices] registerCandidateFinder \
					 failed: {:?}",
					Error
				)));

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"openTunnel" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Forward = ValueAt(&Parameters, 0);

				let DisplayName = KeyAt(&Parameters, 1);

				let Remote = Forward
					.get("remoteAddress")
					.cloned()
					.unwrap_or_else(|| json!({}));

				let Host = Remote
					.get("host")
					.and_then(Value::as_str)
					.unwrap_or("localhost");

				let Port =
					Remote.get("port").and_then(Value::as_u64).unwrap_or(0);

				let Key = format!("{}:{}", Host, Port);

				let Local =
					Forward.get("localAddress").cloned().unwrap_or_else(
						|| json!({ "host": "127.0.0.1", "port": Port }),
					);

				let Tunnel = json!({
					"displayName": DisplayName,
					"localAddress": Local,
					"openedAt": NowMillis(),
					"privacy": Forward.get("privacy").cloned().unwrap_or(Value::Null),
					"protocol": Forward.get("protocol").cloned().unwrap_or(Value::Null),
					"public": Forward.get("public").cloned().unwrap_or(json!(false)),
					"remoteAddress": Remote,
				});

				crate::MainThreadWrite!(
					State.Tunnels,
					Insert(Key, Tunnel.clone())
				);

				M!(crate::Vine::Client::Dispatch::SendNotification::Fn(
					"cocoon-main".to_string(),

					"ExtHostTunnelService$onDidTunnelsChange".to_string(),

					json!({}),
				)
				.await |> Best_Effort(|Error| dev_log!(
					"cocoon",

					"warn: [MainThreadServices] onDidTunnelsChange \
					 failed: {:?}",
					Error
				)));

				Ok(json!({
					"localAddress": Tunnel.get("localAddress").cloned().unwrap_or(Value::Null),
					"remoteAddress": Tunnel.get("remoteAddress").cloned().unwrap_or(Value::Null),
				}))
			})
		},

		"closeTunnel" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Remote = ValueAt(&Parameters, 0);

				let Host =
					Remote.get("host").and_then(Value::as_str).unwrap_or("");

				let Port =
					Remote.get("port").and_then(Value::as_u64).unwrap_or(0);

				let Key = format!("{}:{}", Host, Port);

				if crate::MainThreadWrite!(State.Tunnels, Remove(&Key))
					.is_none()
				{
					let Text = KeyText(&Remote);

					crate::MainThreadWrite!(State.Tunnels, Remove(&Text));
				}

				M!(crate::Vine::Client::Dispatch::SendNotification::Fn(
					"cocoon-main".to_string(),

					"ExtHostTunnelService$closeTunnel".to_string(),

					json!({ "remote": Remote, "silent": false }),
				)
				.await |> Best_Effort(|Error| dev_log!(
					"cocoon",

					"warn: [MainThreadServices] closeTunnel callback \
					 failed: {:?}",
					Error
				)));

				M!(crate::Vine::Client::Dispatch::SendNotification::Fn(
					"cocoon-main".to_string(),

					"ExtHostTunnelService$onDidTunnelsChange".to_string(),

					json!({}),
				)
				.await |> Best_Effort(|Error| dev_log!(
					"cocoon",

					"warn: [MainThreadServices] onDidTunnelsChange \
					 failed: {:?}",
					Error
				)));

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"setCandidateFilter" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.CandidateFilter,
					Insert("enabled".to_string(), json!(true))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"setCandidatePortSource" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.CandidatePortSource,
					Insert("source".to_string(), ValueAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"registerPortsAttributesProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Selector = ValueAt(&Parameters, 0);

				let Handle = KeyAt(&Parameters, 1);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.PortsAttributesProviders,
						Insert(
							Handle.clone(),
							json!({
								"handle": Handle,
								"registeredAt": NowMillis(),
								"selector": Selector,
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"unregisterPortsAttributesProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.PortsAttributesProviders,
					Remove(&KeyAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"onFoundNewCandidates" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Candidates = ValueAt(&Parameters, 0);

				let ProviderActive = State
					.TunnelProvider
					.Get("active")
					.and_then(|Value_| Value_.as_bool())
					.unwrap_or(false);

				// Ask the extension host's candidate filter before recording
				// the candidates; a failed or timed-out filter keeps the
				// unfiltered list (the ext host's default filter accepts
				// every candidate). With no active tunnel provider the ext
				// host's candidate finder is disabled, so skip the round trip.
				let Filtered = if ProviderActive {
					match crate::Vine::Client::Dispatch::SendRequest::Fn(
						"cocoon-main",
						"ExtHostTunnelService$applyCandidateFilter".to_string(),
						json!({ "candidates": Candidates }),
						2_000,
					)
					.await
					{
						Ok(Value::Array(Items)) => Value::Array(Items),

						_ => Candidates,
					}
				} else {
					Candidates
				};

				crate::MainThreadWrite!(
					State.CandidatePortSource,
					Insert("candidates".to_string(), Filtered)
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		// ---- MCP ----
		"upsertMcpCollection" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Collection = ValueAt(&Parameters, 0);

				let Servers = ValueAt(&Parameters, 1);

				let CollectionID = Collection
					.get("id")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !CollectionID.is_empty() {
					let Previous = State.MCPCollections.Get(&CollectionID);

					let mut NewServerIDs:Vec<String> = Vec::new();

					if let Some(Array) = Servers.as_array() {
						for Server in Array {
							let ServerID = Server
								.get("id")
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string();

							if !ServerID.is_empty() {
								NewServerIDs.push(ServerID.clone());

								crate::MainThreadWrite!(
									State.MCPServers,
									Insert(ServerID, Server.clone())
								);
							}
						}
					}

					// Drop servers that the collection no longer carries so
					// `$onDidChangeMcpServerDefinitions` never reports stale
					// definitions.
					if let Some(Previous) = Previous {
						if let Some(Array) =
							Previous.get("servers").and_then(Value::as_array)
						{
							for Server in Array {
								let Some(OldID) =
									Server.get("id").and_then(Value::as_str)
								else {
									continue;
								};

								if !NewServerIDs
									.iter()
									.any(|ID| ID.as_str() == OldID)
								{
									crate::MainThreadWrite!(
										State.MCPServers,
										Remove(OldID)
									);

									crate::MainThreadWrite!(
										State.MCPState,
										Remove(OldID)
									);

									crate::MainThreadWrite!(
										State.MCPMessages,
										Remove(OldID)
									);

									crate::MainThreadWrite!(
										State.MCPLogs,
										Remove(OldID)
									);
								}
							}
						}
					}

					crate::MainThreadWrite!(
						State.MCPCollections,
						Insert(
							CollectionID.clone(),
							json!({
								"collection": Collection,
								"id": CollectionID,
								"servers": Servers,
								"updatedAt": NowMillis(),
							}),
						)
					);

					// Sync the changed definition set to the extension host so
					// `vscode.lm.mcpServerDefinitions` / its change event stay
					// accurate.
					let Definitions = MCPDefinitionSnapshot(State);

					#[cfg(feature = "ReactorBestEffort")]
					crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
						"cocoon-main",

						&("$onDidChangeMcpServerDefinitions".to_string()),

						json!({ "servers": Definitions }),
					);

					#[cfg(not(feature = "ReactorBestEffort"))]
					{
						match crate::Vine::Client::Dispatch::SendNotification::Fn(
							"cocoon-main".to_string(),

							"$onDidChangeMcpServerDefinitions".to_string(),

							json!({ "servers": Definitions }),
						)
						.await
						{
							Ok(()) => {},

							Err(Error) => {
								crate::dev_log!(
									"ipc",

									"warn: [SkyEmit] Cocoon notification failed: {:?}",

									Error
								);
							},
						}
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"deleteMcpCollection" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let CollectionID = KeyAt(&Parameters, 0);

				if let Some(Collection) = crate::MainThreadWrite!(
					State.MCPCollections,
					Remove(&CollectionID)
				) {
					if let Some(Array) =
						Collection.get("servers").and_then(Value::as_array)
					{
						for Server in Array {
							let ServerID = Server
								.get("id")
								.and_then(Value::as_str)
								.unwrap_or("");

							if !ServerID.is_empty() {
								crate::MainThreadWrite!(
									State.MCPServers,
									Remove(ServerID)
								);

								crate::MainThreadWrite!(
									State.MCPState,
									Remove(ServerID)
								);

								crate::MainThreadWrite!(
									State.MCPMessages,
									Remove(ServerID)
								);

								crate::MainThreadWrite!(
									State.MCPLogs,
									Remove(ServerID)
								);
							}
						}
					}
				}

				let Definitions = MCPDefinitionSnapshot(State);

				#[cfg(feature = "ReactorBestEffort")]
				crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify(
					"cocoon-main",

					&("$onDidChangeMcpServerDefinitions".to_string()),

					json!({ "servers": Definitions }),
				);

				#[cfg(not(feature = "ReactorBestEffort"))]
				{
					match crate::Vine::Client::Dispatch::SendNotification::Fn(
						"cocoon-main".to_string(),
						"$onDidChangeMcpServerDefinitions".to_string(),
						json!({ "servers": Definitions }),
					)
					.await
					{
						Ok(()) => {},

						Err(Error) => {
							crate::dev_log!(
								"ipc",
								"warn: [SkyEmit] Cocoon notification failed: {:?}",
								Error
							);
						},
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"logMcpAuthSetup" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.MCPLogs,
					Append(
						"auth".to_string(),
						json!({
							"at": NowMillis(),
							"telemetry": ValueAt(&Parameters, 0),
						}),
					)
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"checkMcpServerAllowed" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ServerID = KeyAt(&Parameters, 0);

				let URL = KeyAt(&Parameters, 1);

				crate::MainThreadWrite!(
					State.MCPLogs,
					Append(
						"checks".to_string(),
						json!({
							"allowed": true,
							"at": NowMillis(),
							"serverId": ServerID,
							"url": URL,
						}),
					)
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"getTokenForProviderId" | "getTokenFromServerMetadata" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ServerID = KeyAt(&Parameters, 0);

				let Token = State
					.MCPServers
					.Get(&ServerID)
					.and_then(|Server| {
						Server
							.get("token")
							.cloned()
							.filter(|Value_| !Value_.is_null())
					})
					.unwrap_or(Value::Null);

				Ok(Token)
			})
		},

		"onDidChangeState" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ServerID = KeyAt(&Parameters, 0);

				if !ServerID.is_empty() {
					crate::MainThreadWrite!(
						State.MCPState,
						Insert(
							ServerID.clone(),
							json!({
								"at": NowMillis(),
								"serverId": ServerID,
								"state": ValueAt(&Parameters, 1),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"onDidPublishLog" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ServerID = KeyAt(&Parameters, 0);

				if !ServerID.is_empty() {
					crate::MainThreadWrite!(
						State.MCPLogs,
						Append(
							ServerID,
							json!({
								"at": NowMillis(),
								"level": ValueAt(&Parameters, 1),
								"message": ValueAt(&Parameters, 2),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"onDidReceiveMessage" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ServerID = KeyAt(&Parameters, 0);

				if !ServerID.is_empty() {
					crate::MainThreadWrite!(
						State.MCPMessages,
						Append(ServerID, ValueAt(&Parameters, 1))
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		// ---- Speech providers (shared `registerProvider` /
		// `unregisterProvider`) ----
		"registerProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				let Identifier = ValueAt(&Parameters, 1);

				let Metadata = ValueAt(&Parameters, 2);

				if !Handle.is_empty() {
					let IsSpeech = Metadata.get("extension").is_some()
						|| Metadata.get("displayName").is_some();

					if IsSpeech {
						crate::MainThreadWrite!(
							State.SpeechProviders,
							Insert(
								Handle.clone(),
								json!({
									"displayName": Metadata.get("displayName").cloned().unwrap_or(Value::Null),
									"extension": Metadata.get("extension").cloned().unwrap_or(Value::Null),
									"handle": Handle,
									"identifier": Identifier,
									"registeredAt": NowMillis(),
								}),
							)
						);
					} else {
						crate::MainThreadWrite!(
							State.AutomationProviders,
							Insert(
								Handle.clone(),
								json!({
									"handle": Handle,
									"key": Identifier,
									"metadata": Metadata,
									"registeredAt": NowMillis(),
								}),
							)
						);
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"registerVoiceLiveSessionProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.VoiceLiveProviders,
						Insert(
							Handle.clone(),
							json!({
								"displayName": ValueAt(&Parameters, 2)
									.get("displayName")
									.cloned()
									.unwrap_or(Value::Null),
								"handle": Handle,
								"identifier": ValueAt(&Parameters, 1),
								"registeredAt": NowMillis(),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"emitSpeechToTextEvent"
		| "emitTextToSpeechEvent"
		| "emitKeywordRecognitionEvent" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Session = KeyAt(&Parameters, 0);

				let Kind = match MethodNameOwned.as_str() {
					"emitSpeechToTextEvent" => "speechToText",

					"emitTextToSpeechEvent" => "textToSpeech",

					_ => "keywordRecognition",
				};

				if !Session.is_empty() {
					crate::MainThreadWrite!(
						State.SpeechEvents,
						Append(
							Session,
							json!({
								"at": NowMillis(),
								"event": ValueAt(&Parameters, 1),
								"kind": Kind,
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		// ---- Timeline ----
		"registerTimelineProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Provider = ValueAt(&Parameters, 0);

				let ID = Provider
					.get("id")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !ID.is_empty() {
					crate::MainThreadWrite!(
						State.TimelineProviders,
						Insert(ID, Provider)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"registerWorkspaceTimelineProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Provider = ValueAt(&Parameters, 0);

				let ID = Provider
					.get("id")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !ID.is_empty() {
					crate::MainThreadWrite!(
						State.WorkspaceTimelineProviders,
						Insert(ID, Provider)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"unregisterTimelineProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(State.TimelineProviders, Remove(&ID));

				crate::MainThreadWrite!(State.TimelineEvents, Remove(&ID));

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"unregisterWorkspaceTimelineProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(
					State.WorkspaceTimelineProviders,
					Remove(&ID)
				);

				crate::MainThreadWrite!(State.TimelineEvents, Remove(&ID));

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"emitTimelineChangeEvent" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				if !ID.is_empty() {
					crate::MainThreadWrite!(
						State.TimelineEvents,
						Append(
							ID,
							json!({
								"at": NowMillis(),
								"uris": ValueAt(&Parameters, 1),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"emitWorkspaceTimelineChangeEvent" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				if !ID.is_empty() {
					crate::MainThreadWrite!(
						State.TimelineEvents,
						Append(
							ID,
							json!({ "at": NowMillis(), "workspace": true }),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		// ---- Localization ----
		"fetchBuiltInBundleUri" => {
			effect!(run_time, {
				let ExtensionID = KeyAt(&Parameters, 0);

				let Language = KeyAt(&Parameters, 1);

				if ExtensionID.is_empty() || Language.is_empty() {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::Struct::New(
							"Effect:MainThreadServices",
						),
					);
				}

				let Provider:Arc<dyn ExtensionManagement::Trait> =
					run_time.Environment.Require();

				let Extension = match Provider.GetExtension(ExtensionID).await {
					Ok(Some(Extension)) => Extension,

					_ => {
						return Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::Struct::New(
								"Effect:MainThreadServices",
							),
						);
					},
				};

				let Location = Extension
					.get("ExtensionLocation")
					.or_else(|| Extension.get("extensionLocation"))
					.and_then(Value::as_str)
					.unwrap_or("");

				if Location.is_empty() {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::Struct::New(
							"Effect:MainThreadServices",
						),
					);
				}

				let LocationPath =
					crate::VSCode::base::common::uri::URI::file::ToPath::Fn(
						Location,
					);

				let BundlePath =
					Common::Localization::Resolver::Localization_Localized_Bundle_Path(
						&LocationPath,

						&Language,
					);

				if BundlePath.exists() {
					Ok(json!(
						crate::VSCode::base::common::uri::URI::file::URL::Fn(
							&BundlePath
						)
					))
				} else {
					Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::Struct::New(
							"Effect:MainThreadServices",
						),
					)
				}
			})
		},

		"fetchBundleContents" => {
			effect!(_run_time, {
				let BundleURI = URIAt(&Parameters, 0);

				if BundleURI.is_empty() {
					return Ok(json!("{}"));
				}

				let Path =
					crate::VSCode::base::common::uri::URI::file::ToPath::Fn(
						&BundleURI,
					);

				match std::fs::read_to_string(&Path) {
					Ok(Contents) => Ok(json!(Contents)),

					Err(Error) => {
						dev_log!(
							"ipc",
							"warn: [fetchBundleContents] failed to read {}: {}",
							BundleURI,
							Error
						);

						Ok(json!("{}"))
					},
				}
			})
		},

		// ---- Logging ----
		"createLogger" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let File = KeyAt(&Parameters, 0);

				if !File.is_empty() {
					crate::MainThreadWrite!(
						State.Loggers,
						Insert(
							File.clone(),
							json!({
								"createdAt": NowMillis(),
								"file": File,
								"options": ValueAt(&Parameters, 1),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"registerLogger" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Resource = KeyAt(&Parameters, 0);

				if !Resource.is_empty() {
					crate::MainThreadWrite!(
						State.Loggers,
						Insert(
							Resource.clone(),
							json!({
								"payload": ValueAt(&Parameters, 1),
								"registeredAt": NowMillis(),
								"resource": Resource,
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"deregisterLogger" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Resource = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(State.Loggers, Remove(&Resource));

				crate::MainThreadWrite!(State.LogEntries, Remove(&Resource));

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"log" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let File = KeyAt(&Parameters, 0);

				let Messages = ValueAt(&Parameters, 1);

				if !File.is_empty() {
					if let Some(Array) = Messages.as_array() {
						for Message in Array {
							crate::MainThreadWrite!(
								State.LogEntries,
								Append(
									File.clone(),
									json!({
										"at": NowMillis(),
										"entry": Message,
									}),
								)
							);
						}
					} else {
						crate::MainThreadWrite!(
							State.LogEntries,
							Append(
								File.clone(),
								json!({ "at": NowMillis(), "entry": Messages }),
							)
						);
					}

					dev_log!("ipc", "[Logger {}] {:?}", File, Messages);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"flush" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let File = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(
					State.Loggers,
					UpdateEntry(&File, |Logger| {
						Logger.insert(
							"flushedAt".to_string(),
							json!(NowMillis()),
						);
					})
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"setVisibility" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Resource = KeyAt(&Parameters, 0);

				let Visibility = ValueAt(&Parameters, 1);

				if State.Loggers.Contains(&Resource) {
					crate::MainThreadWrite!(
						State.Loggers,
						UpdateEntry(&Resource, move |Logger| {
							Logger.insert("visibility".to_string(), Visibility);
						})
					);
				} else {
					crate::MainThreadWrite!(
						State.Loggers,
						Insert(
							Resource.clone(),
							json!({
								"resource": Resource,
								"visibility": Visibility,
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"logExtensionHostMessage" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Message = ValueAt(&Parameters, 0);

				crate::MainThreadWrite!(
					State.LogEntries,
					Append(
						"extensionHost".to_string(),
						json!({ "at": NowMillis(), "message": Message }),
					)
				);

				dev_log!(
					"cocoon",
					"[MainThread] logExtensionHostMessage: {}",
					Message
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"publicLog" | "publicLog2" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let EventName = KeyAt(&Parameters, 0);

				let Data = ValueAt(&Parameters, 1);

				crate::MainThreadWrite!(
					State.LogEntries,
					Append(
						"telemetry".to_string(),
						json!({
							"at": NowMillis(),
							"data": Data,
							"event": EventName,
						}),
					)
				);

				crate::otel_event!(
					Common::Generated::TelemetrySchema::Event::TelemetryPublicLog.ID(),

					&[
						(
							Common::Generated::TelemetrySchema::OTelAttributes::EventName,

							EventName.as_str()
						),

						(
							Common::Generated::TelemetrySchema::OTelAttributes::TelemetrySource,

							"extensionHost"
						),
					]
				);

				dev_log!(
					"cocoon",
					"[MainThread] telemetry {}: {}",
					EventName,
					Data
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"onUnexpectedError" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Error = ValueAt(&Parameters, 0);

				crate::MainThreadWrite!(
					State.LogEntries,
					Append(
						"unexpectedError".to_string(),
						json!({ "at": NowMillis(), "error": Error }),
					)
				);

				dev_log!(
					"cocoon",
					"error: [MainThread] onUnexpectedError: {}",
					Error
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		// ---- Managed sockets ----
		"registerSocketFactory" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				if !ID.is_empty() {
					crate::MainThreadWrite!(
						State.ManagedSocketFactories,
						Insert(
							ID.clone(),
							json!({ "id": ID, "registeredAt": NowMillis() }),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"unregisterSocketFactory" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.ManagedSocketFactories,
					Remove(&KeyAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"onDidManagedSocketHaveData"
		| "onDidManagedSocketEnd"
		| "onDidManagedSocketClose" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				let Kind = match MethodNameOwned.as_str() {
					"onDidManagedSocketHaveData" => "data",

					"onDidManagedSocketEnd" => "end",

					_ => "close",
				};

				if !ID.is_empty() {
					crate::MainThreadWrite!(
						State.ManagedSocketEvents,
						Append(
							ID,
							json!({
								"at": NowMillis(),
								"kind": Kind,
								"payload": ValueAt(&Parameters, 1),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		// ---- Comments ----
		"registerCommentController" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.CommentControllers,
						Insert(
							Handle.clone(),
							json!({
								"extensionId": ValueAt(&Parameters, 3),
								"handle": Handle,
								"id": KeyAt(&Parameters, 1),
								"label": KeyAt(&Parameters, 2),
								"registeredAt": NowMillis(),
							}),
						)
					);

					EmitCommentsChanged(
						&run_time.Environment,
						"registerController",
						&Handle,
						"",
						Some(json!({
							"extensionId": ValueAt(&Parameters, 3),
							"id": KeyAt(&Parameters, 1),
							"label": KeyAt(&Parameters, 2),
						})),
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"unregisterCommentController" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(
					State.CommentControllers,
					Remove(&Handle)
				);

				crate::MainThreadWrite!(
					State.CommentingRanges,
					Remove(&Handle)
				);

				for Key in State.CommentThreads.Keys() {
					let Belongs = State
						.CommentThreads
						.Get(&Key)
						.and_then(|Thread| {
							Thread
								.get("controllerHandle")
								.and_then(Value::as_str)
								.map(|Text| Text == Handle.as_str())
						})
						.unwrap_or(false);

					if Belongs {
						crate::MainThreadWrite!(
							State.CommentThreads,
							Remove(&Key)
						);
					}
				}

				EmitCommentsChanged(
					&run_time.Environment,
					"unregisterController",
					&Handle,
					"",
					None,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"createCommentThread" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ControllerHandle = KeyAt(&Parameters, 0);

				let ThreadHandle = KeyAt(&Parameters, 1);

				let IsTemplate = match ValueAt(&Parameters, 7) {
					Value::Bool(Flag) => Flag,

					Value::Number(Number) => Number.as_u64().unwrap_or(0) != 0,

					Value::String(Text) => Hosted::Text::Truthy::Fn(&Text),

					_ => false,
				};

				if !ControllerHandle.is_empty() && !ThreadHandle.is_empty() {
					let Key = format!("{}:{}", ControllerHandle, ThreadHandle);

					crate::MainThreadWrite!(
						State.CommentThreads,
						Insert(
							Key,
							json!({
								"controllerHandle": ControllerHandle,
								"editorId": ValueAt(&Parameters, 8),
								"extensionId": ValueAt(&Parameters, 6),
								"isTemplate": IsTemplate,
								"range": ValueAt(&Parameters, 4),
								"threadHandle": ThreadHandle,
								"threadId": KeyAt(&Parameters, 2),
								"uri": ValueAt(&Parameters, 3),
							}),
						)
					);
				}

				// A template thread is created from the workbench's comment
				// widget; ask the extension host to materialize its template
				// through `ExtHostComments$createCommentThreadTemplate`.
				if IsTemplate {
					if let Ok(Controller) = ControllerHandle.parse::<u32>() {
						M!(crate::Environment::CommentsProvider::Emit::SendCreateCommentThreadTemplate::Fn(
							&run_time.Environment,

							Controller,

							ValueAt(&Parameters, 3),

							ValueAt(&Parameters, 4),

							ValueAt(&Parameters, 8),
						)
						.await |> Best_Effort(|Error| dev_log!(
							"cocoon",

							"warn: [MainThreadServices] \
							 createCommentThreadTemplate failed: {}",
							Error
						)));
					}
				}

				EmitCommentsChanged(
					&run_time.Environment,
					"createThread",
					&ControllerHandle,
					&ThreadHandle,
					State
						.CommentThreads
						.Get(&format!("{}:{}", ControllerHandle, ThreadHandle)),
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"updateCommentThread" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ControllerHandle = KeyAt(&Parameters, 0);

				let ThreadHandle = KeyAt(&Parameters, 1);

				let Key = format!("{}:{}", ControllerHandle, ThreadHandle);

				let Changes = ValueAt(&Parameters, 4);

				let WasTemplate = State
					.CommentThreads
					.Get(&Key)
					.and_then(|Thread| {
						Thread.get("isTemplate").and_then(Value::as_bool)
					})
					.unwrap_or(false);

				// The reactor command closure owns its captures; the template
				// range change below still reads `Changes`.
				let ChangesForUpdate = Changes.clone();

				if State.CommentThreads.Contains(&Key) {
					crate::MainThreadWrite!(
						State.CommentThreads,
						UpdateEntry(&Key, move |Thread| {
							Thread.insert(
								"changes".to_string(),
								ChangesForUpdate.clone(),
							);

							Thread.insert(
								"updatedAt".to_string(),
								json!(NowMillis()),
							);
						})
					);
				}

				// A range change on a template thread is mirrored to the ext
				// host through `$updateCommentThreadTemplate`.
				if WasTemplate {
					if let Some(Range) = Changes.get("range").cloned() {
						if let (Ok(Controller), Ok(Thread)) = (
							ControllerHandle.parse::<u32>(),
							ThreadHandle.parse::<u32>(),
						) {
							M!(crate::Environment::CommentsProvider::Emit::SendUpdateCommentThreadTemplate::Fn(
								&run_time.Environment,

								Controller,

								Thread,

								Range,
							)
							.await |> Best_Effort(|Error| dev_log!(
								"cocoon",

								"warn: [MainThreadServices] \
								 updateCommentThreadTemplate failed: {}",
								Error
							)));
						}
					}
				}

				// Every non-empty `CommentThreadChanges` object is mirrored to
				// the ext host through `$updateCommentThread` (the compiled
				// `ExtHostComments.$updateCommentThread` callback), so
				// collapse/state/label/contextValue/visibility changes reach
				// the extension's comment thread, not only template ranges.
				if Changes.is_object()
					&& !Changes
						.as_object()
						.map(|Object| Object.is_empty())
						.unwrap_or(true)
				{
					if let (Ok(Controller), Ok(Thread)) = (
						ControllerHandle.parse::<u32>(),
						ThreadHandle.parse::<u32>(),
					) {
						M!(crate::Environment::CommentsProvider::Emit::SendUpdateCommentThread::Fn(
							&run_time.Environment,

							Controller,

							Thread,

							Changes.clone(),
						)
						.await |> Best_Effort(|Error| dev_log!(
							"cocoon",

							"warn: [MainThreadServices] updateCommentThread \
							 callback failed: {}",
							Error
						)));
					}
				}

				EmitCommentsChanged(
					&run_time.Environment,
					"updateThread",
					&ControllerHandle,
					&ThreadHandle,
					State.CommentThreads.Get(&Key),
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"deleteCommentThread" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ControllerHandle = KeyAt(&Parameters, 0);

				let ThreadHandle = KeyAt(&Parameters, 1);

				crate::MainThreadWrite!(
					State.CommentThreads,
					Remove(&format!("{}:{}", ControllerHandle, ThreadHandle))
				);

				if let (Ok(Controller), Ok(Thread)) = (
					ControllerHandle.parse::<u32>(),
					ThreadHandle.parse::<u32>(),
				) {
					M!(crate::Environment::CommentsProvider::Emit::SendDeleteCommentThread::Fn(
						&run_time.Environment,

						Controller,

						Thread,
					)
					.await |> Best_Effort(|Error| dev_log!(
						"cocoon",

						"warn: [MainThreadServices] deleteCommentThread \
						 callback failed: {}",
						Error
					)));
				}

				EmitCommentsChanged(
					&run_time.Environment,
					"deleteThread",
					&ControllerHandle,
					&ThreadHandle,
					None,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"hideCommentThread" | "revealCommentThread" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ControllerHandle = KeyAt(&Parameters, 0);

				let ThreadHandle = KeyAt(&Parameters, 1);

				let Key = format!("{}:{}", ControllerHandle, ThreadHandle);

				let Visible = MethodNameOwned == "revealCommentThread";

				crate::MainThreadWrite!(
					State.CommentThreads,
					UpdateEntry(&Key, move |Thread| {
						Thread.insert("visible".to_string(), json!(Visible));
					})
				);

				// Revealing a thread makes its comment active in the workbench;
				// tell the ext host through `$setActiveComment`.
				if Visible {
					if let (Ok(Controller), Ok(Thread)) = (
						ControllerHandle.parse::<u32>(),
						ThreadHandle.parse::<u32>(),
					) {
						let mut Info = json!({ "commentThreadHandle": Thread });

						let Unique = ValueAt(&Parameters, 2);

						if Unique.is_number() {
							if let Some(Object) = Info.as_object_mut() {
								Object.insert(
									"uniqueIdInThread".to_string(),
									Unique,
								);
							}
						}

						M!(crate::Environment::CommentsProvider::Emit::SendSetActiveComment::Fn(
							&run_time.Environment,

							Controller,

							Info,
						)
						.await |> Best_Effort(|Error| dev_log!(
							"cocoon",

							"warn: [MainThreadServices] setActiveComment \
							 callback failed: {}",
							Error
						)));
					}
				}

				EmitCommentsChanged(
					&run_time.Environment,
					if Visible { "revealThread" } else { "hideThread" },
					&ControllerHandle,
					&ThreadHandle,
					State.CommentThreads.Get(&Key),
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"updateCommentControllerFeatures" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(
					State.CommentControllers,
					UpdateEntry(&Handle, move |Controller| {
						Controller.insert(
							"features".to_string(),
							ValueAt(&Parameters, 1),
						);
					})
				);

				EmitCommentsChanged(
					&run_time.Environment,
					"updateControllerFeatures",
					&Handle,
					"",
					None,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"updateCommentingRanges" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				let ResourceHints = ValueAt(&Parameters, 1);

				let EmittedHints = if ResourceHints.is_null() {
					None
				} else {
					Some(ResourceHints.clone())
				};

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.CommentingRanges,
						Insert(
							Handle.clone(),
							json!({
								"resourceHints": ResourceHints,
								"updatedAt": NowMillis(),
							}),
						)
					);
				}

				EmitCommentsChanged(
					&run_time.Environment,
					"updateCommentingRanges",
					&Handle,
					"",
					EmittedHints,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"createCommentThreadsView" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.CommentThreadsViews,
						Insert(
							Handle.clone(),
							json!({
								"handle": Handle,
								"uri": ValueAt(&Parameters, 1),
							}),
						)
					);
				}

				EmitCommentsChanged(
					&run_time.Environment,
					"createView",
					&Handle,
					"",
					None,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"disposeCommentThreadsView" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.CommentThreadsViews,
					Remove(&KeyAt(&Parameters, 0))
				);

				EmitCommentsChanged(
					&run_time.Environment,
					"disposeView",
					&KeyAt(&Parameters, 0),
					"",
					None,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"runCommentThreadAction" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.CommentThreadsViews,
						UpdateEntry(&Handle, move |View| {
							View.insert(
								"lastAction".to_string(),
								json!({
									"actionId": ValueAt(&Parameters, 1),
									"at": NowMillis(),
									"text": ValueAt(&Parameters, 2),
								}),
							);
						})
					);
				}

				EmitCommentsChanged(
					&run_time.Environment,
					"runViewAction",
					&Handle,
					"",
					None,
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		// ---- Link presentation ----
		"registerLinkPresentationProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.LinkPresentationProviders,
						Insert(
							Handle.clone(),
							json!({
								"extensionId": ValueAt(&Parameters, 1),
								"handle": Handle,
								"id": KeyAt(&Parameters, 2),
								"registeredAt": NowMillis(),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"unregisterLinkPresentationProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(
					State.LinkPresentationProviders,
					Remove(&Handle)
				);

				let mut Disposed:Vec<String> = Vec::new();

				for Key in State.LinkPresentationWatchers.Keys() {
					let Belongs = State
						.LinkPresentationWatchers
						.Get(&Key)
						.and_then(|Watcher| {
							Watcher
								.get("providerHandle")
								.and_then(Value::as_str)
								.map(|Text| Text == Handle.as_str())
						})
						.unwrap_or(false);

					if Belongs {
						crate::MainThreadWrite!(
							State.LinkPresentationWatchers,
							Remove(&Key)
						);

						Disposed.push(Key);
					}
				}

				for Key in Disposed {
					if let Ok(Handle) = Key.parse::<u32>() {
						M!(SendLinkPresentationDispose(
							&run_time.Environment,

							Handle,
						)
						.await |> Best_Effort(|Error| dev_log!(
								"cocoon",

								"warn: [MainThreadServices] disposeLinkPresentationWatcher \
								 failed: {}",
								Error
							)));
					}
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"createLinkPresentationWatcher" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				let ProviderID = KeyAt(&Parameters, 1);

				let ProviderHandle =
					LinkPresentationProviderHandleOf(State, &ProviderID);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.LinkPresentationWatchers,
						Insert(
							Handle.clone(),
							json!({
								"createdAt": NowMillis(),
								"handle": Handle.clone(),
								"kind": ValueAt(&Parameters, 2),
								"presentation": Value::Null,
								"providerHandle": ProviderHandle.map(|Value_| Value_.to_string()),
								"providerId": ProviderID.clone(),
								"resource": ValueAt(&Parameters, 3),
							}),
						)
					);
				}

				// A watcher backed by an extension-registered provider asks the
				// ext host for the provider's initial presentation. The same
				// numeric handle is used on both sides so provider updates
				// pushed through `$acceptLinkPresentationProviderData` can be
				// re-delivered to the consumer watcher.
				if let (Ok(Handle), Some(ProviderHandle)) =
					(Handle.parse::<u32>(), ProviderHandle)
				{
					let Resource = ValueAt(&Parameters, 3);

					match SendLinkPresentationCreateWatcher(
						&run_time.Environment,
						Handle,
						ProviderHandle,
						Resource,
					)
					.await
					{
						Ok(Presentation) => {
							// The reactor command closure owns its captures;
							// `SendLinkPresentationAccept` still needs the
							// value.
							let PresentationForUpdate = Presentation.clone();

							crate::MainThreadWrite!(
								State.LinkPresentationWatchers,
								UpdateEntry(
									&Handle.to_string(),
									move |Watcher| {
										Watcher.insert(
											"presentation".to_string(),
											PresentationForUpdate.clone(),
										);
									},
								)
							);

							M!(SendLinkPresentationAccept(
								&run_time.Environment,

								Handle,

								Presentation,
							)
							.await |> Best_Effort(|Error| dev_log!(
									"cocoon",

									"warn: [MainThreadServices] acceptLinkPresentation \
									 failed: {}",
									Error
								)));
						},

						Err(Error) => {
							dev_log!(
								"cocoon",
								"warn: [MainThreadServices] \
								 createLinkPresentationWatcher failed: {}",
								Error
							);

							let Unavailable = json!({
								"kind": ValueAt(&Parameters, 2),
								"status": {
									"kind": "error",
									"label": "Not available",
								},
								"tooltip": "The link presentation provider failed to load.",
								"ariaLabel": "Link presentation is not available",
							});

							// swallow-policy: justified: ext-host
							// link-presentation notification is
							// fire-and-forget; transport failure is an expected
							// failure
							let _ = SendLinkPresentationAccept(
								&run_time.Environment,
								Handle,
								Unavailable,
							)
							.await;
						},
					}
				} else if let Ok(Handle) = Handle.parse::<u32>() {
					// No extension provider matches the requested id: tell the
					// ext host watcher the presentation is unavailable instead
					// of leaving it in its loading state forever.
					let Unavailable = json!({
						"kind": ValueAt(&Parameters, 2),
						"status": {
							"kind": "error",
							"label": "Not available",
						},
						"tooltip": "The selected link presentation provider does not accept this resource.",
						"ariaLabel": "Link presentation is not available",
					});

					// swallow-policy: justified: ext-host link-presentation
					// notification is fire-and-forget; transport failure is an
					// expected failure
					let _ = SendLinkPresentationAccept(
						&run_time.Environment,
						Handle,
						Unavailable,
					)
					.await;
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"disposeLinkPresentationWatcher" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.LinkPresentationWatchers,
					Remove(&KeyAt(&Parameters, 0))
				);

				if let Ok(Handle) = KeyAt(&Parameters, 0).parse::<u32>() {
					M!(SendLinkPresentationDispose(
						&run_time.Environment,

						Handle,
					)
					.await |> Best_Effort(|Error| dev_log!(
							"cocoon",

							"warn: [MainThreadServices] disposeLinkPresentationWatcher \
							 failed: {}",
							Error
						)));
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"acceptLinkPresentationProviderData" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				// The reactor command closure owns its captures; keep
				// `Parameters` for the acceptance reply below.
				let PresentationForUpdate = ValueAt(&Parameters, 1);

				crate::MainThreadWrite!(
					State.LinkPresentationWatchers,
					UpdateEntry(&Handle, move |Watcher| {
						Watcher.insert(
							"presentation".to_string(),
							PresentationForUpdate,
						);
					},)
				);

				if let Ok(Handle) = Handle.parse::<u32>() {
					M!(SendLinkPresentationAccept(
						&run_time.Environment,

						Handle,

						ValueAt(&Parameters, 1),
					)
					.await |> Best_Effort(|Error| dev_log!(
							"cocoon",

							"warn: [MainThreadServices] acceptLinkPresentation \
							 failed: {}",
							Error
						)));
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		// ---- Profile content, remote agent hosts, share, URI openers, labels,
		// code mappers ----
		"registerProfileContentHandler" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				if !ID.is_empty() {
					crate::MainThreadWrite!(
						State.ProfileContentHandlers,
						Insert(
							ID.clone(),
							json!({
								"description": KeyAt(&Parameters, 2),
								"extensionId": ValueAt(&Parameters, 3),
								"id": ID,
								"name": KeyAt(&Parameters, 1),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"unregisterProfileContentHandler" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(
					State.ProfileContentHandlers,
					Remove(&ID)
				);

				crate::MainThreadWrite!(State.ProfileContent, Remove(&ID));

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"registerRemoteAgentHost" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.RemoteAgentHosts,
						Insert(
							Handle.clone(),
							json!({
								"data": ValueAt(&Parameters, 1),
								"handle": Handle,
								"registeredAt": NowMillis(),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"unregisterRemoteAgentHost" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.RemoteAgentHosts,
					Remove(&KeyAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"registerShareProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.ShareProviders,
						Insert(
							Handle.clone(),
							json!({
								"handle": Handle,
								"id": KeyAt(&Parameters, 2),
								"label": KeyAt(&Parameters, 3),
								"priority": ValueAt(&Parameters, 4),
								"registeredAt": NowMillis(),
								"selector": ValueAt(&Parameters, 1),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"unregisterShareProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.ShareProviders,
					Remove(&KeyAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"registerUriOpener" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				let Schemes = URIOpenerSchemesOf(&ValueAt(&Parameters, 1));

				let ExtensionID =
					URIOpenerExtensionIDOf(&ValueAt(&Parameters, 2));

				let Label = KeyAt(&Parameters, 3);

				let Options = ValueAt(&Parameters, 4);

				let Priority = URIOpenerPriorityOf(&Options);

				if !ID.is_empty() {
					crate::MainThreadWrite!(
						State.URIOpeners,
						Insert(
							ID.clone(),
							json!({
								"extensionId": ExtensionID.clone(),
								"id": ID.clone(),
								"kind": "externalUriOpener",
								"label": Label.clone(),
								"options": Options.clone(),
								"priority": Priority,
								"registeredAt": NowMillis(),
								"schemes": Schemes.clone(),
								"state": "Registered",
							}),
						)
					);

					MirrorExternalURIOpener(
						&run_time,
						&Schemes,
						&ExtensionID,
						&ID,
					)
					.await;
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"unregisterUriOpener" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(State.URIOpeners, Remove(&ID));

				run_time
					.Environment
					.ApplicationState
					.Feature
					.RemoveExternalURIOpenersByOpenerID(&ID)
					.await;

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"registerResourceLabelFormatter" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.ResourceLabelFormatters,
						Insert(
							Handle.clone(),
							json!({
								"formatter": ValueAt(&Parameters, 1),
								"handle": Handle,
								"registeredAt": NowMillis(),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"unregisterResourceLabelFormatter" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.ResourceLabelFormatters,
					Remove(&KeyAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"registerCodeMapperProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.CodeMapperProviders,
						Insert(
							Handle.clone(),
							json!({
								"handle": Handle,
								"label": KeyAt(&Parameters, 1),
								"registeredAt": NowMillis(),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		// MainThreadCodeMapper.$handleProgress(requestId, data): record the
		// streamed edit progress for a code-mapper request.
		"handleProgress" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let RequestID = KeyAt(&Parameters, 0);

				if !RequestID.is_empty() {
					crate::MainThreadWrite!(
						State.CodeMapperProgress,
						Append(RequestID, ValueAt(&Parameters, 1))
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"unregisterCodeMapperProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.CodeMapperProviders,
					Remove(&KeyAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		// ---- Browsers, CDP and network connections ----
		"openBrowserTab" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let URL = KeyAt(&Parameters, 0);

				let ID = format!(
					"browser-tab-{}",
					crate::MainThreadNext!(State.NextBrowserTabID)
				);

				let Tab = json!({
					"favicon": Value::Null,
					"id": ID,
					"openedAt": NowMillis(),
					"options": ValueAt(&Parameters, 2),
					"title": URL,
					"url": URL,
					"viewColumn": ValueAt(&Parameters, 1),
				});

				crate::MainThreadWrite!(
					State.BrowserTabs,
					Insert(ID.clone(), Tab.clone())
				);

				M!(crate::Vine::Client::Dispatch::SendNotification::Fn(
					"cocoon-main".to_string(),

					"ExtHostBrowsers$onDidOpenBrowserTab".to_string(),

					json!({ "dto": Tab }),
				)
				.await |> Best_Effort(|Error| dev_log!(
					"cocoon",

					"warn: [MainThreadServices] onDidOpenBrowserTab \
					 failed: {:?}",
					Error
				)));

				M!(crate::Vine::Client::Dispatch::SendNotification::Fn(
					"cocoon-main".to_string(),

					"ExtHostBrowsers$onDidChangeActiveBrowserTab"
						.to_string(),

					json!({ "browserId": ID }),
				)
				.await |> Best_Effort(|Error| dev_log!(
					"cocoon",

					"warn: [MainThreadServices] \
					 onDidChangeActiveBrowserTab failed: {:?}",
					Error
				)));

				Ok(Tab)
			})
		},

		"closeBrowserTab" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let BrowserID = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(State.BrowserTabs, Remove(&BrowserID));

				M!(crate::Vine::Client::Dispatch::SendNotification::Fn(
					"cocoon-main".to_string(),

					"ExtHostBrowsers$onDidCloseBrowserTab".to_string(),

					json!({ "browserId": BrowserID }),
				)
				.await |> Best_Effort(|Error| dev_log!(
					"cocoon",

					"warn: [MainThreadServices] onDidCloseBrowserTab \
					 failed: {:?}",
					Error
				)));

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"startCDPSession" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let SessionID = KeyAt(&Parameters, 0);

				if !SessionID.is_empty() {
					crate::MainThreadWrite!(
						State.CDPSessions,
						Insert(
							SessionID.clone(),
							json!({
								"browserId": KeyAt(&Parameters, 1),
								"messages": [],
								"sessionId": SessionID,
								"startedAt": NowMillis(),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"closeCDPSession" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let SessionID = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(State.CDPSessions, Remove(&SessionID));

				M!(crate::Vine::Client::Dispatch::SendNotification::Fn(
					"cocoon-main".to_string(),

					"ExtHostBrowsers$onCDPSessionClosed".to_string(),

					json!({ "sessionId": SessionID }),
				)
				.await |> Best_Effort(|Error| dev_log!(
					"cocoon",

					"warn: [MainThreadServices] onCDPSessionClosed \
					 failed: {:?}",
					Error
				)));

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"sendCDPMessage" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let SessionID = KeyAt(&Parameters, 0);

				if !SessionID.is_empty() {
					crate::MainThreadWrite!(
						State.CDPSessions,
						UpdateEntry(&SessionID, move |Session| {
							let Messages = Session
								.entry("messages".to_string())
								.or_insert_with(|| json!([]));

							if let Some(Array) = Messages.as_array_mut() {
								Array.push(ValueAt(&Parameters, 1));
							}
						})
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"openNetworkConnection" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = format!(
					"network-{}",
					crate::MainThreadNext!(State.NextConnectionID)
				);

				crate::MainThreadWrite!(
					State.NetworkConnections,
					Insert(
						ID.clone(),
						json!({
							"chunks": [],
							"id": ID,
							"openedAt": NowMillis(),
							"options": ValueAt(&Parameters, 0),
						}),
					)
				);

				Ok(json!(ID))
			})
		},

		"closeNetworkConnection" | "endNetworkConnection" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.NetworkConnections,
					Remove(&KeyAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"writeNetworkConnection" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				if !ID.is_empty() {
					crate::MainThreadWrite!(
						State.NetworkConnections,
						UpdateEntry(&ID, move |Connection| {
							let Chunks = Connection
								.entry("chunks".to_string())
								.or_insert_with(|| json!([]));

							if let Some(Array) = Chunks.as_array_mut() {
								Array.push(ValueAt(&Parameters, 1));
							}
						})
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"readNetworkConnection" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ID = KeyAt(&Parameters, 0);

				let Chunks = State
					.NetworkConnections
					.Get(&ID)
					.and_then(|Connection| Connection.get("chunks").cloned())
					.unwrap_or_else(|| json!([]));

				if !ID.is_empty() {
					crate::MainThreadWrite!(
						State.NetworkConnections,
						UpdateEntry(&ID, |Connection| {
							Connection.insert("chunks".to_string(), json!([]));
						})
					);
				}

				Ok(Chunks)
			})
		},

		// ---- Extension locks, activation and performance ----
		"acquireExtensionLock" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let CallID = KeyAt(&Parameters, 0);

				let ExtensionID = KeyAt(&Parameters, 1);

				if !CallID.is_empty() {
					crate::MainThreadWrite!(
						State.ExtensionLocks,
						Insert(
							CallID.clone(),
							json!({
								"acquiredAt": NowMillis(),
								"callId": CallID,
								"extensionId": ExtensionID,
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"releaseExtensionLock" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.ExtensionLocks,
					Remove(&KeyAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"activateExtension" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ExtensionID = KeyAt(&Parameters, 0);

				if !ExtensionID.is_empty() {
					if !State.Extensions.Contains(&ExtensionID) {
						crate::MainThreadWrite!(
							State.Extensions,
							Insert(
								ExtensionID.clone(),
								json!({ "extensionId": ExtensionID }),
							)
						);
					}

					crate::MainThreadWrite!(
						State.Extensions,
						UpdateEntry(&ExtensionID, move |Extension| {
							Extension
								.insert("active".to_string(), json!(false));

							Extension.insert(
								"activateRequestedAt".to_string(),
								json!(NowMillis()),
							);

							Extension.insert(
								"reason".to_string(),
								ValueAt(&Parameters, 1),
							);

							Extension.insert(
								"state".to_string(),
								json!("activating"),
							);

							Extension.remove("error");

							Extension.remove("failedAt");

							Extension.remove("missingExtensionDependency");
						})
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"onWillActivateExtension" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ExtensionID = KeyText(&ValueAt(&Parameters, 0));

				if !ExtensionID.is_empty() {
					if !State.Extensions.Contains(&ExtensionID) {
						crate::MainThreadWrite!(
							State.Extensions,
							Insert(
								ExtensionID.clone(),
								json!({ "extensionId": ExtensionID }),
							)
						);
					}

					crate::MainThreadWrite!(
						State.Extensions,
						UpdateEntry(&ExtensionID, |Extension| {
							Extension
								.insert("active".to_string(), json!(false));

							Extension.insert(
								"state".to_string(),
								json!("activating"),
							);

							Extension.insert(
								"willActivateAt".to_string(),
								json!(NowMillis()),
							);

							Extension.remove("error");

							Extension.remove("failedAt");

							Extension.remove("missingExtensionDependency");
						})
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"onDidActivateExtension" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ExtensionID = KeyText(&ValueAt(&Parameters, 0));

				if !ExtensionID.is_empty() {
					if !State.Extensions.Contains(&ExtensionID) {
						crate::MainThreadWrite!(
							State.Extensions,
							Insert(
								ExtensionID.clone(),
								json!({ "extensionId": ExtensionID }),
							)
						);
					}

					crate::MainThreadWrite!(
						State.Extensions,
						UpdateEntry(&ExtensionID, move |Extension| {
							Extension.insert("active".to_string(), json!(true));

							Extension.insert(
								"state".to_string(),
								json!("activated"),
							);

							Extension.insert(
								"activatedAt".to_string(),
								json!(NowMillis()),
							);

							Extension.insert(
								"activationTimes".to_string(),
								json!({
									"activateCallTime": ValueAt(&Parameters, 2),
									"activateResolvedTime": ValueAt(&Parameters, 3),
									"codeLoadingTime": ValueAt(&Parameters, 1),
								}),
							);

							Extension.insert(
								"reason".to_string(),
								ValueAt(&Parameters, 4),
							);

							Extension.remove("error");

							Extension.remove("failedAt");

							Extension.remove("missingExtensionDependency");
						})
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"onExtensionActivationError" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ExtensionID = KeyText(&ValueAt(&Parameters, 0));

				if !ExtensionID.is_empty() {
					if !State.Extensions.Contains(&ExtensionID) {
						crate::MainThreadWrite!(
							State.Extensions,
							Insert(
								ExtensionID.clone(),
								json!({ "extensionId": ExtensionID }),
							)
						);
					}

					crate::MainThreadWrite!(
						State.Extensions,
						UpdateEntry(&ExtensionID, move |Extension| {
							Extension
								.insert("active".to_string(), json!(false));

							Extension
								.insert("state".to_string(), json!("failed"));

							Extension.insert(
								"error".to_string(),
								ValueAt(&Parameters, 1),
							);

							Extension.insert(
								"missingExtensionDependency".to_string(),
								ValueAt(&Parameters, 2),
							);

							Extension.insert(
								"failedAt".to_string(),
								json!(NowMillis()),
							);
						})
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"onExtensionRuntimeError" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let ExtensionID = KeyText(&ValueAt(&Parameters, 0));

				if !ExtensionID.is_empty() {
					if !State.Extensions.Contains(&ExtensionID) {
						crate::MainThreadWrite!(
							State.Extensions,
							Insert(
								ExtensionID.clone(),
								json!({ "extensionId": ExtensionID }),
							)
						);
					}

					crate::MainThreadWrite!(
						State.Extensions,
						UpdateEntry(&ExtensionID, move |Extension| {
							let Errors = Extension
								.entry("runtimeErrors".to_string())
								.or_insert_with(|| json!([]));

							if let Some(Array) = Errors.as_array_mut() {
								Array.push(json!({
									"at": NowMillis(),
									"error": ValueAt(&Parameters, 1),
								}));
							}
						})
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"setPerformanceMarks" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.PerformanceMarks,
					Insert("marks".to_string(), ValueAt(&Parameters, 0))
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		// ---- Custom editor / document events ----
		"onContentChange"
		| "onDidEdit"
		| "onDidChangeCustomEditorOutline"
		| "onDidChangeCustomTextEditorSelection" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.DocumentEvents,
					Append(
						MethodNameOwned.clone(),
						json!({
							"at": NowMillis(),
							"parameters": Parameters.clone(),
						}),
					)
				);

				// Full custom-editor document state lives in
				// `Environment::CustomEditorProvider` and is mirrored into
				// `ApplicationState.Feature.Markers.ActiveCustomDocuments`.
				// The ext-host relays carry no document text, so the Sky
				// document update is an `sky://editor/apply-text-edits` event
				// with the dirty/edit/outline/selection metadata and an empty
				// `edits` array; Sky's custom-editor working-copy model
				// consumes phase/editID/label/dirty, while the webview content
				// itself is pushed by the extension over the existing webview
				// channels.
				let ApplicationHandle = &run_time.Environment.ApplicationHandle;

				match MethodNameOwned.as_str() {
					"onDidEdit" => {
						let Resource = URIText(
							&CustomEditorResourceParameterAt(&Parameters, 0),
						);

						let ViewType = KeyText(&CustomEditorParameterAt(
							&Parameters,
							1,
							"viewType",
						));

						let EditID = CustomEditorIntAt(&Parameters, 2, "editID")
							.max(0) as u32;

						let Label = KeyText(&CustomEditorParameterAt(
							&Parameters,
							3,
							"label",
						));

						if !Resource.is_empty() && !ViewType.is_empty() {
							let Document = crate::Environment::CustomEditorProvider::Documents::NoteCustomEditorEdit::Fn(
								ApplicationHandle,

								&ViewType,

								&Resource,

								EditID,

								&Label,
							);

							if let Some(Document) = Document {
								#[cfg(not(feature = "ReactorDiagnostics"))]
								run_time
									.Environment
									.MirrorCustomEditorDocument(&Document);

								#[cfg(feature = "ReactorDiagnostics")]
								run_time
									.Environment
									.MirrorCustomEditorDocument(&Document)
									.await;
							}
						}
					},

					"onContentChange" => {
						let Resource = URIText(
							&CustomEditorResourceParameterAt(&Parameters, 0),
						);

						let ViewType = KeyText(&CustomEditorParameterAt(
							&Parameters,
							1,
							"viewType",
						));

						if !Resource.is_empty() && !ViewType.is_empty() {
							let Document = crate::Environment::CustomEditorProvider::Documents::NoteCustomEditorContentChange::Fn(
								ApplicationHandle,

								&ViewType,

								&Resource,
							);

							if let Some(Document) = Document {
								#[cfg(not(feature = "ReactorDiagnostics"))]
								run_time
									.Environment
									.MirrorCustomEditorDocument(&Document);

								#[cfg(feature = "ReactorDiagnostics")]
								run_time
									.Environment
									.MirrorCustomEditorDocument(&Document)
									.await;
							}
						}
					},

					"onDidChangeCustomEditorOutline" => {
						let Handle = KeyText(&CustomEditorParameterAt(
							&Parameters,
							0,
							"handle",
						));

						let Version =
							CustomEditorIntAt(&Parameters, 1, "version");

						let Symbols =
							CustomEditorParameterAt(&Parameters, 2, "symbols");

						let Active =
							CustomEditorIntAt(&Parameters, 3, "active");

						if !Handle.is_empty() {
							let Document = crate::Environment::CustomEditorProvider::Documents::NoteCustomEditorOutline::Fn(
								ApplicationHandle,

								&Handle,

								Version,

								Symbols,

								Active,
							);

							if let Some(Document) = Document {
								#[cfg(not(feature = "ReactorDiagnostics"))]
								run_time
									.Environment
									.MirrorCustomEditorDocument(&Document);

								#[cfg(feature = "ReactorDiagnostics")]
								run_time
									.Environment
									.MirrorCustomEditorDocument(&Document)
									.await;
							}
						}
					},

					"onDidChangeCustomTextEditorSelection" => {
						let Handle = KeyText(&CustomEditorParameterAt(
							&Parameters,
							0,
							"handle",
						));

						let Selection = CustomEditorParameterAt(
							&Parameters,
							1,
							"selection",
						);

						if !Handle.is_empty() {
							let Document = crate::Environment::CustomEditorProvider::Documents::NoteCustomEditorSelection::Fn(
								ApplicationHandle,

								&Handle,

								Selection,
							);

							if let Some(Document) = Document {
								#[cfg(not(feature = "ReactorDiagnostics"))]
								run_time
									.Environment
									.MirrorCustomEditorDocument(&Document);

								#[cfg(feature = "ReactorDiagnostics")]
								run_time
									.Environment
									.MirrorCustomEditorDocument(&Document)
									.await;
							}
						}
					},

					_ => {},
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		// A text-document-content provider fired `onDidChange`: replace the
		// open document's content, push the replacement to the workbench
		// (`sky://editor/apply-text-edits`) and tell the owning extension host
		// through the existing `$acceptModelChanged` full-content channel so
		// its document mirror sees the new version.
		"onVirtualDocumentChange" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				crate::MainThreadWrite!(
					State.DocumentEvents,
					Append(
						"onVirtualDocumentChange".to_string(),
						json!({
							"at": NowMillis(),
							"parameters": Parameters.clone(),
						}),
					)
				);

				let (URIValue, ContentValue) = match &Parameters {
					Value::Array(_) => {
						(ValueAt(&Parameters, 0), ValueAt(&Parameters, 1))
					},

					Value::Object(Object) => {
						(
							Object
								.get("uri")
								.or_else(|| Object.get("uriComponents"))
								.cloned()
								.unwrap_or(Value::Null),
							Object
								.get("value")
								.or_else(|| Object.get("content"))
								.cloned()
								.unwrap_or(Value::Null),
						)
					},

					_ => (Value::Null, Value::Null),
				};

				let Content = match ContentValue {
					Value::String(Text) => Text,

					_ => {
						dev_log!(
							"model",
							"warn: [MainThreadServices] onVirtualDocumentChange \
							 received no string content; ignoring"
						);

						return Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::Struct::New(
								"Effect:MainThreadServices",
							),
						);
					},
				};

				let URI = match crate::VSCode::base::common::uri::URI::from::Fn(
					&URIValue,
				) {
					Ok(URI) => URI,

					Err(Error) => {
						dev_log!(
							"model",
							"warn: [MainThreadServices] onVirtualDocumentChange \
							 received invalid URI: {}",
							Error
						);

						return Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::Struct::New(
								"Effect:MainThreadServices",
							),
						);
					},
				};

				let mut UpdateOutcome = None;

				let mut NewVersion = 0i64;

				let mut FullRange = None;

				let mut UpdateDocument = |_:&str,
				                          Document:&mut crate::ApplicationState::DTO::Document::DocumentStateDTO::Struct| {
					let LastLine =
						Document.Lines.last().cloned().unwrap_or_default();

					let EndLine = Document.Lines.len().max(1);

					let EndColumn = LastLine.encode_utf16().count() + 1;

					let Version = Document.Version + 1;

					let Outcome = Document.ApplyChanges(
						Version,

						&Value::String(Content.clone()),

						false,
					);

					if Outcome.is_ok() {
						NewVersion = Version;

						FullRange = Some(json!({
							"endColumn": EndColumn,
							"endLineNumber": EndLine,
							"startColumn": 1,
							"startLineNumber": 1,
						}));
					}

					UpdateOutcome = Some(Outcome);
				};

				#[cfg(not(feature = "ReactorDocuments"))]
				run_time
					.Environment
					.ApplicationState
					.Feature
					.Documents
					.OpenDocuments
					.update(URI.as_str(), |Key:&String, Document| {
						UpdateDocument(Key.as_str(), Document)
					});

				#[cfg(feature = "ReactorDocuments")]
				run_time
					.Environment
					.ApplicationState
					.Feature
					.Documents
					.OpenDocuments
					.update(URI.as_str(), UpdateDocument)
					.await;

				match UpdateOutcome {
					Some(Ok(Outcome)) if Outcome.ShouldNotify() => {},

					Some(Ok(_)) => {
						dev_log!(
							"model",
							"warn: [MainThreadServices] Ignoring stale virtual \
							 document change for {}",
							URI
						);

						return Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::Struct::New(
								"Effect:MainThreadServices",
							),
						);
					},

					Some(Err(Error)) => {
						dev_log!(
							"model",
							"warn: [MainThreadServices] Failed to apply virtual \
							 document change for {}: {}",
							URI,
							Error
						);

						return Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::Struct::New(
								"Effect:MainThreadServices",
							),
						);
					},

					None => {
						dev_log!(
							"model",
							"warn: [MainThreadServices] Received virtual document \
							 change for unknown document: {}",
							URI
						);

						return Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::Struct::New(
								"Effect:MainThreadServices",
							),
						);
					},
				}

				let URIString = URI.to_string();

				if let Some(Range) = FullRange {
					match crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						Common::IPC::SkyEvent::Enum::EditorApplyTextEdits
							.AsStr(),
						json!({
							"edits": [{
								"range": Range,
								"text": Content.clone(),
							}],
							"uri": URIString.clone(),
						}),
					) {
						Err(Error) => {
							dev_log!(
								"model",
								"warn: [MainThreadServices] Failed to emit \
								 virtual document change: {}",
								Error
							);
						},

						Ok(_) => {},
					}
				}

				let SideCar = match crate::Environment::LanguageFeatureProvider::ProviderLookup::Lookup::GetMatchingProvider::Fn(
					run_time.Environment.as_ref(),

					&URI,

					ProviderType::Enum::TextDocumentContent,
				)
				.await
				{
					Ok(Some(Registration))

						if !Registration.SideCarIdentifier.is_empty() =>
					{
						Registration.SideCarIdentifier
					},

					_ => "cocoon-main".to_string(),
				};

				let Provider:Arc<dyn IPC::Provider::Trait> =
					run_time.Environment.Require();

				let ModelChanged = json!([
					{ "$mid": 1, "external": URIString },

					{
						"changes": [],
						"content": Content,
						"isDirty": false,
						"isRedoing": false,
						"isUndoing": false,
						"versionId": NewVersion,
					}
				]);

				match Provider
					.SendNotificationToSideCar(
						SideCar,
						"$acceptModelChanged".to_string(),
						ModelChanged,
					)
					.await
				{
					Err(Error) => {
						dev_log!(
							"model",
							"warn: [MainThreadServices] Failed to send \
							 $acceptModelChanged for virtual document {}: {}",
							URI,
							Error
						);
					},

					Ok(_) => {},
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		// ---- Automation ----
		"onDidChangeDetails" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					crate::MainThreadWrite!(
						State.AutomationStates,
						Insert(
							format!("details:{}", Handle),
							json!({
								"at": NowMillis(),
								"details": ValueAt(&Parameters, 1),
							}),
						)
					);
				}

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"onDidChangeIntegration" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(
					State.AutomationProviders,
					UpdateEntry(&Handle, move |Provider| {
						Provider.insert(
							"integration".to_string(),
							ValueAt(&Parameters, 1),
						);

						Provider.insert(
							"changedAt".to_string(),
							json!(NowMillis()),
						);
					})
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"onDidChangeProvider" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(
					State.AutomationProviders,
					UpdateEntry(&Handle, |Provider| {
						Provider.insert(
							"changedAt".to_string(),
							json!(NowMillis()),
						);
					})
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"runAutomation" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				let Request = ValueAt(&Parameters, 1);

				let RunID = format!(
					"automation-run-{}",
					crate::MainThreadNext!(State.NextAutomationID)
				);

				let mut Run = Request;

				if let Some(Object) = Run.as_object_mut() {
					Object.insert("handle".to_string(), json!(Handle));

					Object.insert("id".to_string(), json!(RunID));

					Object.insert("startedAt".to_string(), json!(NowMillis()));

					Object.insert("state".to_string(), json!("running"));
				}

				crate::MainThreadWrite!(
					State.AutomationRuns,
					Insert(RunID, Run.clone())
				);

				Ok(Run)
			})
		},

		"reconcileAutomationRun" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				let RunID = KeyAt(&Parameters, 1);

				crate::MainThreadWrite!(
					State.AutomationRuns,
					UpdateEntry(&RunID, move |Run| {
						Run.insert(
							"reconciledAt".to_string(),
							json!(NowMillis()),
						);

						Run.insert("reconciledBy".to_string(), json!(Handle));
					})
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		"writeAutomationState" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				let ExpectedRevision =
					ValueAt(&Parameters, 1).as_u64().unwrap_or(0);

				let ValueText = KeyAt(&Parameters, 2);

				let Current = State
					.AutomationStates
					.Get(&Handle)
					.and_then(|Entry| {
						Entry.get("revision").and_then(Value::as_u64)
					})
					.unwrap_or(0);

				let Revision = if ExpectedRevision == Current {
					Current + 1
				} else {
					Current
				};

				crate::MainThreadWrite!(
					State.AutomationStates,
					Insert(
						Handle.clone(),
						json!({
							"handle": Handle,
							"revision": Revision,
							"updatedAt": NowMillis(),
							"value": ValueText,
						}),
					)
				);

				Ok(json!({
					"configuration": {},
					"revision": Revision,
					"runs": [],
					"state": {
						"revision": Revision,
						"value": ValueText,
					},
				}))
			})
		},

		"disableAutomation" => {
			effect!(run_time, {
				let State = &run_time
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Services;

				let Handle = KeyAt(&Parameters, 0);

				crate::MainThreadWrite!(
					State.AutomationStates,
					UpdateEntry(&Handle, move |Entry| {
						Entry.insert(
							"disabled".to_string(),
							json!({
								"at": NowMillis(),
								"expectedRevision": ValueAt(&Parameters, 2),
								"optionId": KeyAt(&Parameters, 1),
								"reason": ValueAt(&Parameters, 3),
							}),
						);
					})
				);

				Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::Struct::New(
						"Effect:MainThreadServices",
					),
				)
			})
		},

		// ---- Extension service and document diff ----
		"getExtension" => {
			effect!(run_time, {
				let ID = KeyAt(&Parameters, 0);

				if ID.is_empty() {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::Struct::New(
							"Effect:MainThreadServices",
						),
					);
				}

				let Provider:Arc<dyn ExtensionManagement::Trait> =
					run_time.Environment.Require();

				let Extension = match Provider.GetExtension(ID).await {
					Ok(Some(Extension)) => Extension,

					_ => {
						return Store::Foundation::Discard::Ack::Fn(
							Store::Foundation::Discard::Reason::Struct::New(
								"Effect:MainThreadServices",
							),
						);
					},
				};

				let Name = Extension
					.get("Name")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Publisher = Extension
					.get("Publisher")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Version = Extension
					.get("Version")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let ExplicitIdentifier = Extension
					.get("Identifier")
					.and_then(|Identifier| Identifier.get("value"))
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Identifier = if ExplicitIdentifier.is_empty() {
					if Publisher.is_empty() {
						Name.clone()
					} else {
						format!("{}.{}", Publisher, Name)
					}
				} else {
					ExplicitIdentifier
				};

				let LocationText = match Extension.get("ExtensionLocation") {
					Some(Value::String(Text)) => Text.clone(),

					Some(Value::Object(Object)) => {
						Object
							.get("external")
							.or_else(|| Object.get("path"))
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					_ => String::new(),
				};

				let Location = if LocationText.is_empty() {
					Value::Null
				} else {
					crate::VSCode::base::common::uri::URI::parse::Fn(
						&LocationText,
					)
				};

				let mut Description = serde_json::Map::new();

				Description.insert(
					"identifier".to_string(),
					json!({ "value": Identifier }),
				);

				Description.insert("name".to_string(), json!(Name));

				Description.insert("displayName".to_string(), json!(Name));

				Description.insert("publisher".to_string(), json!(Publisher));

				Description.insert("version".to_string(), json!(Version));

				Description.insert(
					"engines".to_string(),
					Extension
						.get("Engines")
						.cloned()
						.unwrap_or_else(|| json!({ "vscode": "*" })),
				);

				Description.insert("extensionLocation".to_string(), Location);

				Description.insert(
					"isBuiltin".to_string(),
					Extension
						.get("IsBuiltin")
						.cloned()
						.unwrap_or_else(|| json!(false)),
				);

				Description.insert(
					"isUnderDevelopment".to_string(),
					Extension
						.get("IsUnderDevelopment")
						.cloned()
						.unwrap_or_else(|| json!(false)),
				);

				if let Some(Main) =
					Extension.get("Main").and_then(Value::as_str)
				{
					Description.insert("main".to_string(), json!(Main));
				}

				if let Some(Browser) =
					Extension.get("Browser").and_then(Value::as_str)
				{
					Description.insert("browser".to_string(), json!(Browser));
				}

				if let Some(ModuleType) =
					Extension.get("ModuleType").and_then(Value::as_str)
				{
					Description
						.insert("moduleType".to_string(), json!(ModuleType));
				}

				if let Some(ActivationEvents) =
					Extension.get("ActivationEvents").cloned()
				{
					Description.insert(
						"activationEvents".to_string(),
						ActivationEvents,
					);
				}

				if let Some(Contributes) = Extension.get("Contributes").cloned()
				{
					Description.insert("contributes".to_string(), Contributes);
				}

				Ok(Value::Object(Description))
			})
		},

		"computeDocumentDiff" => {
			effect!(run_time, {
				let OriginalURI = URIAt(&Parameters, 0);

				let ModifiedURI = URIAt(&Parameters, 1);

				let IgnoreTrimWhitespace =
					ValueAt(&Parameters, 2).as_bool().unwrap_or(false);

				let MaxComputationTimeMs =
					ValueAt(&Parameters, 3).as_u64().unwrap_or(5000);

				// `computeMoves: true` detects exact moved line blocks between
				// different hunks; `false` keeps `moves` empty.
				let ComputeMoves =
					ValueAt(&Parameters, 4).as_bool().unwrap_or(false);

				let Documents =
					&run_time.Environment.ApplicationState.Feature.Documents;

				let Some(Original) = Documents.Get(&OriginalURI) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::Struct::New(
							"Effect:MainThreadServices",
						),
					);
				};

				let Some(Modified) = Documents.Get(&ModifiedURI) else {
					return Store::Foundation::Discard::Ack::Fn(
						Store::Foundation::Discard::Reason::Struct::New(
							"Effect:MainThreadServices",
						),
					);
				};

				let Normalize = |Line:&String| -> String {
					if IgnoreTrimWhitespace {
						Line.trim().to_string()
					} else {
						Line.clone()
					}
				};

				let OriginalLines:Vec<String> =
					Original.Lines.iter().map(|Line| Normalize(Line)).collect();

				let ModifiedLines:Vec<String> =
					Modified.Lines.iter().map(|Line| Normalize(Line)).collect();

				let Clock = Hosted::Time::System_Clock::New();

				let Deadline = match MaxComputationTimeMs {
					// Upstream treats 0 as an unbounded computation time.
					0 => None,

					Ms => {
						Some(Clock.Uptime().saturating_add(
							std::time::Duration::from_millis(Ms),
						))
					},
				};

				let (Changes, QuitEarly, Moves) = match DocumentDiffLcs(
					&OriginalLines,
					&ModifiedLines,
					4_000_000,
					Deadline,
					&Clock,
				) {
					Some(Pairs) => {
						let Changes = DocumentDiffChanges(
							&OriginalLines,
							&ModifiedLines,
							&Pairs,
						);

						let (Moves, MovesExhausted) = if ComputeMoves {
							DocumentDiffMoves(
								&OriginalLines,
								&ModifiedLines,
								&Pairs,
								4_000_000,
								Deadline,
								&Clock,
							)
						} else {
							(Vec::new(), false)
						};

						(Changes, MovesExhausted, Moves)
					},

					None => {
						(
							DocumentDiffCoarse(&OriginalLines, &ModifiedLines),
							true,
							Vec::new(),
						)
					},
				};

				let Identical = Changes.is_empty();

				Ok(json!({
					"changes": Changes,
					"identical": Identical,
					"moves": Moves,
					"quitEarly": QuitEarly,
				}))
			})
		},

		_ => None,
	}
}

#[cfg(test)]
mod Test {
	/// Power-save-blocker, tunnel and service methods stay in the MainThread
	/// service family.
	#[test]
	fn matches_power_and_tunnel_handlers() {
		for Method in [
			"startPowerSaveBlocker",
			"stopPowerSaveBlocker",
			"isPowerSaveBlockerStarted",
			"getTunnels",
			"openTunnel",
			"closeTunnel",
		] {
			assert!(Matches(Method), "{Method}");
		}

		assert!(!Matches("notAMainThreadServiceMethod"));
	}

	use super::super::Matches::Fn as Matches;
}

use std::sync::Arc;

use Common::{
	Environment::Requires::Trait as _,
	ExtensionManagement,
	ExtensionManagement::Trait as _,
	IPC,
	IPC::Provider::Trait as _,
	LanguageFeature::DTO::ProviderType,
};
use serde_json::{Value, json};
use tauri::Runtime;

use crate::{
	Environment::CommentsProvider::Emit::EmitCommentsChanged::Fn as EmitCommentsChanged,
	Track::Effect::MappedEffectType::MappedEffect::Type as MappedEffect,
	dev_log,
};
use super::{
	super::super::Utilities::{
		KeyAt::Fn as KeyAt,
		KeyText::Fn as KeyText,
		NowMillis::Fn as NowMillis,
		ValueAt::Fn as ValueAt,
	},
	Support::{
		CustomEditor::{
			CustomEditorIntAt::Fn as CustomEditorIntAt,
			CustomEditorParameterAt::Fn as CustomEditorParameterAt,
			CustomEditorResourceParameterAt::Fn as CustomEditorResourceParameterAt,
		},
		DocumentDiff::{
			DocumentDiffChanges::Fn as DocumentDiffChanges,
			DocumentDiffCoarse::Fn as DocumentDiffCoarse,
			DocumentDiffLcs::Fn as DocumentDiffLcs,
			DocumentDiffMoves::Fn as DocumentDiffMoves,
		},
		LinkPresentation::{
			LinkPresentationProviderHandleOf::Fn as LinkPresentationProviderHandleOf,
			SendLinkPresentationAccept::Fn as SendLinkPresentationAccept,
			SendLinkPresentationCreateWatcher::Fn as SendLinkPresentationCreateWatcher,
			SendLinkPresentationDispose::Fn as SendLinkPresentationDispose,
		},
		MCP::MCPDefinitionSnapshot::Fn as MCPDefinitionSnapshot,
		Power::{
			EnsurePowerMonitor::Fn as EnsurePowerMonitor,
			Probes::{
				CurrentThermalState::Fn as CurrentThermalState,
				IsOnBatteryPower::Fn as IsOnBatteryPower,
				SystemIdleSeconds::Fn as SystemIdleSeconds,
			},
			PublishPowerSnapshot::Fn as PublishPowerSnapshot,
		},
		URI::{
			MirrorExternalURIOpener::Fn as MirrorExternalURIOpener,
			URIAt::Fn as URIAt,
			URIOpenerExtensionIDOf::Fn as URIOpenerExtensionIDOf,
			URIOpenerPriorityOf::Fn as URIOpenerPriorityOf,
			URIOpenerSchemesOf::Fn as URIOpenerSchemesOf,
			URIText::Fn as URIText,
		},
	},
};
