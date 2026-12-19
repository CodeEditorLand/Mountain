//! # Mountain::IPC::WindServiceHandlers::Sky: boot-time event replay
//!
//! ## Contract
//!
//! - `Fn(AppHandle, Arc<ApplicationRunTime>) -> Result<Value, String>`:
//!   replays retained state as `sky://*` Tauri events and returns per-category
//!   counts as JSON.
//! - `MUST` replay tree views, SCM providers/groups/resource updates,
//!   extension commands, active terminals and buffered stdout, output
//!   channels (last 200 lines each), diagnostics per owner and status bar
//!   entries.
//! - `MUST NOT` emit while holding a state map guard; payloads are collected
//!   under the guard and emitted after it is released.
//!
//! ## Limits
//!
//! - Ignores emit failures; most counts include only accepted emits, but
//!   `terminalDataBytes` and `outputReplayBytes` count payload bytes
//!   regardless of emit success.
//! - Skips empty collections, empty output buffers and Native/Relay commands.
//! - `Fn` is `#[Rail::gated]`; gating is enforced by the attribute, not this
//!   file's body.
//! - `OutputReplayMaxLines` caps replayed output at 200 lines per channel.
//!
//! Implementation detail: `ReplaySCMGroups`, `ReplayTerminals` and
//! `OutputReplayMaxLines` are private to `Fn`; the helpers emit after releasing
//! the map guard.
//! Test harness: `mod Test` verifies both helpers do not hold a map guard
//! across `emit`.

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use parking_lot::Mutex;
use serde_json::Value;
use tauri::{AppHandle, Emitter};
use Common::SourceControlManagement::DTO::Group;

use crate::{
	ApplicationState::DTO::TerminalStateDTO::TerminalStateDTO,
	RunTime::ApplicationRunTime::ApplicationRunTime,
};

/// Per-channel cap on replayed output content. Build logs accumulate
/// megabytes; the workbench only needs the recent tail to repaint the
/// Output panel.
const OutputReplayMaxLines:usize = 200;

