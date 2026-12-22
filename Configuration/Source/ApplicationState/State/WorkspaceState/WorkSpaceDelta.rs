//! # LibraryMountain::ApplicationState::State::WorkspaceState::WorkSpaceDelta: workspace folder delta dispatch
//!
//! ## Contract
//!
//! - `DispatchDeltaWorkSpaceFolders(<Added>, <Removed>, <Workspace>) -> ()`
//!   (async): sends `$deltaWorkSpaceFolders` with `{added, removed, workspace}`
//!   to the `cocoon-main` sidecar; `workspace` is the full vanilla
//!   `IWorkspaceData` shape (`null` when no folder is open) so the vanilla
//!   extension host can call `ExtHostWorkspace.$acceptWorkspaceData`.
//! - `UpdateWorkSpaceFoldersAndNotify(<State>, <Folders>) -> ()`: replaces the
//!   folders through `SetWorkSpaceFoldersReturnDelta` and spawns the delta on
//!   the current tokio runtime.
//! - `UpdateWorkSpaceFoldersAndBroadcast(<ApplicationHandle>, <State>,
//!   <Folders>) -> ()`: as `...AndNotify`, and also emits
//!   `sky://workspaces/changed` with `{added, folders, removed}` and prepends
//!   the added folders to `RecentlyOpened.json`.
//! - `MUST` mutate the state before notifying: the delta comes from
//!   `SetWorkSpaceFoldersReturnDelta`, so a failed notification never rolls the
//!   mutation back.
//! - Refuses an empty delta: no notification, emit or write happens (mechanism:
//!   `match` on both lists empty).
//!
//! ## Limits
//!
//! - Notification, emit and file-write failures are logged and swallowed, not
//!   propagated.
//! - `RecentlyOpened.json` keeps at most 50 entries, deduped by URI.
//! - The update functions drop the delta when no tokio runtime is current; only
//!   `...AndNotify` logs that case.
//!
//! Cohesive mechanism: `UpdateWorkSpaceFoldersAndNotify` and
//! `UpdateWorkSpaceFoldersAndBroadcast` both spawn
//! `DispatchDeltaWorkSpaceFolders`, with `FolderToWire`, `WorkspaceWire` and
//! `PersistRecentlyOpened` as private helpers.

use Common::IPC::SkyEvent;

use serde_json::{Value, json};

use Vine::Client;

use crate::{
	ApplicationState::DTO::WorkSpaceFolderStateDTO::WorkSpaceFolderStateDTO,
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};

/// Serialisation shape matching the Cocoon-side Workspace shim. Mirrors the
/// camelCase DTO Sky already serialises for `workspaces:getFolders`, so the
/// Cocoon handler can pass the payload through to extension listeners without
/// renaming fields.
fn FolderToWire(Folder:&WorkSpaceFolderStateDTO) -> serde_json::Value {

	json!({
		"index": Folder.Index,
		"name": Folder.GetDisplayName(),
		"uri": Folder.URI.to_string(),
	})
}

/// Builds the full vanilla `IWorkspaceData` shape for the current workspace
/// state: `{ id, name, configuration, folders, isUntitled, transient }`.
/// Mirrors `InitializationData::ConstructExtensionHostInitializationData`
/// (same identifier hash and folder wire shape) so the extension host's
/// workspace object stays stable across folder deltas.
fn WorkspaceWire(
	State:&crate::ApplicationState::State::WorkspaceState::WorkspaceState::State,
) -> Value {

	let Folders = State.GetWorkSpaceFolders();

	if Folders.is_empty() {
		return Value::Null;
	}

	let ConfigurationPath = State.GetConfigurationPath();

	let HasConfiguration = ConfigurationPath.is_some();

	let Key = match ConfigurationPath.clone() {
		Some(Path) => Path.to_string_lossy().into_owned(),

		None => Folders
			.first()
			.map(|Folder| Folder.URI.to_string())
			.unwrap_or_else(|| "NO_WORKSPACE".to_string()),
	};

	// Same stable identifier as `ApplicationState::GetWorkSpaceIdentifier`:
	// the configuration path when present, else the first folder URI.
	let Identifier = {
		use std::hash::{Hash, Hasher};

		let mut Hasher = std::collections::hash_map::DefaultHasher::new();

		Key.hash(&mut Hasher);

		format!("{:016x}", Hasher.finish())
	};

	let FoldersWire:Vec<Value> = Folders.iter().map(FolderToWire).collect();

	json!({
		"configuration": ConfigurationPath.map(|Path| Path.to_string_lossy().into_owned()),
		"folders": FoldersWire,
		"id": Identifier,
		"isUntitled": !HasConfiguration,
		"name": Identifier,
		"transient": false,
	})
}

