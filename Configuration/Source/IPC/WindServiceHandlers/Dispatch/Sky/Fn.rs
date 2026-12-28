//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Sky::Fn::Fn: boot-time event replay

/// Replays retained Mountain state to the renderer and returns per-category
/// counts as JSON.
///
/// Always returns `Ok`; emit failures are ignored and not reported as `Err`.
///
/// Replays tree views, SCM providers, retained provider-scoped
/// `sky://scm/command` payloads (groups/resources/provider features), legacy
/// SCM groups/resource updates, retained `setContext` keys, extension
/// commands, terminals, output channels, diagnostics and status bar entries.
///
/// ## Limits
///
/// - Emits whose `.is_ok()` result increments a returned replay count stay
///   direct Tauri emits so the counts reflect accepted deliveries. The
///   non-counting buffered `sky://terminal/data`, `sky://output/replace` and
///   `sky://output/show` emits go through `IPC::SkyEmit::LogSkyEmit`, which
///   logs the outcome and counts a failed emit as a bounded gap under
///   `ReactorBestEffort`.
#[Rail::gated]
pub async fn Fn(
	ApplicationHandle:AppHandle,

	RunTime:Arc<ApplicationRunTime>,
) -> Result<Value, String> {
	let mut TreeViewCount:usize = 0;

	let mut SCMCount:usize = 0;

	let mut SCMGroupCount:usize = 0;

	let mut SCMResourceUpdateCount:usize = 0;

	let mut SCMCommandCount:usize = 0;

	let mut ContextKeyCount:usize = 0;

	let mut CommandCount:usize = 0;

	let mut TerminalCount:usize = 0;

	let mut TerminalDataBytes:usize = 0;

	// ── Tree views ────────────────────────────────────────────────────────
	// Payloads are built while the guard is held and emitted only after it
	// is released: Tauri delivers an event to Rust listeners on the emitting
	// thread, so a listener that re-enters `ActiveTreeViews` would otherwise
	// deadlock against the replay's own guard.
	let TreeViewPayloads:Vec<Value> = {
		let mut Payloads:Vec<Value> = Vec::new();

		#[cfg(not(feature = "ReactorSurfaceState"))]
		{
			let _ = RunTime
				.Environment
				.ApplicationState
				.Feature
				.TreeViews
				.ActiveTreeViews
				.scan::<String, ()>(.., |ViewID, DTO| {
					Payloads.push(serde_json::json!({
						"options": {
							"canSelectMany": DTO.CanSelectMany,
							"showCollapseAll": DTO.HasHandleDrag,
							"title": M!(DTO.Title.clone() |> Default),
						},
						"viewId": ViewID,
					}));

					std::ops::ControlFlow::Continue(())
				});
		}

		#[cfg(feature = "ReactorSurfaceState")]
		{
			RunTime
				.Environment
				.ApplicationState
				.Feature
				.TreeViews
				.ActiveTreeViews
				.Read(|Views| {
					for (ViewID, DTO) in Views {
						Payloads.push(serde_json::json!({
							"options": {
								"canSelectMany": DTO.CanSelectMany,
								"showCollapseAll": DTO.HasHandleDrag,
								"title": M!(DTO.Title.clone() |> Default),
							},
							"viewId": ViewID,
						}));
					}
				});
		}

		Payloads
	};

	for Payload in TreeViewPayloads {
		if ApplicationHandle.emit("sky://tree-view/create", Payload).is_ok() {
			TreeViewCount += 1;
		}
	}

	// ── SCM providers ─────────────────────────────────────────────────────
	// Pre-DTO-Identifier-field DTOs default `Identifier` to "" (serde
	// default); fall back to "git" for that upgrade-path mismatch.
	let SCMProviderPayloads:Vec<Value> = {
		let mut Payloads:Vec<Value> = Vec::new();

		#[cfg(not(feature = "ReactorDiagnostics"))]
		let _ = RunTime
			.Environment
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.scan::<u64, ()>(.., |Handle, DTO| {
				let RootURIStr = M!(
					DTO.RootURI
						.as_ref()
						|> Child("external")
						|> Clone
						|> Or_Else(|| M!(DTO.RootURI
							.as_ref()
							|> Child("path")
							|> Clone))
						|> Map(|V| V.as_str().unwrap_or("").to_string())
						|> Default
				);

				let SCMID = if DTO.Identifier.is_empty() {
					"git".to_string()
				} else {
					DTO.Identifier.clone()
				};

				Payloads.push(serde_json::json!({
					"extensionId": "",
					"handle": *Handle,
					"iconPath": &DTO.IconPath,
					"inputBoxDocumentUri": &DTO.InputBoxDocumentURI,
					"label": DTO.Label,
					"parentHandle": DTO.ParentHandle,
					"rootUri": RootURIStr,
					"scmID": SCMID,
				}));

				std::ops::ControlFlow::Continue(())
			});

		#[cfg(feature = "ReactorDiagnostics")]
		RunTime.Environment.ApplicationState.Feature.Markers.Handle.Providers(
			|Providers| {
				for (Handle, DTO) in Providers.iter() {
					let RootURIStr = M!(
						DTO.RootURI
							.as_ref()
							|> Child("external")
							|> Clone
							|> Or_Else(|| M!(DTO.RootURI
								.as_ref()
								|> Child("path")
								|> Clone))
							|> Map(|V| V.as_str().unwrap_or("").to_string())
							|> Default
					);

					let SCMID = if DTO.Identifier.is_empty() {
						"git".to_string()
					} else {
						DTO.Identifier.clone()
					};

					Payloads.push(serde_json::json!({
						"extensionId": "",
						"handle": *Handle,
						"iconPath": &DTO.IconPath,
						"inputBoxDocumentUri": &DTO.InputBoxDocumentURI,
						"label": DTO.Label,
						"parentHandle": DTO.ParentHandle,
						"rootUri": RootURIStr,
						"scmID": SCMID,
					}));
				}
			},
		);

		Payloads
	};

	for Payload in SCMProviderPayloads {
		if ApplicationHandle.emit("sky://scm/register", Payload).is_ok() {
			SCMCount += 1;
		}
	}

	// ── SCM UI commands (groups, resources, provider features) ────────────
	// The main-thread SCM RPCs (`$scm:registerGroups`,
	// `$scm:spliceResourceStates`, `$scm:updateSourceControl`, ...) only emit
	// `sky://scm/command`; they do not populate the legacy group/resource
	// marker maps below. Replay the retained commands verbatim after provider
	// registration so a freshly loaded renderer rebuilds the same groups,
	// resource rows and input-box/provider features. Sky queues these until
	// `__CEL_SERVICES__.SCM` exists, so the replay may arrive before the
	// workbench has finished booting.
	let SCMCommandPayloads:Vec<Value> =
		crate::Track::Effect::CreateEffectForRequest::SCM::Replay::Snapshot()
			.await;

	for Payload in SCMCommandPayloads {
		if ApplicationHandle.emit("sky://scm/command", Payload).is_ok() {
			SCMCommandCount += 1;
		}
	}

	// ── SCM resource groups ───────────────────────────────────────────────
	// Cocoon's `createResourceGroup(GroupID, Label)` mints
	// `GroupHandle = "${ProviderHandle}/${GroupID}"` and fires
	// `register_scm_resource_group` to Mountain. Replay must reconstruct the
	// same handle so InstallSCM's `SCMShimByHandle`/`SCMShimRegistry` lookup
	// resolves the same shim that the live wire path would. Without this
	// replay leg the workbench shows the provider header but zero groups,
	// because `sky://scm/registerGroup` was emitted before SkyBridge's
	// listener was up and Tauri events are not buffered.
	//
	// We resolve `scmID` from the providers map (defaulting to "git" if
	// `Identifier` is empty - matches the provider-replay fallback above).
	let ProviderIdentifierByHandle:std::collections::HashMap<u64, String> = {
		let mut Map = std::collections::HashMap::new();

		#[cfg(not(feature = "ReactorDiagnostics"))]
		let _ = RunTime
			.Environment
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.scan::<u64, ()>(.., |Handle, DTO| {
				Map.insert(
					*Handle,
					if DTO.Identifier.is_empty() {
						"git".to_string()
					} else {
						DTO.Identifier.clone()
					},
				);

				std::ops::ControlFlow::Continue(())
			});

		#[cfg(feature = "ReactorDiagnostics")]
		RunTime.Environment.ApplicationState.Feature.Markers.Handle.Providers(
			|Providers| {
				for (Handle, DTO) in Providers.iter() {
					Map.insert(
						*Handle,
						if DTO.Identifier.is_empty() {
							"git".to_string()
						} else {
							DTO.Identifier.clone()
						},
					);
				}
			},
		);

		Map
	};

	// The payloads are collected inside `ReplaySCMGroups` while the guard is
	// held and emitted after it is released, so a listener that re-enters
	// `SourceControlManagementGroups` cannot meet the replay's own guard.
	#[cfg(not(feature = "ReactorDiagnostics"))]
	{
		SCMGroupCount = ReplaySCMGroups(
			&RunTime
				.Environment
				.ApplicationState
				.Feature
				.Markers
				.SourceControlManagementGroups,
			&ProviderIdentifierByHandle,
			|Event, Payload| ApplicationHandle.emit(Event, Payload).is_ok(),
		);
	}

	#[cfg(feature = "ReactorDiagnostics")]
	{
		SCMGroupCount = ReplaySCMGroups(
			&RunTime
				.Environment
				.ApplicationState
				.Feature
				.Markers
				.Handle
				.Groups(|Groups| {
					let Snapshot = bbtree::BBTreeMap::new();

					for (Handle, ProviderGroups) in Groups.iter() {
						let _ = Snapshot
							.insert(*Handle, (**ProviderGroups).clone());
					}

					Snapshot
				}),
			&ProviderIdentifierByHandle,
			|Event, Payload| ApplicationHandle.emit(Event, Payload).is_ok(),
		);
	}

	// ── SCM resource updates ──────────────────────────────────────────────
	// After group registration, replay the most recent resource snapshot for
	// each (provider, group) so the workbench's tree populates with the
	// extension's current working-tree state without waiting for the next
	// `update_scm_group` to land. Without this the panel stays empty until
	// the user makes a file change that triggers a fresh group update.
	let SCMResourcePayloads:Vec<Value> = {
		let mut Payloads:Vec<Value> = Vec::new();

		#[cfg(not(feature = "ReactorDiagnostics"))]
		let _ = RunTime
			.Environment
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementResources
			.scan::<u64, ()>(.., |ProviderHandle, GroupsByID| {
				let SCMID = ProviderIdentifierByHandle
					.get(ProviderHandle)
					.cloned()
					.unwrap_or_else(|| "git".to_string());

				for (GroupID, ResourceList) in GroupsByID.iter() {
					Payloads.push(serde_json::json!({
						"groupHandle": format!("{}/{}", ProviderHandle, GroupID),
						"groupId": GroupID,
						"providerId": SCMID,
						"resourceStates": ResourceList,
						"scmHandle": *ProviderHandle,
					}));
				}

				std::ops::ControlFlow::Continue(())
			});

		#[cfg(feature = "ReactorDiagnostics")]
		RunTime.Environment.ApplicationState.Feature.Markers.Handle.Resources(
			|Resources| {
				for (ProviderHandle, GroupsByID) in Resources.iter() {
					let SCMID = ProviderIdentifierByHandle
						.get(ProviderHandle)
						.cloned()
						.unwrap_or_else(|| "git".to_string());

					for (GroupID, ResourceList) in GroupsByID.iter() {
						Payloads.push(serde_json::json!({
							"groupHandle": format!("{}/{}", ProviderHandle, GroupID),
							"groupId": GroupID,
							"providerId": SCMID,
							"resourceStates": ResourceList,
							"scmHandle": *ProviderHandle,
						}));
					}
				}
			},
		);

		Payloads
	};

	for Payload in SCMResourcePayloads {
		if ApplicationHandle.emit("sky://scm/updateGroup", Payload).is_ok() {
			SCMResourceUpdateCount += 1;
		}
	}

	// ── Context keys (extension `setContext`) ─────────────────────────────
	// Extensions set when-clause state through `setContext`/`_setContext`,
	// which Mountain relays to the workbench as a fire-and-forget
	// `sky://command/execute` (`_setContext`). The renderer's context key
	// service is rebuilt on reload, so replay the retained keys once the
	// bridge is installed; otherwise keys such as `git.state` stay unset and
	// the SCM view keeps showing its "Scanning folder for Git repositories..."
	// welcome content even though the extension host already scanned the
	// repository.
	let ContextKeyPayloads = crate::Command::ContextKeys::Snapshot();

	for (Key, ContextValue) in ContextKeyPayloads {
		if ApplicationHandle
			.emit(
				"sky://command/execute",
				serde_json::json!({
					"args": [Key, ContextValue],
					"id": "_setContext",
				}),
			)
			.is_ok()
		{
			ContextKeyCount += 1;
		}
	}

	// ── Extension commands ────────────────────────────────────────────────
	// Emit ONE batched event with the whole array. Per-command emits
	// (one per registered command, ~1000+ during extension boot) saturate
	// Tauri's shared WKWebView IPC channel and starve keystroke delivery.
	// SkyBridge accepts `{ commands: [...] }` or `{ id, commandID, kind }`.
	let mut Batch:Vec<serde_json::Value> = Vec::new();

	let _ = RunTime
		.Environment
		.ApplicationState
		.Extension
		.Registry
		.CommandRegistry
		.scan::<String, ()>(.., |CommandID, Handler| {
			Batch.push(serde_json::json!({
				"commandID": CommandID,
				"id": CommandID,
				"kind": (match Handler {
				CommandHandler::Native(_) => {
					return std::ops::ControlFlow::Continue(());
				},

				// Relay commands are the workbench's own - Sky already
				// knows them, so replaying them back as extension
				// commands would duplicate the catalogue it just
				// registered.
				#[Rail::when("Capability/CommandRelay")]
				CommandHandler::Relay(_) => {
					return std::ops::ControlFlow::Continue(());
				},

				CommandHandler::Proxied { .. } => "extension",
			}),
			}));

			use crate::Environment::Workspace::CommandProvider::Types::CommandHandler::Enum as CommandHandler;

			std::ops::ControlFlow::Continue(())
		});

	if !Batch.is_empty() {
		let Count = Batch.len();

		if ApplicationHandle
			.emit(
				"sky://command/register",
				serde_json::json!({ "commands": Batch }),
			)
			.is_ok()
		{
			CommandCount = Count;
		}
	}

	// ── Terminals + buffered stdout ───────────────────────────────────────
	// Each active terminal needs its `create` event AND any buffered stdout
	// the PTY reader produced before SkyBridge was up. Without this, the
	// shell's first prompt is silently dropped and the user sees an empty
	// terminal pane until they type.
	// Payloads are collected while the `ActiveTerminals` guard is held and
	// emitted after it is released; a listener that re-enters the terminal
	// map cannot meet the replay's own guard.
	TerminalCount = ReplayTerminals(
		&RunTime.Environment.ApplicationState.Feature.Terminals,
		|Event, Payload| ApplicationHandle.emit(Event, Payload).is_ok(),
	);

	#[cfg(not(feature = "ReactorTerminal"))]
	let BufferedTerminalOutput =
		crate::Environment::Runtime::TerminalProvider::Output::Fn::Fn();

	#[cfg(feature = "ReactorTerminal")]
	let BufferedTerminalOutput =
		crate::Environment::Runtime::TerminalProvider::Output::Fn::Fn().await;

	for (TerminalID, Bytes) in BufferedTerminalOutput {
		// Native terminals receive their history through the workbench's
		// `localPty` channel: `localPty:start` emits pending output on first
		// start and `sky://terminal/replay` on live reattach / revival.
		// Re-sending the whole buffer here would paint it twice. Only
		// extension custom-PTY terminals (which have no LocalPty in the
		// workbench) need this raw data replay.
		if !crate::Environment::Runtime::TerminalProvider::Extensions::IsExtensionTerminal::Fn(TerminalID) {
			continue;
		}

		TerminalDataBytes += Bytes.len();

		let _ = crate::IPC::SkyEmit::LogSkyEmit(
			&ApplicationHandle,
			"sky://terminal/data",
			serde_json::json!({ "data": String::from_utf8_lossy(&Bytes).to_string(), "id": TerminalID }),
		);
	}

	// ── Output channels (create + buffered content) ──────────────────────
	// `Feature.OutputChannels` retains each channel's name, buffered text
	// and visibility (populated by the OutputProvider and the generic
	// notification rail's output handlers). Replay re-creates the channel,
	// then pushes the buffered tail through `sky://output/replace` -
	// atomic in Sky's bridge, so content delivered live after the
	// listeners came up is not duplicated.
	let mut OutputChannelCount:usize = 0;

	let mut OutputReplayBytes:usize = 0;

	let OutputChannels =
		RunTime.Environment.ApplicationState.Feature.OutputChannels.GetAll();

	for (ChannelID, DTO) in OutputChannels.iter() {
		let Name = if DTO.Name.is_empty() {
			ChannelID.clone()
		} else {
			DTO.Name.clone()
		};

		if ApplicationHandle
			.emit(
				"sky://output/create",
				OutputCreateDTO { id:ChannelID.clone(), name:Name },
			)
			.is_ok()
		{
			OutputChannelCount += 1;
		}

		if DTO.Buffer.is_empty() {
			continue;
		}

		let Tail = {
			let Lines:Vec<&str> = DTO.Buffer.split_inclusive('\n').collect();

			if Lines.len() > OutputReplayMaxLines {
				Lines[Lines.len() - OutputReplayMaxLines..].concat()
			} else {
				DTO.Buffer.clone()
			}
		};

		OutputReplayBytes += Tail.len();

		let _ = crate::IPC::SkyEmit::LogSkyEmit(
			&ApplicationHandle,
			"sky://output/replace",
			OutputReplaceDTO { channel:ChannelID.clone(), value:Tail },
		);

		if DTO.IsVisible {
			let _ = crate::IPC::SkyEmit::LogSkyEmit(
				&ApplicationHandle,
				"sky://output/show",
				OutputShowDTO {
					channel:ChannelID.clone(),
					preserve_focus:None,
					visible:None,
				},
			);
		}
	}

	// ── Diagnostics (markers per owner) ───────────────────────────────────
	// `Feature.Diagnostics` retains the full owner → URI → markers map.
	// Re-emit one `sky://diagnostics/changed` per owner in the same
	// payload shape `DiagnosticProvider::SetDiagnostics` produces, so
	// SkyBridge's marker bridge repopulates `IMarkerService` (squiggles +
	// Problems panel) without waiting for the next language-server push.
	let mut DiagnosticsOwnerCount:usize = 0;

	let mut DiagnosticsURICount:usize = 0;

	let Diagnostics =
		RunTime.Environment.ApplicationState.Feature.Diagnostics.GetAll();

	for (Owner, MarkersByURI) in Diagnostics.iter() {
		if MarkersByURI.is_empty() {
			continue;
		}

		let URIs:Vec<String> = MarkersByURI.keys().cloned().collect();

		let ChangedEntries:Vec<serde_json::Value> = MarkersByURI
			.iter()
			.map(
				|(URI, Markers)| serde_json::json!({ "markers": Markers, "uri": URI }),
			)
			.collect();

		if ApplicationHandle
			.emit(
				"sky://diagnostics/changed",
				serde_json::json!({
					"Owner": Owner,
					"URIs": URIs,
					"changedURIs": ChangedEntries,
					"owner": Owner,
				}),
			)
			.is_ok()
		{
			DiagnosticsOwnerCount += 1;

			DiagnosticsURICount += MarkersByURI.len();
		}
	}

	// ── Status bar entries ────────────────────────────────────────────────
	// `Feature.Markers.ActiveStatusBarItems` retains every entry pushed
	// through `SetStatusBarEntry`. Replay mirrors the live payload shape
	// of `SetStatusBarEntryImpl` so SkyBridge's `SetOrUpdateEntry`
	// upserts into `IStatusbarService` identically.
	let mut StatusBarCount:usize = 0;

	let StatusBarItems = RunTime
		.Environment
		.ApplicationState
		.Feature
		.Markers
		.GetStatusBarItems();

	for (EntryID, Entry) in StatusBarItems.iter() {
		if ApplicationHandle
			.emit(
				"sky://statusbar/set-entry",
				serde_json::json!({
					"accessibilityInformation": Entry.AccessibilityInformation,
					"alignment": if Entry.IsAlignedLeft { 0 } else { 1 },
					"backgroundColor": Entry.BackgroundColor,
					"color": Entry.Color,
					"command": Entry.Command,
					"extensionId": Entry.ExtensionIdentifier,
					"id": EntryID,
					"itemId": Entry.ItemIdentifier,
					"name": Entry.Name,
					"priority": Entry.Priority,
					"text": Entry.Text,
					"tooltip": Entry.Tooltip,
				}),
			)
			.is_ok()
		{
			StatusBarCount += 1;
		}
	}

	dev_log!(
		"sky-emit",
		"[SkyEmit] replay-events tree-views={} scm={} scm-groups={} \
		 scm-resource-updates={} scm-commands={} context-keys={} commands={} \
		 terminals={} terminal-bytes={} \
		 output-channels={} output-bytes={} diagnostics-owners={} \
		 diagnostics-uris={} statusbar={}",
		TreeViewCount,
		SCMCount,
		SCMGroupCount,
		SCMResourceUpdateCount,
		SCMCommandCount,
		ContextKeyCount,
		CommandCount,
		TerminalCount,
		TerminalDataBytes,
		OutputChannelCount,
		OutputReplayBytes,
		DiagnosticsOwnerCount,
		DiagnosticsURICount,
		StatusBarCount
	);

	Ok(serde_json::json!({
		"commands": CommandCount,
		"contextKeys": ContextKeyCount,
		"diagnosticsOwners": DiagnosticsOwnerCount,
		"diagnosticsUris": DiagnosticsURICount,
		"outputChannels": OutputChannelCount,
		"outputReplayBytes": OutputReplayBytes,
		"scmCommands": SCMCommandCount,
		"scmGroups": SCMGroupCount,
		"scmProviders": SCMCount,
		"scmResourceUpdates": SCMResourceUpdateCount,
		"statusBarItems": StatusBarCount,
		"terminalDataBytes": TerminalDataBytes,
		"terminals": TerminalCount,
		"treeViews": TreeViewCount,
	}))
}

use std::sync::Arc;

use Common::Generated::Contract::CrossLanguage::{
	OutputCreateDTO,
	OutputReplaceDTO,
	OutputShowDTO,
};
use serde_json::Value;
use tauri::{AppHandle, Emitter};

use super::{
	OutputReplayMaxLines::Const as OutputReplayMaxLines,
	ReplaySCMGroups::Fn as ReplaySCMGroups,
	ReplayTerminals::Fn as ReplayTerminals,
};
use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
