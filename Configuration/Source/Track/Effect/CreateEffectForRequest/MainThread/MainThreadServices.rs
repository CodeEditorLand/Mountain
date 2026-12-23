//! # CreateEffectForRequest::MainThread::MainThreadServices: stateful service families
//!
//! ## Contract
//!
//! - `Matches(&str) -> bool`: true for the MainThread service methods: power
//!   state and power-save blockers, tunnels and port candidates, MCP
//!   collections/servers/messages/state/logs/tokens, speech providers and
//!   events, timeline providers and change events, localization bundles,
//!   loggers/log entries, managed sockets, comment controllers/threads/views,
//!   link-presentation providers/watchers, automation providers/runs/state,
//!   browser tabs/CDP/network connections, extension locks and activation
//!   events, performance marks, URI openers, share providers, remote agent
//!   hosts, profile-content handlers, resource-label formatters, code-mapper
//!   providers, custom-editor/document events, `getExtension` and
//!   `computeDocumentDiff`.
//! - `CreateEffect<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for each claimed method, or returns `None`
//!   when the method is not in the set.
//! - `MUST` keep real state in
//!   `ApplicationState.Feature.MainThread.Services`.
//! - `onVirtualDocumentChange(<uri>, <content>)` MUST update the matching
//!   `OpenDocuments` entry (next version, full content, clean), emit
//!   `sky://editor/apply-text-edits` for the workbench, and send
//!   `$acceptModelChanged` (full-content replacement) to the sidecar that owns
//!   the text-document-content provider; unknown URIs and non-string content
//!   are logged and ignored.
//! - `MUST` answer awaited calls with typed values: `startPowerSaveBlocker`
//!   returns a numeric id, `stopPowerSaveBlocker`/`closeTab`-style booleans
//!   return real results, `getTunnels` returns stored tunnels, `getExtension`
//!   reads the extension registry through `ExtensionManagement::Trait` and
//!   maps it to the camelCase extension-description DTO extHost expects
//!   (`identifier`, `extensionLocation`, `engines`, ...),
//!   `fetchBuiltInBundleUri`/`fetchBundleContents` resolve the NLS bundle on
//!   disk, `openBrowserTab` returns a tab DTO with an id, and
//!   `computeDocumentDiff` computes a line range from the open documents.
//! - `MUST` fan logging out: `logExtensionHostMessage`, `publicLog`,
//!   `publicLog2`, `onUnexpectedError` and `log` append to the in-memory log
//!   entries and write through `dev_log!`.
//! - Refuses missing data by returning a typed default (`null`, `false`, `[]`,
//!   `0` or `"{}"`) (mechanism: `Option`/`unwrap_or`).
//!
//! ## Limits
//!
//! - Power idle/battery/thermal state cannot be read without an OS probe:
//!   idle time is `0`, idle state `"active"`, thermal state `"unknown"` and
//!   battery power `false`.
//! - `computeDocumentDiff` returns one coarse change block (common prefix and
//!   suffix removed) with no inner changes; `computeMoves` is ignored.
//! - `getTokenForProviderId`/`getTokenFromServerMetadata` return a stored
//!   server token when present and `null` otherwise; Mountain performs no
//!   OAuth exchange.
//! - MCP servers are not connected: state/messages/logs reflect what the
//!   extension host reports.
//! - `unregisterProvider` is routed by Cocoon's generic-request dispatcher to
//!   `Route::UnregisterFileSystemProvider` (`FileSystem::UnregisterProvider`),
//!   which removes the matching scheme/handle entry from
//!   `Environment::FileSystemProvider::Registry`; it is not a MainThread
//!   claim, so speech, voice-live, automation and language-model provider
//!   registrations are not pruned from these registries on disposal.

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
use tauri::{Emitter, Runtime};

use crate::{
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

		Value::Object(Object) => Object
			.get("external")
			.or_else(|| Object.get("value"))
			.or_else(|| Object.get("path"))
			.or_else(|| Object.get("fsPath"))
			.or_else(|| Object.get("id"))
			.or_else(|| Object.get("handle"))
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string(),

		_ => String::new(),
	}
}