/// Dispatch `$deltaWorkSpaceFolders` to Cocoon. Returns immediately if both
/// arrays are empty - no point waking the sidecar for a no-op mutation.
/// Errors are logged and swallowed: the workspace state is already updated by
/// the caller, so a failed notification should not roll the mutation back. The
/// log tag `[LandFix:WsDelta]` keeps the event grep-able in dev logs and is
/// deliberately consistent with `[LandFix:WsNs]` on the Cocoon side.
pub async fn DispatchDeltaWorkSpaceFolders(
	Added:Vec<WorkSpaceFolderStateDTO>,

	Removed:Vec<WorkSpaceFolderStateDTO>,

	Workspace:Value,
) {

	match Added.is_empty() && Removed.is_empty() {
		true => return,

		false => {},
	}

	let AddedWire:Vec<serde_json::Value> =
		Added.iter().map(FolderToWire).collect();

	let RemovedWire:Vec<serde_json::Value> =
		Removed.iter().map(FolderToWire).collect();

	dev_log!(
		"workspaces",

		"[LandFix:WsDelta] $deltaWorkSpaceFolders +{} -{} (first added={})",

		AddedWire.len(),

		RemovedWire.len(),

		Added.first().map(|F| F.URI.as_str()).unwrap_or("<none>")
	);

	match Client::SendNotification::Fn(
		"cocoon-main".to_string(),

		"$deltaWorkSpaceFolders".to_string(),

		json!({
			"added": AddedWire,
			"removed": RemovedWire,
			"workspace": Workspace,
		}),
	)
	.await
	{
		Ok(()) => {},

		Err(Error) => {
			dev_log!(
				"workspaces",

				"warn: [LandFix:WsDelta] $deltaWorkSpaceFolders notification \
				 failed: {}",
				Error
			)
		},
	}
}

/// Convenience wrapper: update the state and fire the delta in one call.
/// Spawns the notification on the current tokio runtime so callers in sync
/// contexts (Tauri command handlers, boot-time seeding) don't have to build an
/// async scope just to reach Cocoon. If no runtime is available (very early
/// boot, unit tests), the notification is dropped - the state still mutates.
pub fn UpdateWorkSpaceFoldersAndNotify(
	State:&crate::ApplicationState::State::WorkspaceState::WorkspaceState::State,

	Folders:Vec<WorkSpaceFolderStateDTO>,
) {

	let (Added, Removed) = State.SetWorkSpaceFoldersReturnDelta(Folders);

	match Added.is_empty() && Removed.is_empty() {
		true => return,

		false => {},
	}

	let Workspace = WorkspaceWire(State);

	match tokio::runtime::Handle::try_current() {
		Ok(Handle) => {
			Handle.spawn(async move {
				DispatchDeltaWorkSpaceFolders(Added, Removed, Workspace)
					.await;
			});
		},

		Err(_) => {
			dev_log!(
				"workspaces",

				"warn: [LandFix:WsDelta] No tokio runtime available - delta \
				 dropped ({} added, {} removed)",
				Added.len(),

				Removed.len()
			)
		},
	}
}

/// Variant that additionally emits a `sky://workspaces/changed` Tauri event
/// so Wind/Sky can update their own caches (recent-folders list, sidebar
/// breadcrumb) without polling `workspaces:getFolders`. Preferred call site
/// whenever the caller already has an `AppHandle` in scope.
pub fn UpdateWorkSpaceFoldersAndBroadcast<R:tauri::Runtime>(
	ApplicationHandle:&tauri::AppHandle<R>,

	State:&crate::ApplicationState::State::WorkspaceState::WorkspaceState::State,

	Folders:Vec<WorkSpaceFolderStateDTO>,
) {

	// `tauri::Emitter` was previously imported here because the body
	// called `.emit(...)` directly. Now routed through `LogSkyEmit`
	// (which imports `Emitter` itself), so the local import would be
	// dead code - removed to keep the file warning-clean.
	let (Added, Removed) = State.SetWorkSpaceFoldersReturnDelta(Folders);

	match Added.is_empty() && Removed.is_empty() {
		true => return,

		false => {},
	}

	let AddedWire:Vec<serde_json::Value> =
		Added.iter().map(FolderToWire).collect();

	let RemovedWire:Vec<serde_json::Value> =
		Removed.iter().map(FolderToWire).collect();

	let Workspace = WorkspaceWire(State);

	let BroadcastPayload = serde_json::json!({
		"added": AddedWire.clone(),
		"folders": State
			.GetWorkSpaceFolders()
			.iter()
			.map(FolderToWire)
			.collect::<Vec<_>>(),
		"removed": RemovedWire.clone(),
	});

	match LogSkyEmit(
		ApplicationHandle,

		SkyEvent::Enum::WorkSpacesChanged.AsStr(),

		BroadcastPayload,
	) {
		Ok(()) => {},

		Err(Error) => {
			dev_log!(
				"workspaces",

				"warn: [LandFix:WsDelta] sky://workspaces/changed emit \
				 failed: {}",
				Error
			)
		},
	}

	// Persist the additions into the recently-opened list so the next boot's
	// File → Open Recent menu and the Welcome screen can surface them.
	// Mirrors VS Code's `ElectronMainWorkSpacesMainService` behaviour.
	PersistRecentlyOpened(&Added);

	match tokio::runtime::Handle::try_current() {
		Ok(Handle) => {
			Handle.spawn(async move {
				DispatchDeltaWorkSpaceFolders(Added, Removed, Workspace)
					.await;
			});
		},

		Err(_) => {},
	}
}