/// Replays retained Mountain state to the renderer and returns per-category
/// counts as JSON.
///
/// Always returns `Ok`; emit failures are ignored and not reported as `Err`.
#[Rail::gated]
pub async fn Fn(
	ApplicationHandle:AppHandle,

	RunTime:Arc<ApplicationRunTime>,
) -> Result<Value, String> {
	let mut TreeViewCount:usize = 0;

	let mut SCMCount:usize = 0;

	let mut SCMGroupCount:usize = 0;

	let mut SCMResourceUpdateCount:usize = 0;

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

		let _ = RunTime
			.Environment
			.ApplicationState
			.Feature
			.TreeViews
			.ActiveTreeViews
			.scan::<String, ()>(.., |ViewID, Dto| {
				Payloads.push(serde_json::json!({
					"options": {
						"canSelectMany": Dto.CanSelectMany,
						"showCollapseAll": Dto.HasHandleDrag,
						"title": M!(Dto.Title.clone() |> Default),
					},
					"viewId": ViewID,
				}));

				std::ops::ControlFlow::Continue(())
			});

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

		let _ = RunTime
			.Environment
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.scan::<u64, ()>(.., |Handle, Dto| {
				let RootURIStr = M!(
					Dto.RootURI
						.as_ref()
						|> Child("external")
						|> Clone
						|> Or_Else(|| M!(Dto.RootURI
							.as_ref()
							|> Child("path")
							|> Clone))
						|> Map(|V| V.as_str().unwrap_or("").to_string())
						|> Default
				);

				let SCMID = if Dto.Identifier.is_empty() {
					"git".to_string()
				} else {
					Dto.Identifier.clone()
				};

				Payloads.push(serde_json::json!({
					"extensionId": "",
					"handle": *Handle,
					"label": Dto.Label,
					"rootUri": RootURIStr,
					"scmId": SCMID,
				}));

				std::ops::ControlFlow::Continue(())
			});

		Payloads
	};

	for Payload in SCMProviderPayloads {
		if ApplicationHandle.emit("sky://scm/register", Payload).is_ok() {
			SCMCount += 1;
		}
	}

	// ── SCM resource groups ───────────────────────────────────────────────
	// Cocoon's `createResourceGroup(GroupID, Label)` mints
	// `GroupHandle = "${ProviderHandle}/${GroupId}"` and fires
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

		let _ = RunTime
			.Environment
			.ApplicationState
			.Feature
			.Markers
			.SourceControlManagementProviders
			.scan::<u64, ()>(.., |Handle, Dto| {
				let ID = if Dto.Identifier.is_empty() {
					"git".to_string()
				} else {
					Dto.Identifier.clone()
				};

				Map.insert(*Handle, ID);

				std::ops::ControlFlow::Continue(())
			});

		Map
	};

	// The payloads are collected inside `ReplaySCMGroups` while the guard is
	// held and emitted after it is released, so a listener that re-enters
	// `SourceControlManagementGroups` cannot meet the replay's own guard.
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

	// ── SCM resource updates ──────────────────────────────────────────────
	// After group registration, replay the most recent resource snapshot for
	// each (provider, group) so the workbench's tree populates with the
	// extension's current working-tree state without waiting for the next
	// `update_scm_group` to land. Without this the panel stays empty until
	// the user makes a file change that triggers a fresh group update.
	let SCMResourcePayloads:Vec<Value> = {
		let mut Payloads:Vec<Value> = Vec::new();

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
					let GroupHandle = format!("{}/{}", ProviderHandle, GroupID);

					Payloads.push(serde_json::json!({
						"groupHandle": GroupHandle,
						"groupId": GroupID,
						"providerId": SCMID,
						"resourceStates": ResourceList,
						"scmHandle": *ProviderHandle,
					}));
				}

				std::ops::ControlFlow::Continue(())
			});

		Payloads
	};

	for Payload in SCMResourcePayloads {
		if ApplicationHandle.emit("sky://scm/updateGroup", Payload).is_ok() {
			SCMResourceUpdateCount += 1;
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
			use crate::Environment::CommandProvider::CommandHandler;

			let Kind = match Handler {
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
			};

			Batch.push(serde_json::json!({
				"commandId": CommandID,
				"id": CommandID,
				"kind": Kind,
			}));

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
		&RunTime.Environment.ApplicationState.Feature.Terminals.ActiveTerminals,
		|Event, Payload| ApplicationHandle.emit(Event, Payload).is_ok(),
	);

	for (TerminalID, Bytes) in crate::Environment::TerminalProvider::Fn() {
		let DataString = String::from_utf8_lossy(&Bytes).to_string();

		TerminalDataBytes += Bytes.len();

		let _ = ApplicationHandle.emit(
			"sky://terminal/data",
			serde_json::json!({ "data": DataString, "id": TerminalID }),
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

	for (ChannelID, Dto) in OutputChannels.iter() {
		let Name = if Dto.Name.is_empty() {
			ChannelID.clone()
		} else {
			Dto.Name.clone()
		};

		if ApplicationHandle
			.emit(
				"sky://output/create",
				serde_json::json!({ "id": ChannelID, "name": Name }),
			)
			.is_ok()
		{
			OutputChannelCount += 1;
		}

		if Dto.Buffer.is_empty() {
			continue;
		}

		let Tail = {
			let Lines:Vec<&str> = Dto.Buffer.split_inclusive('\n').collect();

			if Lines.len() > OutputReplayMaxLines {
				Lines[Lines.len() - OutputReplayMaxLines..].concat()
			} else {
				Dto.Buffer.clone()
			}
		};

		OutputReplayBytes += Tail.len();

		let _ = ApplicationHandle.emit(
			"sky://output/replace",
			serde_json::json!({ "channel": ChannelID, "value": Tail }),
		);

		if Dto.IsVisible {
			let _ = ApplicationHandle.emit(
				"sky://output/show",
				serde_json::json!({ "channel": ChannelID }),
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

		let Uris:Vec<String> = MarkersByURI.keys().cloned().collect();

		let ChangedEntries:Vec<serde_json::Value> = MarkersByURI
			.iter()
			.map(
				|(URI, Markers)| serde_json::json!({ "markers": Markers, "uri": URI }),
			)
			.collect();

		let Payload = serde_json::json!({
			"Owner": Owner,
			"Uris": Uris,
			"changedURIs": ChangedEntries,
			"owner": Owner,
		});

		if ApplicationHandle.emit("sky://diagnostics/changed", Payload).is_ok()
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
		let Payload = serde_json::json!({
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
		});

		if ApplicationHandle.emit("sky://statusbar/set-entry", Payload).is_ok()
		{
			StatusBarCount += 1;
		}
	}

	dev_log!(
		"sky-emit",
		"[SkyEmit] replay-events tree-views={} scm={} scm-groups={} \
		 scm-resource-updates={} commands={} terminals={} terminal-bytes={} \
		 output-channels={} output-bytes={} diagnostics-owners={} \
		 diagnostics-uris={} statusbar={}",
		TreeViewCount,
		SCMCount,
		SCMGroupCount,
		SCMResourceUpdateCount,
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
		"diagnosticsOwners": DiagnosticsOwnerCount,
		"diagnosticsUris": DiagnosticsURICount,
		"outputChannels": OutputChannelCount,
		"outputReplayBytes": OutputReplayBytes,
		"scmGroups": SCMGroupCount,
		"scmProviders": SCMCount,
		"scmResourceUpdates": SCMResourceUpdateCount,
		"statusBarItems": StatusBarCount,
		"terminalDataBytes": TerminalDataBytes,
		"terminals": TerminalCount,
		"treeViews": TreeViewCount,
	}))
}

/// Emit `sky://scm/registerGroup` for every retained group.
///
/// `Emit` is the sink, `(event, payload) -> accepted`; `Fn` passes the Tauri
/// handle's `emit`, the tests pass a listener that re-enters the state.
///
/// The payloads are collected while the guard is held and emitted after it
/// is released. Tauri delivers an event on the emitting thread, so a
/// listener that reads `SourceControlManagementGroups` - the live
/// `register_scm_resource_group` handler does - would otherwise deadlock
/// against this function's own guard.
fn ReplaySCMGroups<F>(
	Groups:&BBTreeMap<u64, HashMap<String, Group::Struct>>,

	ProviderIdentifierByHandle:&HashMap<u64, String>,

	Emit:F,
) -> usize
where
	F: Fn(&str, Value) -> bool, {
	let mut Count:usize = 0;

	let mut Payloads:Vec<Value> = Vec::new();

	let _ = Groups.scan::<u64, ()>(.., |ProviderHandle, GroupsByID| {
		let SCMID = ProviderIdentifierByHandle
			.get(ProviderHandle)
			.cloned()
			.unwrap_or_else(|| "git".to_string());

		for (GroupID, GroupDto) in GroupsByID.iter() {
			let GroupHandle = format!("{}/{}", ProviderHandle, GroupID);

			Payloads.push(serde_json::json!({
				"groupHandle": GroupHandle,
				"groupId": GroupID,
				"label": GroupDto.Label,
				"scmHandle": *ProviderHandle,
				"scmId": SCMID,
			}));
		}

		std::ops::ControlFlow::Continue(())
	});

	for Payload in Payloads {
		if Emit("sky://scm/registerGroup", Payload) {
			Count += 1;
		}
	}

	Count
}

/// Emit `sky://terminal/create` for every active terminal.
///
/// Same ordering as [`ReplaySCMGroups`]: the map is read under the guard,
/// the guard is released, and only then is the event emitted.
fn ReplayTerminals<F>(
	Terminals:&BBTreeMap<u64, Arc<Mutex<TerminalStateDTO>>>,

	Emit:F,
) -> usize
where
	F: Fn(&str, Value) -> bool, {
	let mut Count:usize = 0;

	let mut Payloads:Vec<Value> = Vec::new();

	let _ = Terminals.scan::<u64, ()>(.., |TerminalID, Arc| {
		let (Name, PID) = {
			let State = Arc.lock();

			(State.Name.clone(), State.OSProcessIdentifier.unwrap_or(0))
		};

		Payloads.push(serde_json::json!({
			"id": *TerminalID,
			"name": Name,
			"pid": PID,
		}));

		std::ops::ControlFlow::Continue(())
	});

	for Payload in Payloads {
		if Emit("sky://terminal/create", Payload) {
			Count += 1;
		}
	}

	Count
}

#[cfg(test)]
mod Test {
	//! Verifies that `ReplaySCMGroups` and `ReplayTerminals` release their
	//! state-map guard before emitting; the suite refuses a replay that holds
	//! the guard across `emit`.
	use std::{collections::HashMap, sync::Arc, time::Duration};

	use bbtree::BBTreeMap;
	use parking_lot::Mutex;
	use serde_json::json;
	use Common::SourceControlManagement::DTO::Group;

	use super::{ReplaySCMGroups, ReplayTerminals};
	use crate::ApplicationState::DTO::TerminalStateDTO::TerminalStateDTO;

	/// A replay that holds a state guard across `emit` blocks forever, so the
	/// bound is what turns the hang into a failure instead of a stuck suite.
	const Bound:Duration = Duration::from_secs(2);

	type GroupsState = Arc<BBTreeMap<u64, HashMap<String, Group::Struct>>>;

	type TerminalsState = Arc<BBTreeMap<u64, Arc<Mutex<TerminalStateDTO>>>>;

	/// `sky://scm/registerGroup` reaches the SCM provider, which records the
	/// group in `SourceControlManagementGroups`. Tauri delivers the event to
	/// listeners on the emitting thread, so the listener below runs inside
	/// `emit`; if the replay still holds that guard, both wait forever.
	#[tokio::test]
	async fn replay_scm_groups_survives_a_listener_that_reenters_the_guard() {
		let Groups:GroupsState = Arc::new(BBTreeMap::new());

		let _ = Groups.insert(
			7,
			HashMap::from([(
				"changes".to_string(),
				Group::Struct {
					Identifier:"changes".to_string(),
					Label:"Changes".to_string(),
					ProviderHandle:7,
				},
			)]),
		);

		let IdentifierByHandle = HashMap::from([(7u64, "git".to_string())]);

		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		std::thread::spawn(move || {
			let ListenerGroups = Arc::clone(&Groups);

			let Count = ReplaySCMGroups(
				&Groups,
				&IdentifierByHandle,
				|_Event, _Payload| {
					let _ = ListenerGroups.contains_key(&7);

					true
				},
			);

			let _ = Sender.send(Count);
		});

		let Count = tokio::time::timeout(Bound, Receiver)
			.await
			.expect("replay held SourceControlManagementGroups across emit")
			.expect("replay thread panicked");

		assert_eq!(Count, 1);
	}

	/// The same shape for `ActiveTerminals`: `sky://terminal/create` reaches
	/// the terminal provider, which reads the terminal map.
	#[tokio::test]
	async fn replay_terminals_survives_a_listener_that_reenters_the_guard() {
		let Terminals:TerminalsState = Arc::new(BBTreeMap::new());

		let Dto = TerminalStateDTO::Create(
			1,
			"zsh".to_string(),
			&json!({}),
			"/bin/zsh".to_string(),
		)
		.expect("terminal DTO");

		let _ = Terminals.insert(1, Arc::new(Mutex::new(Dto)));

		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		std::thread::spawn(move || {
			let ListenerTerminals = Arc::clone(&Terminals);

			let Count = ReplayTerminals(&Terminals, |_Event, _Payload| {
				let _ = ListenerTerminals.contains_key(&1);

				true
			});

			let _ = Sender.send(Count);
		});

		let Count = tokio::time::timeout(Bound, Receiver)
			.await
			.expect("replay held ActiveTerminals across emit")
			.expect("replay thread panicked");

		assert_eq!(Count, 1);
	}
}