/// Reads a URI-shaped value (bare string or `UriComponents` object) into its
/// canonical string form (`scheme://authority/path?query#fragment`).
fn URIText(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Object(Object) => {
			if let Some(External) = Object.get("external").and_then(Value::as_str) {
				return External.to_string();
			}

			if let Some(Scheme) = Object.get("scheme").and_then(Value::as_str) {
				let Authority = Object
					.get("authority")
					.and_then(Value::as_str)
					.unwrap_or("");

				let Path = Object
					.get("path")
					.and_then(Value::as_str)
					.unwrap_or("");

				let Query = Object
					.get("query")
					.and_then(Value::as_str)
					.unwrap_or("");

				let Fragment = Object
					.get("fragment")
					.and_then(Value::as_str)
					.unwrap_or("");

				let mut Text = format!("{}://{}{}", Scheme, Authority, Path);

				if !Query.is_empty() {
					Text.push('?');

					Text.push_str(Query);
				}

				if !Fragment.is_empty() {
					Text.push('#');

					Text.push_str(Fragment);
				}

				return Text;
			}

			Object
				.get("value")
				.or_else(|| Object.get("path"))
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

/// Reads the positional argument at `Index` as a URI string.
fn URIAt(Parameters:&Value, Index:usize) -> String {
	URIText(&Parameters.get(Index).cloned().unwrap_or(Value::Null))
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

/// Returns whether `MethodName` belongs to the service family.
pub fn Matches(MethodName:&str) -> bool {
	matches!(
		MethodName,
		"getSystemIdleTime"
			| "getSystemIdleState"
			| "getCurrentThermalState"
			| "isOnBatteryPower"
			| "startPowerSaveBlocker"
			| "stopPowerSaveBlocker"
			| "isPowerSaveBlockerStarted"
			| "getTunnels"
			| "hasTunnelProvider"
			| "openTunnel"
			| "closeTunnel"
			| "setTunnelProvider"
			| "setRemoteTunnelService"
			| "setCandidateFilter"
			| "setCandidatePortSource"
			| "registerPortsAttributesProvider"
			| "unregisterPortsAttributesProvider"
			| "onFoundNewCandidates"
			| "upsertMcpCollection"
			| "deleteMcpCollection"
			| "logMcpAuthSetup"
			| "checkMcpServerAllowed"
			| "getTokenForProviderId"
			| "getTokenFromServerMetadata"
			| "onDidChangeState"
			| "onDidPublishLog"
			| "onDidReceiveMessage"
			| "registerProvider"
			| "registerVoiceLiveSessionProvider"
			| "emitSpeechToTextEvent"
			| "emitTextToSpeechEvent"
			| "emitKeywordRecognitionEvent"
			| "registerTimelineProvider"
			| "registerWorkspaceTimelineProvider"
			| "unregisterTimelineProvider"
			| "unregisterWorkspaceTimelineProvider"
			| "emitTimelineChangeEvent"
			| "emitWorkspaceTimelineChangeEvent"
			| "fetchBuiltInBundleUri"
			| "fetchBundleContents"
			| "createLogger"
			| "registerLogger"
			| "deregisterLogger"
			| "log"
			| "flush"
			| "setVisibility"
			| "logExtensionHostMessage"
			| "publicLog"
			| "publicLog2"
			| "onUnexpectedError"
			| "registerSocketFactory"
			| "unregisterSocketFactory"
			| "onDidManagedSocketHaveData"
			| "onDidManagedSocketEnd"
			| "onDidManagedSocketClose"
			| "registerCommentController"
			| "unregisterCommentController"
			| "createCommentThread"
			| "deleteCommentThread"
			| "updateCommentThread"
			| "hideCommentThread"
			| "revealCommentThread"
			| "updateCommentControllerFeatures"
			| "updateCommentingRanges"
			| "createCommentThreadsView"
			| "disposeCommentThreadsView"
			| "runCommentThreadAction"
			| "registerLinkPresentationProvider"
			| "unregisterLinkPresentationProvider"
			| "acceptLinkPresentationProviderData"
			| "createLinkPresentationWatcher"
			| "disposeLinkPresentationWatcher"
			| "registerProfileContentHandler"
			| "unregisterProfileContentHandler"
			| "registerRemoteAgentHost"
			| "unregisterRemoteAgentHost"
			| "registerShareProvider"
			| "unregisterShareProvider"
			| "registerUriOpener"
			| "unregisterUriOpener"
			| "registerResourceLabelFormatter"
			| "unregisterResourceLabelFormatter"
			| "registerCodeMapperProvider"
			| "unregisterCodeMapperProvider"
			| "handleProgress"
			| "openBrowserTab"
			| "closeBrowserTab"
			| "startCDPSession"
			| "closeCDPSession"
			| "sendCDPMessage"
			| "openNetworkConnection"
			| "closeNetworkConnection"
			| "endNetworkConnection"
			| "readNetworkConnection"
			| "writeNetworkConnection"
			| "acquireExtensionLock"
			| "releaseExtensionLock"
			| "activateExtension"
			| "onWillActivateExtension"
			| "onDidActivateExtension"
			| "onExtensionActivationError"
			| "onExtensionRuntimeError"
			| "setPerformanceMarks"
			| "onContentChange"
			| "onDidEdit"
			| "onVirtualDocumentChange"
			| "onDidChangeCustomEditorOutline"
			| "onDidChangeCustomTextEditorSelection"
			| "onDidChangeDetails"
			| "onDidChangeIntegration"
			| "onDidChangeProvider"
			| "runAutomation"
			| "reconcileAutomationRun"
			| "writeAutomationState"
			| "disableAutomation"
			| "getExtension"
			| "computeDocumentDiff"
	)
}

/// Builds the service effect for `MethodName`, or `None` when not matched.
pub fn CreateEffect<R:Runtime>(
	MethodName:&str,

	Parameters:Value,
) -> Option<Result<MappedEffect, String>> {
	match MethodName {
		// ---- Power ----
		"getSystemIdleTime" => {
			effect!(_run_time, { Ok(json!(0)) })
		},

		"getSystemIdleState" => {
			effect!(_run_time, { Ok(json!("active")) })
		},

		"getCurrentThermalState" => {
			effect!(_run_time, { Ok(json!("unknown")) })
		},

		"isOnBatteryPower" => {
			effect!(_run_time, { Ok(json!(false)) })
		},

		"startPowerSaveBlocker" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let BlockerType = ValueAt(&Parameters, 0);

				let ID = State.NextBlockerID.Next();

				State.PowerSaveBlockers.Insert(
					ID.to_string(),
					json!({
						"id": ID,
						"startedAt": NowMillis(),
						"type": BlockerType,
					}),
				);

				Ok(json!(ID))
			})
		},

		"stopPowerSaveBlocker" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ID = KeyAt(&Parameters, 0);

				Ok(json!(State.PowerSaveBlockers.Remove(&ID).is_some()))
			})
		},

		"isPowerSaveBlockerStarted" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				Ok(json!(!State.PowerSaveBlockers.IsEmpty()))
			})
		},

		// ---- Tunnels ----
		"getTunnels" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				Ok(Value::Array(State.Tunnels.Values()))
			})
		},

		"hasTunnelProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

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
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Features = ValueAt(&Parameters, 0);

				let Active = ValueAt(&Parameters, 1).as_bool().unwrap_or(false);

				State.TunnelProvider.Insert(
					"active".to_string(),
					json!(Active),
				);

				if Active {
					State.TunnelProvider.Insert(
						"features".to_string(),
						Features,
					);
				} else {
					State.TunnelProvider.Remove("features");
				}

				Ok(json!(null))
			})
		},

		"setRemoteTunnelService" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.TunnelProvider.Insert(
					"remote".to_string(),
					ValueAt(&Parameters, 0),
				);

				Ok(json!(null))
			})
		},

		"openTunnel" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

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

				let Port = Remote
					.get("port")
					.and_then(Value::as_u64)
					.unwrap_or(0);

				let Key = format!("{}:{}", Host, Port);

				let Local = Forward
					.get("localAddress")
					.cloned()
					.unwrap_or_else(|| json!({ "host": "127.0.0.1", "port": Port }));

				let Tunnel = json!({
					"displayName": DisplayName,
					"localAddress": Local,
					"openedAt": NowMillis(),
					"privacy": Forward.get("privacy").cloned().unwrap_or(Value::Null),
					"protocol": Forward.get("protocol").cloned().unwrap_or(Value::Null),
					"public": Forward.get("public").cloned().unwrap_or(json!(false)),
					"remoteAddress": Remote,
				});

				State.Tunnels.Insert(Key, Tunnel.clone());

				Ok(json!({
					"localAddress": Tunnel.get("localAddress").cloned().unwrap_or(Value::Null),
					"remoteAddress": Tunnel.get("remoteAddress").cloned().unwrap_or(Value::Null),
				}))
			})
		},

		"closeTunnel" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Remote = ValueAt(&Parameters, 0);

				let Host = Remote
					.get("host")
					.and_then(Value::as_str)
					.unwrap_or("");

				let Port = Remote
					.get("port")
					.and_then(Value::as_u64)
					.unwrap_or(0);

				let Key = format!("{}:{}", Host, Port);

				if State.Tunnels.Remove(&Key).is_none() {
					let Text = KeyText(&Remote);

					State.Tunnels.Remove(&Text);
				}

				Ok(json!(null))
			})
		},

		"setCandidateFilter" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.CandidateFilter.Insert("enabled".to_string(), json!(true));

				Ok(json!(null))
			})
		},

		"setCandidatePortSource" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.CandidatePortSource.Insert(
					"source".to_string(),
					ValueAt(&Parameters, 0),
				);

				Ok(json!(null))
			})
		},

		"registerPortsAttributesProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Selector = ValueAt(&Parameters, 0);

				let Handle = KeyAt(&Parameters, 1);

				if !Handle.is_empty() {
					State.PortsAttributesProviders.Insert(
						Handle.clone(),
						json!({
							"handle": Handle,
							"registeredAt": NowMillis(),
							"selector": Selector,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterPortsAttributesProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State
					.PortsAttributesProviders
					.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"onFoundNewCandidates" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.CandidatePortSource.Insert(
					"candidates".to_string(),
					ValueAt(&Parameters, 0),
				);

				Ok(json!(null))
			})
		},

		// ---- MCP ----
		"upsertMcpCollection" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Collection = ValueAt(&Parameters, 0);

				let Servers = ValueAt(&Parameters, 1);

				let CollectionID = Collection
					.get("id")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !CollectionID.is_empty() {
					if let Some(Array) = Servers.as_array() {
						for Server in Array {
							let ServerID = Server
								.get("id")
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string();

							if !ServerID.is_empty() {
								State.McpServers.Insert(
									ServerID,
									Server.clone(),
								);
							}
						}
					}

					State.McpCollections.Insert(
						CollectionID.clone(),
						json!({
							"collection": Collection,
							"id": CollectionID,
							"servers": Servers,
							"updatedAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"deleteMcpCollection" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let CollectionID = KeyAt(&Parameters, 0);

				if let Some(Collection) = State.McpCollections.Remove(&CollectionID) {
					if let Some(Array) =
						Collection.get("servers").and_then(Value::as_array)
					{
						for Server in Array {
							let ServerID = Server
								.get("id")
								.and_then(Value::as_str)
								.unwrap_or("");

							if !ServerID.is_empty() {
								State.McpServers.Remove(ServerID);

								State.McpState.Remove(ServerID);

								State.McpMessages.Remove(ServerID);

								State.McpLogs.Remove(ServerID);
							}
						}
					}
				}

				Ok(json!(null))
			})
		},

		"logMcpAuthSetup" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.McpLogs.Append(
					"auth".to_string(),
					json!({
						"at": NowMillis(),
						"telemetry": ValueAt(&Parameters, 0),
					}),
				);

				Ok(json!(null))
			})
		},

		"checkMcpServerAllowed" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ServerID = KeyAt(&Parameters, 0);

				let URL = KeyAt(&Parameters, 1);

				State.McpLogs.Append(
					"checks".to_string(),
					json!({
						"allowed": true,
						"at": NowMillis(),
						"serverId": ServerID,
						"url": URL,
					}),
				);

				Ok(json!(null))
			})
		},

		"getTokenForProviderId" | "getTokenFromServerMetadata" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ServerID = KeyAt(&Parameters, 0);

				let Token = State
					.McpServers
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
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ServerID = KeyAt(&Parameters, 0);

				if !ServerID.is_empty() {
					State.McpState.Insert(
						ServerID.clone(),
						json!({
							"at": NowMillis(),
							"serverId": ServerID,
							"state": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"onDidPublishLog" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ServerID = KeyAt(&Parameters, 0);

				if !ServerID.is_empty() {
					State.McpLogs.Append(
						ServerID,
						json!({
							"at": NowMillis(),
							"level": ValueAt(&Parameters, 1),
							"message": ValueAt(&Parameters, 2),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"onDidReceiveMessage" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ServerID = KeyAt(&Parameters, 0);

				if !ServerID.is_empty() {
					State.McpMessages.Append(ServerID, ValueAt(&Parameters, 1));
				}

				Ok(json!(null))
			})
		},

		// ---- Speech providers (shared `registerProvider` / `unregisterProvider`) ----
		"registerProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				let Identifier = ValueAt(&Parameters, 1);

				let Metadata = ValueAt(&Parameters, 2);

				if !Handle.is_empty() {
					let IsSpeech = Metadata.get("extension").is_some()
						|| Metadata.get("displayName").is_some();

					if IsSpeech {
						State.SpeechProviders.Insert(
							Handle.clone(),
							json!({
								"displayName": Metadata.get("displayName").cloned().unwrap_or(Value::Null),
								"extension": Metadata.get("extension").cloned().unwrap_or(Value::Null),
								"handle": Handle,
								"identifier": Identifier,
								"registeredAt": NowMillis(),
							}),
						);
					} else {
						State.AutomationProviders.Insert(
							Handle.clone(),
							json!({
								"handle": Handle,
								"key": Identifier,
								"metadata": Metadata,
								"registeredAt": NowMillis(),
							}),
						);
					}
				}

				Ok(json!(null))
			})
		},

		"registerVoiceLiveSessionProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.VoiceLiveProviders.Insert(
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
					);
				}

				Ok(json!(null))
			})
		},

		"emitSpeechToTextEvent"
		| "emitTextToSpeechEvent"
		| "emitKeywordRecognitionEvent" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Session = KeyAt(&Parameters, 0);

				let Kind = match MethodNameOwned.as_str() {
					"emitSpeechToTextEvent" => "speechToText",

					"emitTextToSpeechEvent" => "textToSpeech",

					_ => "keywordRecognition",
				};

				if !Session.is_empty() {
					State.SpeechEvents.Append(
						Session,
						json!({
							"at": NowMillis(),
							"event": ValueAt(&Parameters, 1),
							"kind": Kind,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		// ---- Timeline ----
		"registerTimelineProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Provider = ValueAt(&Parameters, 0);

				let ID = Provider
					.get("id")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !ID.is_empty() {
					State.TimelineProviders.Insert(ID, Provider);
				}

				Ok(json!(null))
			})
		},

		"registerWorkspaceTimelineProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Provider = ValueAt(&Parameters, 0);

				let ID = Provider
					.get("id")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				if !ID.is_empty() {
					State.WorkspaceTimelineProviders.Insert(ID, Provider);
				}

				Ok(json!(null))
			})
		},

		"unregisterTimelineProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ID = KeyAt(&Parameters, 0);

				State.TimelineProviders.Remove(&ID);

				State.TimelineEvents.Remove(&ID);

				Ok(json!(null))
			})
		},

		"unregisterWorkspaceTimelineProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ID = KeyAt(&Parameters, 0);

				State.WorkspaceTimelineProviders.Remove(&ID);

				State.TimelineEvents.Remove(&ID);

				Ok(json!(null))
			})
		},

		"emitTimelineChangeEvent" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ID = KeyAt(&Parameters, 0);

				if !ID.is_empty() {
					State.TimelineEvents.Append(
						ID,
						json!({
							"at": NowMillis(),
							"uris": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"emitWorkspaceTimelineChangeEvent" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ID = KeyAt(&Parameters, 0);

				if !ID.is_empty() {
					State.TimelineEvents.Append(
						ID,
						json!({ "at": NowMillis(), "workspace": true }),
					);
				}

				Ok(json!(null))
			})
		},

		// ---- Localization ----
		"fetchBuiltInBundleUri" => {
			effect!(run_time, {
				let ExtensionID = KeyAt(&Parameters, 0);

				let Language = KeyAt(&Parameters, 1);

				if ExtensionID.is_empty() || Language.is_empty() {
					return Ok(Value::Null);
				}

				let Provider:Arc<dyn ExtensionManagement::Trait> =
					run_time.Environment.Require();

				let Extension = match Provider.GetExtension(ExtensionID).await {
					Ok(Some(Extension)) => Extension,

					_ => return Ok(Value::Null),
				};

				let Location = Extension
					.get("ExtensionLocation")
					.or_else(|| Extension.get("extensionLocation"))
					.and_then(Value::as_str)
					.unwrap_or("");

				if Location.is_empty() {
					return Ok(Value::Null);
				}

				let LocationPath =
					crate::IPC::URIComponents::FromFilePath::ToPath(Location);

				let BundlePath = LocationPath
					.join("l10n")
					.join(format!("bundle.l10n.{}.json", Language));

				if BundlePath.exists() {
					Ok(json!(
						crate::IPC::URIComponents::FromFilePath::URL(
							&BundlePath
						)
					))
				} else {
					Ok(Value::Null)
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
					crate::IPC::URIComponents::FromFilePath::ToPath(&BundleURI);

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
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let File = KeyAt(&Parameters, 0);

				if !File.is_empty() {
					State.Loggers.Insert(
						File.clone(),
						json!({
							"createdAt": NowMillis(),
							"file": File,
							"options": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"registerLogger" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Resource = KeyAt(&Parameters, 0);

				if !Resource.is_empty() {
					State.Loggers.Insert(
						Resource.clone(),
						json!({
							"payload": ValueAt(&Parameters, 1),
							"registeredAt": NowMillis(),
							"resource": Resource,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"deregisterLogger" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Resource = KeyAt(&Parameters, 0);

				State.Loggers.Remove(&Resource);

				State.LogEntries.Remove(&Resource);

				Ok(json!(null))
			})
		},

		"log" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let File = KeyAt(&Parameters, 0);

				let Messages = ValueAt(&Parameters, 1);

				if !File.is_empty() {
					if let Some(Array) = Messages.as_array() {
						for Message in Array {
							State.LogEntries.Append(
								File.clone(),
								json!({
									"at": NowMillis(),
									"entry": Message,
								}),
							);
						}
					} else {
						State.LogEntries.Append(
							File.clone(),
							json!({ "at": NowMillis(), "entry": Messages }),
						);
					}

					dev_log!("ipc", "[Logger {}] {:?}", File, Messages);
				}

				Ok(json!(null))
			})
		},

		"flush" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let File = KeyAt(&Parameters, 0);

				State.Loggers.UpdateEntry(&File, |Logger| {
					Logger.insert("flushedAt".to_string(), json!(NowMillis()));
				});

				Ok(json!(null))
			})
		},

		"setVisibility" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Resource = KeyAt(&Parameters, 0);

				let Visibility = ValueAt(&Parameters, 1);

				if State.Loggers.Contains(&Resource) {
					State.Loggers.UpdateEntry(&Resource, |Logger| {
						Logger.insert("visibility".to_string(), Visibility);
					});
				} else {
					State.Loggers.Insert(
						Resource.clone(),
						json!({
							"resource": Resource,
							"visibility": Visibility,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"logExtensionHostMessage" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Message = ValueAt(&Parameters, 0);

				State.LogEntries.Append(
					"extensionHost".to_string(),
					json!({ "at": NowMillis(), "message": Message }),
				);

				dev_log!("cocoon", "[MainThread] logExtensionHostMessage: {}", Message);

				Ok(json!(null))
			})
		},

		"publicLog" | "publicLog2" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let EventName = KeyAt(&Parameters, 0);

				let Data = ValueAt(&Parameters, 1);

				State.LogEntries.Append(
					"telemetry".to_string(),
					json!({
						"at": NowMillis(),
						"data": Data,
						"event": EventName,
					}),
				);

				dev_log!(
					"cocoon",
					"[MainThread] telemetry {}: {}",
					EventName,
					Data
				);

				Ok(json!(null))
			})
		},

		"onUnexpectedError" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Error = ValueAt(&Parameters, 0);

				State.LogEntries.Append(
					"unexpectedError".to_string(),
					json!({ "at": NowMillis(), "error": Error }),
				);

				dev_log!("cocoon", "error: [MainThread] onUnexpectedError: {}", Error);

				Ok(json!(null))
			})
		},

		// ---- Managed sockets ----
		"registerSocketFactory" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ID = KeyAt(&Parameters, 0);

				if !ID.is_empty() {
					State.ManagedSocketFactories.Insert(
						ID.clone(),
						json!({ "id": ID, "registeredAt": NowMillis() }),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterSocketFactory" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.ManagedSocketFactories.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"onDidManagedSocketHaveData"
		| "onDidManagedSocketEnd"
		| "onDidManagedSocketClose" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ID = KeyAt(&Parameters, 0);

				let Kind = match MethodNameOwned.as_str() {
					"onDidManagedSocketHaveData" => "data",

					"onDidManagedSocketEnd" => "end",

					_ => "close",
				};

				if !ID.is_empty() {
					State.ManagedSocketEvents.Append(
						ID,
						json!({
							"at": NowMillis(),
							"kind": Kind,
							"payload": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		// ---- Comments ----
		"registerCommentController" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.CommentControllers.Insert(
						Handle.clone(),
						json!({
							"extensionId": ValueAt(&Parameters, 3),
							"handle": Handle,
							"id": KeyAt(&Parameters, 1),
							"label": KeyAt(&Parameters, 2),
							"registeredAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterCommentController" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				State.CommentControllers.Remove(&Handle);

				State.CommentingRanges.Remove(&Handle);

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
						State.CommentThreads.Remove(&Key);
					}
				}

				Ok(json!(null))
			})
		},

		"createCommentThread" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ControllerHandle = KeyAt(&Parameters, 0);

				let ThreadHandle = KeyAt(&Parameters, 1);

				if !ControllerHandle.is_empty() && !ThreadHandle.is_empty() {
					let Key = format!("{}:{}", ControllerHandle, ThreadHandle);

					State.CommentThreads.Insert(
						Key,
						json!({
							"controllerHandle": ControllerHandle,
							"editorId": ValueAt(&Parameters, 8),
							"extensionId": ValueAt(&Parameters, 6),
							"isTemplate": ValueAt(&Parameters, 7),
							"range": ValueAt(&Parameters, 4),
							"threadHandle": ThreadHandle,
							"threadId": KeyAt(&Parameters, 2),
							"uri": ValueAt(&Parameters, 3),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"updateCommentThread" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ControllerHandle = KeyAt(&Parameters, 0);

				let ThreadHandle = KeyAt(&Parameters, 1);

				let Key = format!("{}:{}", ControllerHandle, ThreadHandle);

				let Changes = ValueAt(&Parameters, 4);

				if State.CommentThreads.Contains(&Key) {
					State.CommentThreads.UpdateEntry(&Key, |Thread| {
						Thread.insert("changes".to_string(), Changes);

						Thread.insert(
							"updatedAt".to_string(),
							json!(NowMillis()),
						);
					});
				}

				Ok(json!(null))
			})
		},

		"deleteCommentThread" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ControllerHandle = KeyAt(&Parameters, 0);

				let ThreadHandle = KeyAt(&Parameters, 1);

				State
					.CommentThreads
					.Remove(&format!("{}:{}", ControllerHandle, ThreadHandle));

				Ok(json!(null))
			})
		},

		"hideCommentThread" | "revealCommentThread" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ControllerHandle = KeyAt(&Parameters, 0);

				let ThreadHandle = KeyAt(&Parameters, 1);

				let Key = format!("{}:{}", ControllerHandle, ThreadHandle);

				let Visible = MethodNameOwned == "revealCommentThread";

				State.CommentThreads.UpdateEntry(&Key, |Thread| {
					Thread.insert("visible".to_string(), json!(Visible));
				});

				Ok(json!(null))
			})
		},

		"updateCommentControllerFeatures" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				State.CommentControllers.UpdateEntry(&Handle, |Controller| {
					Controller.insert(
						"features".to_string(),
						ValueAt(&Parameters, 1),
					);
				});

				Ok(json!(null))
			})
		},

		"updateCommentingRanges" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.CommentingRanges.Insert(
						Handle,
						json!({
							"resourceHints": ValueAt(&Parameters, 1),
							"updatedAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"createCommentThreadsView" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.CommentThreadsViews.Insert(
						Handle.clone(),
						json!({
							"handle": Handle,
							"uri": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"disposeCommentThreadsView" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.CommentThreadsViews.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"runCommentThreadAction" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.CommentThreadsViews.UpdateEntry(&Handle, |View| {
						View.insert(
							"lastAction".to_string(),
							json!({
								"actionId": ValueAt(&Parameters, 1),
								"at": NowMillis(),
								"text": ValueAt(&Parameters, 2),
							}),
						);
					});
				}

				Ok(json!(null))
			})
		},

		// ---- Link presentation ----
		"registerLinkPresentationProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.LinkPresentationProviders.Insert(
						Handle.clone(),
						json!({
							"extensionId": ValueAt(&Parameters, 1),
							"handle": Handle,
							"id": KeyAt(&Parameters, 2),
							"registeredAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterLinkPresentationProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				State.LinkPresentationProviders.Remove(&Handle);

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
						State.LinkPresentationWatchers.Remove(&Key);
					}
				}

				Ok(json!(null))
			})
		},

		"createLinkPresentationWatcher" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.LinkPresentationWatchers.Insert(
						Handle.clone(),
						json!({
							"createdAt": NowMillis(),
							"handle": Handle,
							"kind": ValueAt(&Parameters, 2),
							"presentation": Value::Null,
							"providerId": KeyAt(&Parameters, 1),
							"resource": ValueAt(&Parameters, 3),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"disposeLinkPresentationWatcher" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State
					.LinkPresentationWatchers
					.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"acceptLinkPresentationProviderData" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				State.LinkPresentationWatchers.UpdateEntry(&Handle, |Watcher| {
					Watcher.insert(
						"presentation".to_string(),
						ValueAt(&Parameters, 1),
					);
				});

				Ok(json!(null))
			})
		},

		// ---- Profile content, remote agent hosts, share, URI openers, labels, code mappers ----
		"registerProfileContentHandler" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ID = KeyAt(&Parameters, 0);

				if !ID.is_empty() {
					State.ProfileContentHandlers.Insert(
						ID.clone(),
						json!({
							"description": KeyAt(&Parameters, 2),
							"extensionId": ValueAt(&Parameters, 3),
							"id": ID,
							"name": KeyAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterProfileContentHandler" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ID = KeyAt(&Parameters, 0);

				State.ProfileContentHandlers.Remove(&ID);

				State.ProfileContent.Remove(&ID);

				Ok(json!(null))
			})
		},

		"registerRemoteAgentHost" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.RemoteAgentHosts.Insert(
						Handle.clone(),
						json!({
							"data": ValueAt(&Parameters, 1),
							"handle": Handle,
							"registeredAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterRemoteAgentHost" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.RemoteAgentHosts.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"registerShareProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.ShareProviders.Insert(
						Handle.clone(),
						json!({
							"handle": Handle,
							"id": KeyAt(&Parameters, 2),
							"label": KeyAt(&Parameters, 3),
							"priority": ValueAt(&Parameters, 4),
							"registeredAt": NowMillis(),
							"selector": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterShareProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.ShareProviders.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"registerUriOpener" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ID = KeyAt(&Parameters, 0);

				if !ID.is_empty() {
					State.UriOpeners.Insert(
						ID.clone(),
						json!({
							"extensionId": ValueAt(&Parameters, 2),
							"id": ID,
							"label": ValueAt(&Parameters, 3),
							"schemes": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterUriOpener" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.UriOpeners.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"registerResourceLabelFormatter" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.ResourceLabelFormatters.Insert(
						Handle.clone(),
						json!({
							"formatter": ValueAt(&Parameters, 1),
							"handle": Handle,
							"registeredAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterResourceLabelFormatter" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.ResourceLabelFormatters.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"registerCodeMapperProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.CodeMapperProviders.Insert(
						Handle.clone(),
						json!({
							"handle": Handle,
							"label": KeyAt(&Parameters, 1),
							"registeredAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		// MainThreadCodeMapper.$handleProgress(requestId, data): record the
		// streamed edit progress for a code-mapper request.
		"handleProgress" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let RequestID = KeyAt(&Parameters, 0);

				if !RequestID.is_empty() {
					State.CodeMapperProgress.Append(
						RequestID,
						ValueAt(&Parameters, 1),
					);
				}

				Ok(json!(null))
			})
		},

		"unregisterCodeMapperProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.CodeMapperProviders.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		// ---- Browsers, CDP and network connections ----
		"openBrowserTab" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let URL = KeyAt(&Parameters, 0);

				let ID = format!("browser-tab-{}", State.NextBrowserTabID.Next());

				let Tab = json!({
					"favicon": Value::Null,
					"id": ID,
					"openedAt": NowMillis(),
					"options": ValueAt(&Parameters, 2),
					"title": URL,
					"url": URL,
					"viewColumn": ValueAt(&Parameters, 1),
				});

				State.BrowserTabs.Insert(ID, Tab.clone());

				Ok(Tab)
			})
		},

		"closeBrowserTab" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.BrowserTabs.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"startCDPSession" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let SessionID = KeyAt(&Parameters, 0);

				if !SessionID.is_empty() {
					State.CDPSessions.Insert(
						SessionID.clone(),
						json!({
							"browserId": KeyAt(&Parameters, 1),
							"messages": [],
							"sessionId": SessionID,
							"startedAt": NowMillis(),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"closeCDPSession" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.CDPSessions.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"sendCDPMessage" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let SessionID = KeyAt(&Parameters, 0);

				if !SessionID.is_empty() {
					State.CDPSessions.UpdateEntry(&SessionID, |Session| {
						let Messages = Session
							.entry("messages".to_string())
							.or_insert_with(|| json!([]));

						if let Some(Array) = Messages.as_array_mut() {
							Array.push(ValueAt(&Parameters, 1));
						}
					});
				}

				Ok(json!(null))
			})
		},

		"openNetworkConnection" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ID = format!("network-{}", State.NextConnectionID.Next());

				State.NetworkConnections.Insert(
					ID.clone(),
					json!({
						"chunks": [],
						"id": ID,
						"openedAt": NowMillis(),
						"options": ValueAt(&Parameters, 0),
					}),
				);

				Ok(json!(ID))
			})
		},

		"closeNetworkConnection" | "endNetworkConnection" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.NetworkConnections.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"writeNetworkConnection" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ID = KeyAt(&Parameters, 0);

				if !ID.is_empty() {
					State.NetworkConnections.UpdateEntry(&ID, |Connection| {
						let Chunks = Connection
							.entry("chunks".to_string())
							.or_insert_with(|| json!([]));

						if let Some(Array) = Chunks.as_array_mut() {
							Array.push(ValueAt(&Parameters, 1));
						}
					});
				}

				Ok(json!(null))
			})
		},

		"readNetworkConnection" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ID = KeyAt(&Parameters, 0);

				let Chunks = State
					.NetworkConnections
					.Get(&ID)
					.and_then(|Connection| Connection.get("chunks").cloned())
					.unwrap_or_else(|| json!([]));

				if !ID.is_empty() {
					State.NetworkConnections.UpdateEntry(&ID, |Connection| {
						Connection.insert("chunks".to_string(), json!([]));
					});
				}

				Ok(Chunks)
			})
		},

		// ---- Extension locks, activation and performance ----
		"acquireExtensionLock" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let CallID = KeyAt(&Parameters, 0);

				let ExtensionID = KeyAt(&Parameters, 1);

				if !CallID.is_empty() {
					State.ExtensionLocks.Insert(
						CallID.clone(),
						json!({
							"acquiredAt": NowMillis(),
							"callId": CallID,
							"extensionId": ExtensionID,
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"releaseExtensionLock" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.ExtensionLocks.Remove(&KeyAt(&Parameters, 0));

				Ok(json!(null))
			})
		},

		"activateExtension" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ExtensionID = KeyAt(&Parameters, 0);

				if !ExtensionID.is_empty() {
					if !State.Extensions.Contains(&ExtensionID) {
						State.Extensions.Insert(
							ExtensionID.clone(),
							json!({ "extensionId": ExtensionID }),
						);
					}

					State.Extensions.UpdateEntry(&ExtensionID, |Extension| {
						Extension.insert(
							"activateRequestedAt".to_string(),
							json!(NowMillis()),
						);

						Extension.insert(
							"reason": ValueAt(&Parameters, 1),
						);

						Extension.insert("state".to_string(), json!("activating"));
					});
				}

				Ok(json!(null))
			})
		},

		"onWillActivateExtension" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ExtensionID = KeyText(&ValueAt(&Parameters, 0));

				if !ExtensionID.is_empty() {
					if !State.Extensions.Contains(&ExtensionID) {
						State.Extensions.Insert(
							ExtensionID.clone(),
							json!({ "extensionId": ExtensionID }),
						);
					}

					State.Extensions.UpdateEntry(&ExtensionID, |Extension| {
						Extension.insert("state".to_string(), json!("willActivate"));

						Extension.insert(
							"willActivateAt".to_string(),
							json!(NowMillis()),
						);
					});
				}

				Ok(json!(null))
			})
		},

		"onDidActivateExtension" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ExtensionID = KeyText(&ValueAt(&Parameters, 0));

				if !ExtensionID.is_empty() {
					if !State.Extensions.Contains(&ExtensionID) {
						State.Extensions.Insert(
							ExtensionID.clone(),
							json!({ "extensionId": ExtensionID }),
						);
					}

					State.Extensions.UpdateEntry(&ExtensionID, |Extension| {
						Extension.insert("state".to_string(), json!("activated"));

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

						Extension.insert("reason".to_string(), ValueAt(&Parameters, 4));
					});
				}

				Ok(json!(null))
			})
		},

		"onExtensionActivationError" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ExtensionID = KeyText(&ValueAt(&Parameters, 0));

				if !ExtensionID.is_empty() {
					if !State.Extensions.Contains(&ExtensionID) {
						State.Extensions.Insert(
							ExtensionID.clone(),
							json!({ "extensionId": ExtensionID }),
						);
					}

					State.Extensions.UpdateEntry(&ExtensionID, |Extension| {
						Extension.insert("state".to_string(), json!("error"));

						Extension.insert("error".to_string(), ValueAt(&Parameters, 1));

						Extension.insert(
							"missingExtensionDependency".to_string(),
							ValueAt(&Parameters, 2),
						);

						Extension.insert(
							"failedAt".to_string(),
							json!(NowMillis()),
						);
					});
				}

				Ok(json!(null))
			})
		},

		"onExtensionRuntimeError" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let ExtensionID = KeyText(&ValueAt(&Parameters, 0));

				if !ExtensionID.is_empty() {
					if !State.Extensions.Contains(&ExtensionID) {
						State.Extensions.Insert(
							ExtensionID.clone(),
							json!({ "extensionId": ExtensionID }),
						);
					}

					State.Extensions.UpdateEntry(&ExtensionID, |Extension| {
						let Errors = Extension
							.entry("runtimeErrors".to_string())
							.or_insert_with(|| json!([]));

						if let Some(Array) = Errors.as_array_mut() {
							Array.push(json!({
								"at": NowMillis(),
								"error": ValueAt(&Parameters, 1),
							}));
						}
					});
				}

				Ok(json!(null))
			})
		},

		"setPerformanceMarks" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.PerformanceMarks.Insert(
					"marks".to_string(),
					ValueAt(&Parameters, 0),
				);

				Ok(json!(null))
			})
		},

		// ---- Custom editor / document events ----
		"onContentChange" | "onDidEdit"
		| "onDidChangeCustomEditorOutline"
		| "onDidChangeCustomTextEditorSelection" => {
			let MethodNameOwned = MethodName.to_string();

			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.DocumentEvents.Append(
					MethodNameOwned,
					json!({
						"at": NowMillis(),
						"parameters": Parameters,
					}),
				);

				Ok(json!(null))
			})
		},

		// A text-document-content provider fired `onDidChange`: replace the
		// open document's content, push the replacement to the workbench
		// (`sky://editor/apply-text-edits`) and tell the owning extension host
		// through the existing `$acceptModelChanged` full-content channel so
		// its document mirror sees the new version.
		"onVirtualDocumentChange" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				State.DocumentEvents.Append(
					"onVirtualDocumentChange".to_string(),
					json!({
						"at": NowMillis(),
						"parameters": Parameters.clone(),
					}),
				);

				let (UriValue, ContentValue) = match &Parameters {
					Value::Array(_) => (
						ValueAt(&Parameters, 0),
						ValueAt(&Parameters, 1),
					),

					Value::Object(Object) => (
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
					),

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

						return Ok(json!(null));
					},
				};

				let Uri = match crate::Environment::Utility::URIParsing::Fn(
					&UriValue,
				) {
					Ok(Uri) => Uri,

					Err(Error) => {
						dev_log!(
							"model",
							"warn: [MainThreadServices] onVirtualDocumentChange \
							 received invalid URI: {}",
							Error
						);

						return Ok(json!(null));
					},
				};

				let mut UpdateOutcome = None;

				let mut NewVersion = 0i64;

				let mut FullRange = None;

				run_time
					.Environment
					.ApplicationState
					.Feature
					.Documents
					.OpenDocuments
					.update(Uri.as_str(), |_, Document| {
						let LastLine = Document
							.Lines
							.last()
							.cloned()
							.unwrap_or_default();

						let EndLine = Document.Lines.len().max(1);

						let EndColumn =
							LastLine.encode_utf16().count() + 1;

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
					});

				match UpdateOutcome {
					Some(Ok(Outcome)) if Outcome.ShouldNotify() => {},

					Some(Ok(_)) => {
						dev_log!(
							"model",
							"warn: [MainThreadServices] Ignoring stale virtual \
							 document change for {}",
							Uri
						);

						return Ok(json!(null));
					},

					Some(Err(Error)) => {
						dev_log!(
							"model",
							"warn: [MainThreadServices] Failed to apply virtual \
							 document change for {}: {}",
							Uri,
							Error
						);

						return Ok(json!(null));
					},

					None => {
						dev_log!(
							"model",
							"warn: [MainThreadServices] Received virtual document \
							 change for unknown document: {}",
							Uri
						);

						return Ok(json!(null));
					},
				}

				let URIString = Uri.to_string();

				if let Some(Range) = FullRange {
					match crate::IPC::SkyEmit::LogSkyEmit(
						&run_time.Environment.ApplicationHandle,
						Common::IPC::SkyEvent::Enum::EditorApplyTextEdits.AsStr(),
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

				let SideCar = match crate::Environment::LanguageFeatureProvider::ProviderLookup::GetMatchingProvider(
					run_time.Environment.as_ref(),
					&Uri,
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
							Uri,
							Error
						);
					},

					Ok(_) => {},
				}

				Ok(json!(null))
			})
		},

		// ---- Automation ----
		"onDidChangeDetails" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				if !Handle.is_empty() {
					State.AutomationStates.Insert(
						format!("details:{}", Handle),
						json!({
							"at": NowMillis(),
							"details": ValueAt(&Parameters, 1),
						}),
					);
				}

				Ok(json!(null))
			})
		},

		"onDidChangeIntegration" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				State.AutomationProviders.UpdateEntry(&Handle, |Provider| {
					Provider.insert("integration".to_string(), ValueAt(&Parameters, 1));

					Provider.insert(
						"changedAt".to_string(),
						json!(NowMillis()),
					);
				});

				Ok(json!(null))
			})
		},

		"onDidChangeProvider" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				State.AutomationProviders.UpdateEntry(&Handle, |Provider| {
					Provider.insert("changedAt".to_string(), json!(NowMillis()));
				});

				Ok(json!(null))
			})
		},

		"runAutomation" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				let Request = ValueAt(&Parameters, 1);

				let RunID = format!("automation-run-{}", State.NextAutomationID.Next());

				let mut Run = Request;

				if let Some(Object) = Run.as_object_mut() {
					Object.insert("handle".to_string(), json!(Handle));

					Object.insert("id".to_string(), json!(RunID));

					Object.insert("startedAt".to_string(), json!(NowMillis()));

					Object.insert("state".to_string(), json!("running"));
				}

				State.AutomationRuns.Insert(RunID, Run.clone());

				Ok(Run)
			})
		},

		"reconcileAutomationRun" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				let RunID = KeyAt(&Parameters, 1);

				State.AutomationRuns.UpdateEntry(&RunID, |Run| {
					Run.insert("reconciledAt".to_string(), json!(NowMillis()));

					Run.insert("reconciledBy".to_string(), json!(Handle));
				});

				Ok(json!(null))
			})
		},

		"writeAutomationState" => {
			effect!(run_time, {
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				let ExpectedRevision = ValueAt(&Parameters, 1)
					.as_u64()
					.unwrap_or(0);

				let ValueText = KeyAt(&Parameters, 2);

				let Current = State
					.AutomationStates
					.Get(&Handle)
					.and_then(|Entry| Entry.get("revision").and_then(Value::as_u64))
					.unwrap_or(0);

				let Revision = if ExpectedRevision == Current {
					Current + 1
				} else {
					Current
				};

				State.AutomationStates.Insert(
					Handle.clone(),
					json!({
						"handle": Handle,
						"revision": Revision,
						"updatedAt": NowMillis(),
						"value": ValueText,
					}),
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
				let State = &run_time.Environment.ApplicationState.Feature.MainThread.Services;

				let Handle = KeyAt(&Parameters, 0);

				State.AutomationStates.UpdateEntry(&Handle, |Entry| {
					Entry.insert(
						"disabled".to_string(),
						json!({
							"at": NowMillis(),
							"expectedRevision": ValueAt(&Parameters, 2),
							"optionId": KeyAt(&Parameters, 1),
							"reason": ValueAt(&Parameters, 3),
						}),
					);
				});

				Ok(json!(null))
			})
		},

		// ---- Extension service and document diff ----
		"getExtension" => {
			effect!(run_time, {
				let ID = KeyAt(&Parameters, 0);

				if ID.is_empty() {
					return Ok(Value::Null);
				}

				let Provider:Arc<dyn ExtensionManagement::Trait> =
					run_time.Environment.Require();

				let Extension = match Provider.GetExtension(ID).await {
					Ok(Some(Extension)) => Extension,

					_ => return Ok(Value::Null),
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

					Some(Value::Object(Object)) => Object
						.get("external")
						.or_else(|| Object.get("path"))
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string(),

					_ => String::new(),
				};

				let Location = if LocationText.is_empty() {
					Value::Null
				} else {
					crate::IPC::URIComponents::FromURL::Fn(&LocationText)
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

				if let Some(Main) = Extension.get("Main").and_then(Value::as_str) {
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

				if let Some(Contributes) = Extension.get("Contributes").cloned() {
					Description
						.insert("contributes".to_string(), Contributes);
				}

				Ok(Value::Object(Description))
			})
		},

		"computeDocumentDiff" => {
			effect!(run_time, {
				let OriginalURI = URIAt(&Parameters, 0);

				let ModifiedURI = URIAt(&Parameters, 1);

				let IgnoreTrimWhitespace = ValueAt(&Parameters, 2)
					.as_bool()
					.unwrap_or(false);

				let Documents = &run_time.Environment.ApplicationState.Feature.Documents;

				let Some(Original) = Documents.Get(&OriginalURI) else {
					return Ok(Value::Null);
				};

				let Some(Modified) = Documents.Get(&ModifiedURI) else {
					return Ok(Value::Null);
				};

				let Normalize = |Line:&String| -> String {
					if IgnoreTrimWhitespace {
						Line.trim().to_string()
					} else {
						Line.clone()
					}
				};

				let OriginalLines:Vec<String> = Original
					.Lines
					.iter()
					.map(|Line| Normalize(Line))
					.collect();

				let ModifiedLines:Vec<String> = Modified
					.Lines
					.iter()
					.map(|Line| Normalize(Line))
					.collect();

				let mut Prefix = 0usize;

				while Prefix < OriginalLines.len()
					&& Prefix < ModifiedLines.len()
					&& OriginalLines[Prefix] == ModifiedLines[Prefix]
				{
					Prefix += 1;
				}

				let mut Suffix = 0usize;

				while Suffix < OriginalLines.len().saturating_sub(Prefix)
					&& Suffix < ModifiedLines.len().saturating_sub(Prefix)
					&& OriginalLines[OriginalLines.len() - 1 - Suffix]
						== ModifiedLines[ModifiedLines.len() - 1 - Suffix]
				{
					Suffix += 1;
				}

				let OriginalEnd = OriginalLines.len() - Suffix;

				let ModifiedEnd = ModifiedLines.len() - Suffix;

				if Prefix == OriginalEnd && Prefix == ModifiedEnd {
					return Ok(json!([]));
				}

				Ok(json!([{
					"innerChanges": [],
					"modifiedRange": {
						"endColumn": 1,
						"endLineNumber": ModifiedEnd + 1,
						"startColumn": 1,
						"startLineNumber": Prefix + 1,
					},
					"originalRange": {
						"endColumn": 1,
						"endLineNumber": OriginalEnd + 1,
						"startColumn": 1,
						"startLineNumber": Prefix + 1,
					},
				}]))
			})
		},

		_ => None,
	}
}