/// Append every folder in `Added` to
/// `~/.fiddee/workspaces/RecentlyOpened.json`, deduping by URI and capping at
/// 50 entries (the VS Code default). Swallows every error - a failed write
/// must not prevent the workspace change. The dotfile root is resolved
/// through the `FiddeeRoot` atom so a future rename touches a single file.
fn PersistRecentlyOpened(Added:&[WorkSpaceFolderStateDTO]) {

	match Added.is_empty() {
		true => return,

		false => {},
	}

	let Path = crate::IPC::WindServiceHandlers::Utilities::FiddeeRoot::Fn()
		.join("workspaces")
		.join("RecentlyOpened.json");

	let mut Current:serde_json::Map<String, serde_json::Value> = M!(std::fs::read_to_string(&Path)
		.ok()
		.and_then(|Contents| {
			serde_json::from_str::<serde_json::Value>(&Contents).ok()
		})
		.and_then(|V| V.as_object().cloned())
		|> Default);

	let mut Workspaces = M!(Current
		|> Key("workspaces")
		|> Listed
		|> Map(|A| A.clone())
		|> Default);

	for Folder in Added {
		let URI = Folder.URI.to_string();

		Workspaces
			.retain(|Entry| M!(Entry |> Key("uri") |> Texted |> Or("")) != URI);

		Workspaces.insert(
			0,

			serde_json::json!({
				"label": Folder.GetDisplayName(),
				"uri": URI,
			}),
		);
	}

	Workspaces.truncate(50);

	Current.insert("workspaces".into(), serde_json::Value::Array(Workspaces));

	match Current.contains_key("files") {
		true => {},

		false => {
			Current.insert("files".into(), serde_json::json!([]));
		},
	}

	match Path.parent() {
		Some(Parent) => {
			let _ = std::fs::create_dir_all(Parent);
		},

		None => {},
	}

	match serde_json::to_vec_pretty(&serde_json::Value::Object(Current)) {
		Ok(Serialised) => {
			let _ = std::fs::write(&Path, Serialised);
		},

		Err(_) => {},
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	use serde_json::json;

	/// No open folder sends a `null` workspace so the ext host drops its
	/// workspace object.
	#[test]
	fn WorkspaceWireIsNullWithoutFolders() {
		let State = crate::ApplicationState::State::WorkspaceState::WorkspaceState::State::default();

		assert_eq!(WorkspaceWire(&State), Value::Null);
	}

	/// With folders, `WorkspaceWire` emits the full `IWorkspaceData` shape and
	/// the same stable identifier hash as `ApplicationState`.
	#[test]
	fn WorkspaceWireCarriesFullWorkspaceShape() {
		let State = crate::ApplicationState::State::WorkspaceState::WorkspaceState::State::default();

		let Folder = WorkSpaceFolderStateDTO::New(
			url::Url::parse("file:///work/a").unwrap(),

			"a".to_string(),

			0,
		)
		.unwrap();

		State.SetWorkSpaceFolders(vec![Folder]);

		let Wire = WorkspaceWire(&State);

		assert_eq!(Wire["folders"][0]["index"], json!(0));

		assert_eq!(Wire["folders"][0]["name"], json!("a"));

		assert_eq!(Wire["folders"][0]["uri"], json!("file:///work/a"));

		assert_eq!(Wire["isUntitled"], json!(true));

		assert_eq!(Wire["transient"], json!(false));

		assert_eq!(Wire["configuration"], Value::Null);

		let Identifier = Wire["id"].as_str().unwrap();

		assert_eq!(Identifier.len(), 16);

		assert!(Identifier.chars().all(|Each| Each.is_ascii_hexdigit()));

		assert_eq!(Wire["name"], json!(Identifier));
	}
}
