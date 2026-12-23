//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch: Wind IPC routing table
//!
//! ## Contract
//!
//! - `mountain_ipc_invoke(ApplicationHandle, command, Arguments, CorrelationID)
//!   -> Result<Value, String>`: routes a Wind IPC `method` string to its
//!   subsystem handler, with tier gates forwarding families to Cocoon and fast
//!   paths for high-frequency event acks.
//! - `register_wind_ipc_handlers(ApplicationHandle) -> Result<(), String>`:
//!   logs registration and returns `Ok(())`; Tauri registers the command
//!   through `invoke_handler!`.
//! - `MUST` admit cancellable requests through `IPC::Cancellation` and submit
//!   the dispatch future to the Echo scheduler.
//! - Refuses a cancelled request with an error string, an unknown command with
//!   `"Unknown IPC command: ..."`, and a registered channel without a dispatch
//!   arm with `"IPC channel registered but unimplemented: ..."` (mechanism:
//!   `Result`, `match`); with `TierIPC` set to `Node` or `NodeDeferred`,
//!   unknown commands forward to Cocoon instead.
//! - `MUST` route the `cocoon:notify`/`cocoon:request` Node bridge,
//!   `extension:*` compatibility aliases, `nativeDialog:*`,
//!   `managedSettings:*`, `dialog:show*`/`showOpenDialog`/`showSaveDialog`
//!   aliases, `workspace:find`/`workspace:findFiles`, `product:*` and the
//!   `extensionGallery:*`/`extensionsGallery:*` gallery families to their
//!   handlers; result-bearing commands return structured values and intentional
//!   null acknowledgements stay typed `Discard::Ack`.
//! - `logger:setLogLevel(level)` applies the workbench `LogLevel` enum to the
//!   Rust `log` filter and also forwards the numeric level to the extension
//!   host as `ExtHostLoggerService$setLogLevel([level] | [level, resource])` so
//!   an extension's `LogOutputChannel.logLevel` / `onDidChangeLogLevel` track
//!   the workbench setting (compiled `mainThreadLogService.js` calls
//!   `ExtHostLogLevelServiceShape.$setLogLevel(logLevel, resource?)`). The
//!   workbench's `setLogLevel` channel call arrives as `[level]` or `[resource,
//!   level]`; both shapes are accepted and a resource-scoped level is forwarded
//!   with its resource. A failed Cocoon send is ignored; the local filter still
//!   applies. The high-frequency short-circuit block also forwards
//!   `Logger_Set_Level` (after applying the same local filter), so every level
//!   change reaches the extension host whether or not it is handled on the fast
//!   path.
//! - `url:registerExternalUriOpener` accepts positional `[opener_id, schemes,
//!   extension_id, options?, label?]` or an object `{ id, schemes, extensionId,
//!   options?, label? }` and writes the unified multi-opener registry
//!   `Feature.MainThread.Services.UriOpeners` (keyed by opener id, `kind:
//!   "externalUriOpener"`, normalized `schemes`, `options`, `priority`, `state:
//!   "Registered"`) while mirroring one legacy scheme row into
//!   `Feature.ExternalURIOpeners`. The ext-host RPC arm
//!   `MainThreadServices::registerUriOpener` writes the same unified entry;
//!   `NativeHost/OpenExternal` evaluates `ExtHostUriOpeners$canOpenUri` over
//!   those candidates before opening.
//! - `sky:editor:tabsChanged` normalizes Sky's tab snapshot and diffs it
//!   against `Feature.MainThread.Editors`: tab changes emit
//!   `$acceptTabOperation` (open/close/update/move per tab, driving ext-host
//!   `onDidChangeTabs`), group-level changes emit `$acceptTabGroupUpdate` for
//!   the changed group only (driving precise `onDidChangeTabGroups`), and a
//!   group-set or order change (or the first snapshot) emits the full
//!   `$acceptTabsChanged` resync. Stable Sky tab ids are kept in the mirror and
//!   reused by `closeTab`/`moveTab`. Every tab carries Sky's `input` descriptor
//!   (`AnyInputDto`: text, text diff, text merge, notebook, notebook diff,
//!   custom editor, webview, terminal, interactive, chat or multi-diff, and
//!   `kind: 0` only when the workbench input type is unknown); `TabSnapshot`
//!   preserves it in the mirror and every `tabDto` (full resync and
//!   open/close/update/move operations) forwards it so Cocoon maps it to the
//!   matching `TabInputKind`. Extension-initiated `closeTab`/`closeGroup`
//!   (`MainThreadEditors`) remove the mirrored tabs and emit
//!   `sky://editor/tab-close` / `sky://editor/tab-group-close` so Sky closes
//!   the live workbench tabs/groups; the next snapshot agrees with the mirror
//!   on success (no duplicate `$acceptTabOperation` close) or re-opens the
//!   tab/group when the workbench vetoed the close.
//!
//! ## Limits
//!
//! - High-frequency commands skip invoke logging and OTLP spans.
//! - Tier baselines are fixed at compile time; only `ResolveRouteTier`'s
//!   process environment overrides flip routing at runtime.
//! - Cocoon failures during deferred forwarding answer `null` rather than an
//!   error.
//!
//! Cohesive mechanism: the tier consts, RouteTier, RouteTiers,
//! ResolveRouteTier, TierRoutesToNode, forward_to_cocoon!, call!,
//! ContentChangedIsDirty, ParseModelChanges, ParseModelChangeBatches,
//! ToZeroBasedModelChanges, NormalizeSkyTabGroups, ApplySkyTabSnapshot,
//! mountain_ipc_invoke and
//! register_wind_ipc_handlers are one dispatch mechanism sharing the routing
//! table and scheduler.
//! Test harness: the Test module proves ContentChangedIsDirty reports stored
//! dirty state and delta parsing converts 1-based ranges to 0-based; test
//! names stay identities.

// Imports for the dispatch arms and helpers; local `use` bindings are scoped
// to this file.

use std::{collections::HashMap, path::PathBuf, sync::Arc};

use Common::{
	Command::{Executor, Executor::Trait as _},
	Configuration::{
		DTO::{Overrides, Target},
		Inspector::Trait as _,
		Provider::Trait as _,
	},
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	ExtensionManagement,
	ExtensionManagement::Trait as _,
	FileSystem::{Reader, Writer},
	IPC::SkyEvent,
	LanguageFeature::{DTO::Position, Registry::Trait as _},
	Storage::Provider::Trait as _,
};
use Sky::Fn as SkyReplayEvents;
use TreeView::Fn as TreeGetChildren;
use Update::{
	ApplySpecificUpdate::Fn as UpdateApplySpecificUpdate,
	ApplyUpdate::Fn as UpdateApplyUpdate,
	CheckForUpdates::Fn as UpdateCheckForUpdates,
	DownloadUpdate::Fn as UpdateDownloadUpdate,
	GetInitialState::Fn as UpdateGetInitialState,
	IsLatestVersion::Fn as UpdateIsLatestVersion,
	QuitAndInstall::Fn as UpdateQuitAndInstall,
};
use Commands::{Execute::Fn as CommandsExecute, GetAll::Fn as CommandsGetAll};
use Encryption::{Decrypt::Fn as Decrypt, Encrypt::Fn as Encrypt};
use Extensions::{
	ExtensionsGet::Fn as ExtensionsGet,
	ExtensionsGetAll::Fn as ExtensionsGetAll,
	ExtensionsGetInstalled::Fn as ExtensionsGetInstalled,
	ExtensionsIsActive::Fn as ExtensionsIsActive,
};
use FileSystem::{
	Managed::{
		FileCopy::Fn as FileCopy,
		FileDelete::Fn as FileDelete,
		FileExists::Fn as FileExists,
		FileMkdir::Fn as FileMkdir,
		FileMove::Fn as FileMove,
		FileRead::Fn as FileRead,
		FileReadBinary::Fn as FileReadBinary,
		FileReaddir::Fn as FileReaddir,
		FileStat::Fn as FileStat,
		FileWrite::Fn as FileWrite,
		FileWriteBinary::Fn as FileWriteBinary,
	},
	Native::{
		FileCloneNative::Fn as FileCloneNative,
		FileCloseFd::Fn as FileCloseFd,
		FileDeleteNative::Fn as FileDeleteNative,
		FileExistsNative::Fn as FileExistsNative,
		FileMkdirNative::Fn as FileMkdirNative,
		FileOpenFd::Fn as FileOpenFd,
		FileReadFd::Fn as FileReadFd,
		FileReadNative::Fn as FileReadNative,
		FileReaddirNative::Fn as FileReaddirNative,
		FileRealpath::Fn as FileRealpath,
		FileRenameAtomic::Fn as FileRenameAtomic,
		FileRenameNative::Fn as FileRenameNative,
		FileStatNative::Fn as FileStatNative,
		FileUnwatch::Fn as FileUnwatch,
		FileWatch::Fn as FileWatch,
		FileWriteFd::Fn as FileWriteFd,
		FileWriteNative::Fn as FileWriteNative,
	},
};
use NativeHost::{
	ClipboardHas::Fn as NativeHasClipboard,
	ClipboardReadBuffer::Fn as NativeReadClipboardBuffer,
	ClipboardReadFindText::Fn as NativeReadClipboardFindText,
	ClipboardReadImage::Fn as NativeReadImage,
	ClipboardReadText::Fn as NativeReadClipboardText,
	ClipboardTriggerPaste::Fn as NativeTriggerPaste,
	ClipboardWriteBuffer::Fn as NativeWriteClipboardBuffer,
	ClipboardWriteFindText::Fn as NativeWriteClipboardFindText,
	ClipboardWriteText::Fn as NativeWriteClipboardText,
	Exit::Fn as Exit,
	FindFreePort::Fn as NativeFindFreePort,
	GetColorScheme::Fn as NativeGetColorScheme,
	GetEnvironmentPaths::Fn as NativeGetEnvironmentPaths,
	InstallShellCommand::Fn as InstallShellCommand,
	IsRunningUnderARM64Translation::Fn as NativeIsRunningUnderARM64Translation,
	KillProcess::Fn as KillProcess,
	MoveItemToTrash::Fn as NativeMoveItemToTrash,
	OSProperties::Fn as NativeOSProperties,
	OSStatistics::Fn as NativeOSStatistics,
	OpenDevTools::Fn as OpenDevTools,
	OpenExternal::Fn as OpenExternal,
	PickFolder::Fn as NativePickFolder,
	Quit::Fn as Quit,
	Relaunch::Fn as Relaunch,
	Reload::Fn as Reload,
	ShowItemInFolder::Fn as ShowItemInFolder,
	ShowMessageBox::Fn as NativeShowMessageBox,
	ShowOpenDialog::Fn as NativeShowOpenDialog,
	ShowSaveDialog::Fn as NativeShowSaveDialog,
	ShowSaveDialogUI::Fn as UserInterfaceShowSaveDialog,
	ToggleDevTools::Fn as ToggleDevTools,
	UninstallShellCommand::Fn as UninstallShellCommand,
};
use Search::{
	FindFiles::Fn as SearchFindFiles,
	FindInFiles::Fn as SearchFindInFiles,
};
use UI::{
	DecorationsClear::Fn as DecorationsClear,
	DecorationsGet::Fn as DecorationsGet,
	DecorationsGetMany::Fn as DecorationsGetMany,
	DecorationsSet::Fn as DecorationsSet,
	KeybindingAdd::Fn as KeybindingAdd,
	KeybindingEvaluateWhen::Fn as KeybindingEvaluateWhen,
	KeybindingGetAll::Fn as KeybindingGetAll,
	KeybindingLookup::Fn as KeybindingLookup,
	KeybindingRemove::Fn as KeybindingRemove,
	KeybindingResolve::Fn as KeybindingResolve,
	ProgressBegin::Fn as ProgressBegin,
	ProgressEnd::Fn as ProgressEnd,
	ProgressReport::Fn as ProgressReport,
	QuickInputShowInputBox::Fn as QuickInputShowInputBox,
	QuickInputShowQuickPick::Fn as QuickInputShowQuickPick,
	ThemesGetActive::Fn as ThemesGetActive,
	ThemesList::Fn as ThemesList,
	ThemesSet::Fn as ThemesSet,
	WorkingCopyGetAllDirty::Fn as WorkingCopyGetAllDirty,
	WorkingCopyGetDirtyCount::Fn as WorkingCopyGetDirtyCount,
	WorkingCopyIsDirty::Fn as WorkingCopyIsDirty,
	WorkingCopySetDirty::Fn as WorkingCopySetDirty,
};
use Utilities::{
	ApplicationRoot::{
		Get::Fn as get_static_application_root,
		Set::Fn as set_static_application_root,
	},
	ChannelPriority::Fn as ResolveChannelPriority,
	FiddeeRoot::Fn as FiddeeRoot,
	JSONValueHelpers::{
		ArgBool,
		ArgBoolTrue,
		ArgF64,
		ArgI64,
		ArgStr,
		ArgString,
		ArgStringOr,
		ArgU64,
		ArgU64Or,
		ArgVal,
		Fn as v_str,
		ReqString,
	},
	MetadataEncoding::Fn as metadata_to_istat,
	PathExtraction::{Fn as extract_path_from_arg, PercentDecode},
	RecentlyOpened::{
		Mutate::Fn as MutateRecentlyOpened,
		Path::Fn as RecentlyOpenedPath,
		Read::Fn as ReadRecentlyOpened,
	},
	UserdataDir::{
		Ensure::Fn as ensure_userdata_dirs,
		Get::Fn as get_userdata_base_dir,
		Set::Fn as set_userdata_base_dir,
	},
};
use Echo::Task::Priority::Enum as EchoPriority;
use Store::Discard::{self, Reason};
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager};

use super::{
	Configuration::EnvironmentGet::Fn as EnvironmentGet,
	Keybinding::route as KeybindingRoute,
	Model::ModelUpdateContent::{
		ContentDeltaEventData,
		ContentReplacedEventData,
	},
	Storage::{
		StorageDelete::Fn as StorageDelete,
		StorageGet::Fn as StorageGet,
		StorageGetItems::Fn as StorageGetItems,
		StorageIsUsed::Fn as StorageIsUsed,
		StorageKeys::Fn as StorageKeys,
		StorageSet::Fn as StorageSet,
		StorageUpdateItems::Fn as StorageUpdateItems,
	},
	Themes::route as ThemesRoute,
	*,
};
use crate::{
	ApplicationState::{
		DTO::WorkSpaceFolderStateDTO::WorkSpaceFolderStateDTO,
		State::{
			ApplicationState::ApplicationState,
			WorkspaceState::WorkSpaceDelta::UpdateWorkSpaceFoldersAndBroadcast,
		},
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Dirty state to report to Cocoon for a Sky content push.
///
/// The stored document is the only record Mountain keeps of "differs from
/// disk", so the event carries that flag. A URI Mountain does not track is
/// not known to be dirty - claiming otherwise is a literal, not state.
fn ContentChangedIsDirty(
	Document:Option<
		&crate::ApplicationState::DTO::DocumentStateDTO::DocumentStateDTO,
	>,
) -> bool {
	Document.map(|D| D.IsDirty).unwrap_or(false)
}

/// Parses one `changes` array from a Sky model-change payload into the 1-based
/// wire change shape, or `None` when any entry is malformed.
///
/// Malformed entries reject the whole batch so the caller falls back to full
/// text instead of applying a partial edit to the wrong coordinates.
fn ParseModelChanges(Raw:&Value) -> Option<Vec<Value>> {
	let Array = Raw.as_array()?;

	let mut Changes = Vec::with_capacity(Array.len());

	for Entry in Array {
		let Range = Entry.get("range")?;

		let StartLine = Range.get("startLineNumber")?.as_i64()?;

		let StartColumn = Range.get("startColumn")?.as_i64()?;

		let EndLine = Range.get("endLineNumber")?.as_i64()?;

		let EndColumn = Range.get("endColumn")?.as_i64()?;

		// Monaco ranges are 1-based; anything else cannot be translated
		// safely, so let the caller fall back to full text.
		if StartLine < 1 || StartColumn < 1 || EndLine < 1 || EndColumn < 1 {
			return None;
		}

		if StartLine > EndLine
			|| (StartLine == EndLine && StartColumn > EndColumn)
		{
			return None;
		}

		Changes.push(json!({
			"range": {
				"endColumn": EndColumn,
				"endLineNumber": EndLine,
				"startColumn": StartColumn,
				"startLineNumber": StartLine,
			},
			"rangeLength": Entry
				.get("rangeLength")
				.and_then(Value::as_i64)
				.unwrap_or(0),
			"rangeOffset": Entry
				.get("rangeOffset")
				.and_then(Value::as_i64)
				.unwrap_or(0),
			"text": Entry.get("text").and_then(Value::as_str).unwrap_or(""),
		}));
	}

	Some(Changes)
}

/// Extracts ordered `(version, 1-based changes)` batches from a Sky payload.
///
/// Accepts either `{ changes }` (single batch, using the payload version) or
/// `{ batches: [{ changes, version }] }`. Returns `None` when the payload has
/// no usable delta, which makes the caller use the full-text path.
fn ParseModelChangeBatches(
	Payload:&Value,

	Version:i64,
) -> Option<Vec<(i64, Vec<Value>)>> {
	if let Some(Batches) = Payload.get("batches").and_then(Value::as_array) {
		let mut Parsed = Vec::new();

		for Batch in Batches {
			let Changes = ParseModelChanges(Batch.get("changes")?)?;

			if Changes.is_empty() {
				continue;
			}

			Parsed.push((
				Batch.get("version").and_then(Value::as_i64).unwrap_or(Version),
				Changes,
			));
		}

		return match Parsed.is_empty() {
			true => None,

			false => Some(Parsed),
		};
	}

	let Changes = ParseModelChanges(Payload.get("changes")?)?;

	match Changes.is_empty() {
		true => None,

		false => Some(vec![(Version, Changes)]),
	}
}

/// Converts 1-based Monaco changes into the 0-based shape
/// `DocumentStateDTO::ApplyChanges` expects.
fn ToZeroBasedModelChanges(Changes:&[Value]) -> Value {
	Value::Array(
		Changes
			.iter()
			.filter_map(|Change| {
				let Range = Change.get("range")?;

				let StartLine =
					Range.get("startLineNumber")?.as_i64()?.saturating_sub(1);

				let StartColumn =
					Range.get("startColumn")?.as_i64()?.saturating_sub(1);

				let EndLine =
					Range.get("endLineNumber")?.as_i64()?.saturating_sub(1);

				Some(json!({
					"range": {
						"endColumn": Range.get("endColumn")?.as_i64()?.saturating_sub(1),
						"endLineNumber": EndLine,
						"startColumn": StartColumn,
						"startLineNumber": StartLine,
					},
					"text": Change
						.get("text")
						.and_then(Value::as_str)
						.unwrap_or(""),
				}))
			})
			.collect(),
	)
}

/// One tab in the mirrored tab model: the stable ext-host tab id plus the
/// fields carried by vanilla `ITabDto`.
#[derive(Clone)]
struct TabSnapshot {
	Id:String,

	Label:String,

	Uri:String,

	IsActive:bool,

	IsDirty:bool,

	IsPinned:bool,

	IsPreview:bool,

	/// Vanilla `AnyInputDto` (`kind` + per-kind URI/viewType fields) as sent
	/// by Sky. Absent for legacy snapshots; Cocoon then infers a text input
	/// from `uri` (or `UnknownInput` when there is none).
	Input:Option<Value>,
}

/// Reads a JSON id (string or number) into its string form.
fn TabIdText(Value:&Value) -> String {
	match Value {
		Value::String(Text) => Text.clone(),

		Value::Number(Number) => Number.to_string(),

		_ => String::new(),
	}
}

/// Reads one tab from either the normalized snapshot shape (`isActive`, ...)
/// or the legacy `State.Tabs` shape (`active`, ...).
fn TabSnapshotOf(Tab:&Value) -> TabSnapshot {
	let Flag = |New:&str, Old:&str| {
		Tab.get(New)
			.or_else(|| Tab.get(Old))
			.and_then(Value::as_bool)
			.unwrap_or(false)
	};

	TabSnapshot {
		Id:Tab.get("id").and_then(Value::as_str).unwrap_or("").to_string(),

		Label:Tab
			.get("label")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string(),

		Uri:Tab.get("uri").and_then(Value::as_str).unwrap_or("").to_string(),

		IsActive:Flag("isActive", "active"),

		IsDirty:Flag("isDirty", "dirty"),

		IsPinned:Flag("isPinned", "pinned"),

		IsPreview:Flag("isPreview", "preview"),

		Input:Tab.get("input").filter(|Input| !Input.is_null()).cloned(),
	}
}

/// Vanilla `ITabDto` wire shape. `input` is forwarded verbatim when present;
/// legacy snapshots without one keep `uri` so Cocoon can infer a text input.
fn TabSnapshotDto(Tab:&TabSnapshot) -> Value {
	let mut Dto = json!({
		"id": Tab.Id,
		"isActive": Tab.IsActive,
		"isDirty": Tab.IsDirty,
		"isPinned": Tab.IsPinned,
		"isPreview": Tab.IsPreview,
		"label": Tab.Label,
		"uri": Tab.Uri,
	});

	if let Some(Input) = &Tab.Input {
		Dto["input"] = Input.clone();
	}

	Dto
}

/// Normalizes Sky's tab snapshot into vanilla-shaped groups: `{ groupId,
/// isActive, viewColumn (0-based), index, tabs: [{ id, label, uri, isActive,
/// isDirty, isPinned, isPreview, input? }] }`; `input` is preserved verbatim
/// when Sky sends it.
///
/// Sky sends `viewColumn` 1-based (`group.index + 1`); an absent value falls
/// back to the group position. Tab ids supplied by Sky are preserved; a
/// deterministic fallback id is minted for legacy snapshots without one, and
/// duplicate ids within a group get an index suffix so operations stay
/// unambiguous.
fn NormalizeSkyTabGroups(Payload:&Value) -> Vec<Value> {
	let Groups = Payload
		.get("groups")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let mut Normalized:Vec<Value> = Vec::with_capacity(Groups.len());

	let mut ActiveGroupSeen = false;

	for (GroupIndex, Group) in Groups.iter().enumerate() {
		let RawID = Group.get("id").map(TabIdText).unwrap_or_default();

		let GroupID = match RawID.is_empty() {
			true => format!("group-{}", GroupIndex),

			false => RawID,
		};

		let mut IsActive =
			Group.get("isActive").and_then(Value::as_bool).unwrap_or(false);

		if IsActive {
			match ActiveGroupSeen {
				true => IsActive = false,

				false => ActiveGroupSeen = true,
			}
		}

		let ViewColumn = match Group.get("viewColumn").and_then(Value::as_i64) {
			Some(Column) => Column.saturating_sub(1).max(0),

			None => GroupIndex as i64,
		};

		let RawTabs = Group
			.get("tabs")
			.and_then(Value::as_array)
			.cloned()
			.unwrap_or_default();

		let mut Used:Vec<String> = Vec::new();

		let mut Tabs:Vec<Value> = Vec::with_capacity(RawTabs.len());

		for (TabIndex, Tab) in RawTabs.iter().enumerate() {
			let Explicit = Tab.get("id").map(TabIdText).unwrap_or_default();

			let Uri = Tab.get("uri").and_then(Value::as_str).unwrap_or("");

			let Label = Tab.get("label").and_then(Value::as_str).unwrap_or("");

			let EditorID =
				Tab.get("editorId").and_then(Value::as_str).unwrap_or("");

			let TypeID =
				Tab.get("typeId").and_then(Value::as_str).unwrap_or("");

			let Base = match (EditorID.is_empty(), Uri.is_empty()) {
				(false, false) => {
					format!("{}~{}-{}-{}", GroupID, EditorID, TypeID, Uri)
				},

				(false, true) => {
					format!("{}~{}-{}-{}", GroupID, EditorID, TypeID, Label)
				},

				(true, false) => format!("{}~{}", GroupID, Uri),

				(true, true) => format!("{}~{}", GroupID, Label),
			};

			let mut ID = match Explicit.is_empty() {
				true => Base.clone(),

				false => Explicit,
			};

			let mut Suffix = TabIndex;

			while Used.iter().any(|Each| Each == &ID) {
				Suffix += 1;

				ID = format!("{}~{}", Base, Suffix);
			}

			Used.push(ID.clone());

			let Snapshot = TabSnapshotOf(Tab);

			let mut NormalizedTab = json!({
				"id": ID,
				"isActive": Snapshot.IsActive,
				"isDirty": Snapshot.IsDirty,
				"isPinned": Snapshot.IsPinned,
				"isPreview": Snapshot.IsPreview,
				"label": Snapshot.Label,
				"uri": Snapshot.Uri,
			});

			if let Some(Input) = &Snapshot.Input {
				NormalizedTab["input"] = Input.clone();
			}

			Tabs.push(NormalizedTab);
		}

		let mut TabActiveSeen = false;

		for Tab in Tabs.iter_mut() {
			let Active =
				Tab.get("isActive").and_then(Value::as_bool).unwrap_or(false);

			if !Active {
				continue;
			}

			match TabActiveSeen {
				true => {
					Tab["isActive"] = json!(false);
				},

				false => TabActiveSeen = true,
			}
		}

		Normalized.push(json!({
			"groupId": GroupID,
			"index": GroupIndex,
			"isActive": IsActive,
			"tabs": Tabs,
			"viewColumn": ViewColumn,
		}));
	}

	if !Normalized.is_empty() && !ActiveGroupSeen {
		Normalized[0]["isActive"] = json!(true);
	}

	Normalized
}

/// Vanilla `IEditorTabGroupDto` wire shape.
fn TabGroupSnapshotDto(
	GroupID:&str,

	IsActive:bool,

	ViewColumn:i64,

	Tabs:&[TabSnapshot],
) -> Value {
	json!({
		"groupId": GroupID,
		"isActive": IsActive,
		"tabs": Tabs.iter().map(TabSnapshotDto).collect::<Vec<Value>>(),
		"viewColumn": ViewColumn,
	})
}

/// Mirrors one tab into `State.Tabs` (the legacy `active`/`dirty`/`pinned`
/// keys plus `preview`, the stable id and the resolved `input` descriptor
/// when Sky sent one).
fn TabStateEntry(Tab:&TabSnapshot, GroupID:&str, Index:usize) -> Value {
	let mut Entry = json!({
		"active": Tab.IsActive,
		"dirty": Tab.IsDirty,
		"groupId": GroupID,
		"id": Tab.Id,
		"index": Index,
		"label": Tab.Label,
		"pinned": Tab.IsPinned,
		"preview": Tab.IsPreview,
		"uri": Tab.Uri,
	});

	if let Some(Input) = &Tab.Input {
		Entry["input"] = Input.clone();
	}

	Entry
}

/// Diffs normalized `Groups` against the mirrored tab state, writes the new
/// mirror into `State`, and returns the ordered Cocoon notifications.
///
/// State machine: `TabOpened` (Sky snapshot entry) -> `InputResolved` (the
/// per-tab `input` descriptor is preserved on `TabSnapshot`, or omitted for a
/// legacy snapshot so Cocoon infers text/unknown) -> `Notified`
/// (`$acceptTabOperation` with `TAB_OPEN` / `TAB_UPDATE` / `TAB_MOVE` /
/// `TAB_CLOSE`, and `$acceptTabGroupUpdate` for the changed group only).
/// Active/moved/closed states reuse the resolved input; `TAB_UPDATE` is also
/// emitted when only `input` changed. Invariants:
/// - every tab id is the stable Sky id (or deterministic fallback) and is
///   reused across moves and updates;
/// - close/move/update operations always address a tab that exists in the
///   simulated model at the emitted index, and opens insert at a valid index;
/// - group operations address an existing group and are emitted only for the
///   group whose `isActive` or `viewColumn` changed, so ext-host
///   `onDidChangeTabGroups` reports the changed group only;
/// - a full `$acceptTabsChanged` resync is emitted only when the group set or
///   order changes (or on the first snapshot), matching vanilla's
///   rebuild-on-group-structure model.
fn ApplySkyTabSnapshot(
	State:&crate::ApplicationState::State::FeatureState::MainThreadFeatures::EditorState,

	Groups:&[Value],
) -> Vec<(String, Value)> {
	let mut Notifications:Vec<(String, Value)> = Vec::new();

	let mut OldGroups:Vec<Value> = State.Groups.Values();

	OldGroups.sort_by_key(|Group| {
		Group.get("index").and_then(Value::as_i64).unwrap_or(i64::MAX)
	});

	let OldGroupIDs:Vec<String> = OldGroups
		.iter()
		.map(|Group| {
			Group.get("id").and_then(Value::as_str).unwrap_or("").to_string()
		})
		.collect();

	let NewGroupIDs:Vec<String> = Groups
		.iter()
		.map(|Group| {
			Group
				.get("groupId")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string()
		})
		.collect();

	let Structural = OldGroupIDs != NewGroupIDs || OldGroupIDs.is_empty();

	if Structural {
		// Group added / removed / reordered (or first sync): vanilla rebuilds
		// the whole model, so send one `$acceptEditorTabModel` resync.
		for Key in State.Tabs.Keys() {
			State.Tabs.Remove(&Key);
		}

		for Key in State.Groups.Keys() {
			State.Groups.Remove(&Key);
		}

		let mut DtoGroups:Vec<Value> = Vec::with_capacity(Groups.len());

		for (GroupPos, Group) in Groups.iter().enumerate() {
			let GroupID = Group
				.get("groupId")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			let IsActive =
				Group.get("isActive").and_then(Value::as_bool).unwrap_or(false);

			let ViewColumn = Group
				.get("viewColumn")
				.and_then(Value::as_i64)
				.unwrap_or(GroupPos as i64);

			let Tabs:Vec<TabSnapshot> = Group
				.get("tabs")
				.and_then(Value::as_array)
				.cloned()
				.unwrap_or_default()
				.iter()
				.map(TabSnapshotOf)
				.collect();

			DtoGroups.push(TabGroupSnapshotDto(
				&GroupID, IsActive, ViewColumn, &Tabs,
			));

			let ActiveTab = Tabs
				.iter()
				.find(|Tab| Tab.IsActive)
				.map(
					|Tab| json!({ "id": Tab.Id, "label": Tab.Label, "uri": Tab.Uri }),
				)
				.unwrap_or(Value::Null);

			let TabRefs:Vec<Value> = Tabs
				.iter()
				.map(
					|Tab| json!({ "id": Tab.Id, "label": Tab.Label, "uri": Tab.Uri }),
				)
				.collect();

			State.Groups.Insert(
				GroupID.clone(),
				json!({
					"active": IsActive,
					"activeTab": ActiveTab,
					"id": GroupID,
					"index": GroupPos,
					"isActive": IsActive,
					"tabs": TabRefs,
					"viewColumn": ViewColumn + 1,
				}),
			);

			for (TabIndex, Tab) in Tabs.iter().enumerate() {
				State.Tabs.Insert(
					Tab.Id.clone(),
					TabStateEntry(Tab, &GroupID, TabIndex),
				);
			}
		}

		Notifications.push((
			"$acceptTabsChanged".to_string(),
			json!({ "groups": DtoGroups }),
		));

		return Notifications;
	}

	// Same group set and order: emit granular per-tab and per-group updates.
	for (GroupPos, Group) in Groups.iter().enumerate() {
		let GroupID = Group
			.get("groupId")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string();

		let NewIsActive =
			Group.get("isActive").and_then(Value::as_bool).unwrap_or(false);

		let NewViewColumn = Group
			.get("viewColumn")
			.and_then(Value::as_i64)
			.unwrap_or(GroupPos as i64);

		let OldGroup = &OldGroups[GroupPos];

		let OldIsActive = OldGroup
			.get("isActive")
			.or_else(|| OldGroup.get("active"))
			.and_then(Value::as_bool)
			.unwrap_or(false);

		let OldViewColumn = OldGroup
			.get("viewColumn")
			.and_then(Value::as_i64)
			.map(|Column| Column.saturating_sub(1).max(0))
			.unwrap_or(GroupPos as i64);

		let mut OldTabValues:Vec<Value> = State
			.Tabs
			.Values()
			.into_iter()
			.filter(|Tab| {
				Tab.get("groupId").and_then(Value::as_str)
					== Some(GroupID.as_str())
			})
			.collect();

		OldTabValues.sort_by_key(|Tab| {
			Tab.get("index").and_then(Value::as_i64).unwrap_or(i64::MAX)
		});

		let OldTabs:Vec<TabSnapshot> =
			OldTabValues.iter().map(TabSnapshotOf).collect();

		let NewTabs:Vec<TabSnapshot> = Group
			.get("tabs")
			.and_then(Value::as_array)
			.cloned()
			.unwrap_or_default()
			.iter()
			.map(TabSnapshotOf)
			.collect();

		let mut Current:Vec<String> =
			OldTabs.iter().map(|Tab| Tab.Id.clone()).collect();

		// 1. Closes, descending old index so every operation index stays valid.
		for Index in (0..OldTabs.len()).rev() {
			let Tab = &OldTabs[Index];

			if NewTabs.iter().any(|NewTab| NewTab.Id == Tab.Id) {
				continue;
			}

			Notifications.push((
				"$acceptTabOperation".to_string(),
				json!({
					"groupId": GroupID,
					"index": Index,
					"kind": 1,
					"tabDto": TabSnapshotDto(Tab),
				}),
			));

			Current.remove(Index);
		}

		// 2. Moves of surviving tabs into their new relative order.
		let Survivors:Vec<String> = NewTabs
			.iter()
			.filter(|NewTab| {
				OldTabs.iter().any(|OldTab| OldTab.Id == NewTab.Id)
			})
			.map(|Tab| Tab.Id.clone())
			.collect();

		for (TargetIndex, TabID) in Survivors.iter().enumerate() {
			let CurrentIndex = Current
				.iter()
				.position(|Each| Each == TabID)
				.unwrap_or(TargetIndex);

			if CurrentIndex == TargetIndex {
				continue;
			}

			let Tab = NewTabs
				.iter()
				.find(|Tab| &Tab.Id == TabID)
				.or_else(|| OldTabs.iter().find(|Tab| &Tab.Id == TabID));

			let Some(Tab) = Tab else {
				continue;
			};

			Notifications.push((
				"$acceptTabOperation".to_string(),
				json!({
					"groupId": GroupID,
					"index": TargetIndex,
					"kind": 3,
					"oldIndex": CurrentIndex,
					"tabDto": TabSnapshotDto(Tab),
				}),
			));

			let Moved = Current.remove(CurrentIndex);

			Current.insert(TargetIndex.min(Current.len()), Moved);
		}

		// 3. Opens at their final indices.
		for (TargetIndex, Tab) in NewTabs.iter().enumerate() {
			if OldTabs.iter().any(|OldTab| OldTab.Id == Tab.Id) {
				continue;
			}

			Notifications.push((
				"$acceptTabOperation".to_string(),
				json!({
					"groupId": GroupID,
					"index": TargetIndex,
					"kind": 0,
					"tabDto": TabSnapshotDto(Tab),
				}),
			));

			if TargetIndex <= Current.len() {
				Current.insert(TargetIndex, Tab.Id.clone());
			} else {
				Current.push(Tab.Id.clone());
			}
		}

		// 4. Field / active updates for tabs present before and after.
		let AnyNewActive = NewTabs.iter().any(|Tab| Tab.IsActive);

		for Tab in NewTabs.iter() {
			let Some(Old) = OldTabs.iter().find(|OldTab| OldTab.Id == Tab.Id)
			else {
				continue;
			};

			let BecameActive = Tab.IsActive && !Old.IsActive;

			let ClearedActive = Old.IsActive && !Tab.IsActive && !AnyNewActive;

			let FieldsChanged = Tab.Label != Old.Label
				|| Tab.Uri != Old.Uri
				|| Tab.Input != Old.Input
				|| Tab.IsDirty != Old.IsDirty
				|| Tab.IsPinned != Old.IsPinned
				|| Tab.IsPreview != Old.IsPreview;

			if !(BecameActive || ClearedActive || FieldsChanged) {
				continue;
			}

			let FinalIndex =
				Current.iter().position(|Each| Each == &Tab.Id).unwrap_or(0);

			Notifications.push((
				"$acceptTabOperation".to_string(),
				json!({
					"groupId": GroupID,
					"index": FinalIndex,
					"kind": 2,
					"tabDto": TabSnapshotDto(Tab),
				}),
			));
		}

		// 5. Precise group-level update: only the group whose active flag or
		// view column changed receives `$acceptTabGroupUpdate`, so ext-host
		// `onDidChangeTabGroups` reports just that group.
		let BecameActive = NewIsActive && !OldIsActive;

		let ViewChanged = NewViewColumn != OldViewColumn;

		if BecameActive || ViewChanged {
			Notifications.push((
				"$acceptTabGroupUpdate".to_string(),
				TabGroupSnapshotDto(
					&GroupID,
					NewIsActive,
					NewViewColumn,
					&NewTabs,
				),
			));
		}

		// 6. Commit the new mirror for this group.
		for Key in State.Tabs.Keys() {
			let Belongs = State
				.Tabs
				.Get(&Key)
				.and_then(|Tab| {
					Tab.get("groupId")
						.and_then(Value::as_str)
						.map(|Text| Text == GroupID.as_str())
				})
				.unwrap_or(false);

			if Belongs {
				State.Tabs.Remove(&Key);
			}
		}

		for (TabIndex, Tab) in NewTabs.iter().enumerate() {
			State
				.Tabs
				.Insert(Tab.Id.clone(), TabStateEntry(Tab, &GroupID, TabIndex));
		}

		let ActiveTab = NewTabs
			.iter()
			.find(|Tab| Tab.IsActive)
			.map(
				|Tab| json!({ "id": Tab.Id, "label": Tab.Label, "uri": Tab.Uri }),
			)
			.unwrap_or(Value::Null);

		let TabRefs:Vec<Value> = NewTabs
			.iter()
			.map(
				|Tab| json!({ "id": Tab.Id, "label": Tab.Label, "uri": Tab.Uri }),
			)
			.collect();

		State.Groups.Insert(
			GroupID.clone(),
			json!({
				"active": NewIsActive,
				"activeTab": ActiveTab,
				"id": GroupID,
				"index": GroupPos,
				"isActive": NewIsActive,
				"tabs": TabRefs,
				"viewColumn": NewViewColumn + 1,
			}),
		);
	}

	Notifications
}

/// Forwards an IPC command and arguments to Cocoon's gRPC endpoint, answering
/// `null` when Cocoon is disconnected or the request fails.
macro_rules! forward_to_cocoon {
	($tag:literal, $command:ident, $Arguments:ident) => {{
		dev_log!("ipc", "{}: {} (→ Cocoon)", $tag, $command);

		let Payload = Utilities::CocoonPayload::Fn($Arguments);

		// Non-blocking check - `IsClientConnected` is a cheap read of the
		// shared connection-pool map (no RPC). When Cocoon is gone we
		// return the fallback immediately instead of paying the old
		// 3-second WaitForClientConnection that serialized boot-time RPC
		// and left dead-channel SendRequest running against a disconnected
		// endpoint.
		if crate::Vine::Client::IsClientConnected::Fn("cocoon-main") {
			Ok(crate::Vine::Client::SendRequest::Fn(
				"cocoon-main",
				$command.clone(),
				Payload,
				10_000,
			)
			.await
			.unwrap_or(Value::Null))
		} else {
			dev_log!(
				"ipc",
				"{}: Cocoon disconnected - returning Null fallback",
				$tag
			);

			Discard::Ack(Reason::New("CocoonDisconnected"))
		}
	}};
}

// Compile-time tier baselines read via `env!` from `Tier*` variables,
// defaulting to `Mountain` (tasks and auth default `Node`, websocket defaults
// `Disabled`). `ResolveRouteTier` checks the process environment first so a
// single shell export (`export TierStorage=Node`) flips routing without a
// rebuild.
/// Compile-time baseline tier for terminal commands.
const TierTerminal:&str = env!("TierTerminal", "Mountain");

/// Compile-time baseline tier for source-control commands.
const TierSCM:&str = env!("TierSCM", "Mountain");

/// Compile-time baseline tier for debug commands.
const TierDebug:&str = env!("TierDebug", "Mountain");

/// Compile-time baseline tier for language-feature commands.
const TierLanguageFeatures:&str = env!("TierLanguageFeatures", "Mountain");

/// Compile-time baseline tier for search commands.
const TierSearch:&str = env!("TierSearch", "Mountain");

/// Compile-time baseline tier for output-channel commands.
const TierOutputChannel:&str = env!("TierOutputChannel", "Mountain");

/// Compile-time baseline tier for native-host commands.
const TierNativeHost:&str = env!("TierNativeHost", "Mountain");

/// Compile-time baseline tier for tree-view commands.
const TierTreeView:&str = env!("TierTreeView", "Mountain");

/// Compile-time baseline tier for storage commands.
const TierStorage:&str = env!("TierStorage", "Mountain");

/// Compile-time baseline tier for model and textFile commands.
const TierModel:&str = env!("TierModel", "Mountain");

// Split from TierModel so `TierModel=Node` does not route raw file I/O
// (open/read/write/delete/stat) to Cocoon, which has no disk provider.
/// Compile-time baseline tier for raw file-system commands.
const TierFileSystem:&str = env!("TierFileSystem", "Mountain");

/// Compile-time baseline tier for tasks commands.
const TierTasks:&str = env!("TierTasks", "Node");

/// Compile-time baseline tier for auth commands.
const TierAuth:&str = env!("TierAuth", "Node");

/// Compile-time baseline tier for encryption commands.
const TierEncryption:&str = env!("TierEncryption", "Mountain");

/// Compile-time baseline tier for WebSocket commands.
const TierWebSocket:&str = env!("TierWebSocket", "Disabled");

/// Resolved routing tier for a subsystem prefix (Routing-Schema.md
/// "Tier resolution" table).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RouteTier {
	/// Mountain-native Rust handlers (the default for most prefixes).
	Mountain,

	/// Every call in the family forwards to Cocoon (Node) - the
	/// Mountain-native arms below never match.
	Node,

	/// Mountain arms serve the commands they implement; family members
	/// with no Mountain arm defer to Cocoon via the unknown-command
	/// catch-all (same machinery as `TierIPC=NodeDeferred`).
	NodeDeferred,
}

/// Resolved tiers, cached per environment key for the process lifetime.
/// The environment is read once per key on first use: the match guards
/// below run on every request, and `std::env::var` allocates a string and
/// takes the process environment lock.
static RouteTiers:std::sync::LazyLock<
	parking_lot::RwLock<bbtree::unsync::BBTreeMap<&'static str, RouteTier>>,
> = std::sync::LazyLock::new(|| {
	parking_lot::RwLock::new(bbtree::unsync::BBTreeMap::new())
});

/// Process env var wins over the compile-time baked value so a single
/// shell export (`export TierStorage=Node`) flips routing without a
/// rebuild. Unrecognised values resolve to Mountain - the safe default
/// is the native Rust path.
fn ResolveRouteTier(
	BakedConst:&'static str,

	EnvironmentKey:&'static str,
) -> RouteTier {
	if let Some(Cached) = RouteTiers.read().get(EnvironmentKey) {
		return *Cached;
	}

	let Resolved = std::env::var(EnvironmentKey)
		.unwrap_or_else(|_| BakedConst.to_string());

	let Tier = match Resolved.as_str() {
		"Node" => RouteTier::Node,

		"NodeDeferred" => RouteTier::NodeDeferred,

		_ => RouteTier::Mountain,
	};

	RouteTiers.write().insert(EnvironmentKey, Tier);

	Tier
}

/// Returns whether the subsystem resolves to the `Node` tier.
#[inline]
fn TierRoutesToNode(
	BakedConst:&'static str,

	EnvironmentKey:&'static str,
) -> bool {
	ResolveRouteTier(BakedConst, EnvironmentKey) == RouteTier::Node
}

/// Internal dispatcher for the Wind IPC path used by the Tauri command
/// `MountainIPCInvoke` in `Binary/IPC/InvokeCommand.rs` and by the
/// `mountain_ipc_invoke` / `mountain_ipc_invoke_correlated` wrappers.
///
/// `command` is the wire method string and `Arguments` are its positional
/// parameters; `CorrelationID` is the optional cancellation id.
///
/// # Errors
///
/// Returns an error string when the request is cancelled before or during
/// dispatch, or when the method is unknown or registered without a dispatch
/// arm and `TierIPC` does not defer to Cocoon.
pub async fn mountain_ipc_invoke(
	ApplicationHandle:AppHandle,

	command:String,

	Arguments:Vec<Value>,

	CorrelationID:Option<String>,
) -> Result<Value, String> {
	// Determine high-frequency status first - used to skip OTLP timing,
	// dev-logs and span emission for noisy calls.
	let IsHighFrequencyCommand = matches!(
		command.as_str(),
		Store::Vocabulary::IPC::Logger_Log
			| Store::Vocabulary::IPC::Logger_Info
			| Store::Vocabulary::IPC::Logger_Debug
			| Store::Vocabulary::IPC::Logger_Trace
			| Store::Vocabulary::IPC::Logger_Warn
			| Store::Vocabulary::IPC::Logger_Error
			| Store::Vocabulary::IPC::Logger_Critical
			| Store::Vocabulary::IPC::Logger_Flush
			| Store::Vocabulary::IPC::Logger_Set_Level
			| Store::Vocabulary::IPC::Logger_Get_Level
			| Store::Vocabulary::IPC::Logger_Register_Logger
			| Store::Vocabulary::IPC::Logger_Create_Logger
			| Store::Vocabulary::IPC::Logger_Deregister_Logger
			| Store::Vocabulary::IPC::Logger_Get_Registered_Loggers
			| Store::Vocabulary::IPC::Logger_Set_Visibility
			| Store::Vocabulary::IPC::Log_Register_Logger
			| Store::Vocabulary::IPC::Log_Create_Logger
			// File system - high-frequency VS Code workbench calls
			| Store::Vocabulary::IPC::File_Stat
			| Store::Vocabulary::IPC::File_Read_File
			| Store::Vocabulary::IPC::File_Readdir
			| Store::Vocabulary::IPC::File_Write_File
			| Store::Vocabulary::IPC::File_Delete
			| Store::Vocabulary::IPC::File_Rename
			| Store::Vocabulary::IPC::File_Realpath
			| Store::Vocabulary::IPC::File_Read
			| Store::Vocabulary::IPC::File_Write
			// fd-table ops - called per-file during project open cascades
			| Store::Vocabulary::IPC::File_Open
			| Store::Vocabulary::IPC::File_Close
			// Auto-save intent - fires once/second per dirty file
			| Store::Vocabulary::IPC::Text_File_Save
			// Storage - polled constantly by VS Code services
			| Store::Vocabulary::IPC::Storage_Get_Items
			| Store::Vocabulary::IPC::Storage_Update_Items
			| Store::Vocabulary::IPC::Storage_Keys
			// Configuration - scoped-lookup hot path
			| Store::Vocabulary::IPC::Configuration_Lookup
			| Store::Vocabulary::IPC::Configuration_Inspect
			// Themes - queried on every decoration/token change
			| Store::Vocabulary::IPC::Themes_Get_Color_Theme
			// Output/Progress - emitted in tight loops
			| Store::Vocabulary::IPC::Output_Append
			| Store::Vocabulary::IPC::Progress_Report
			// Menubar - updated on every editor/selection change
			| Store::Vocabulary::IPC::Menubar_Update_Menubar
			// Ack-only event stubs - zero-cost dispatch
			| Store::Vocabulary::IPC::Storage_On_Did_Change_Items
			| Store::Vocabulary::IPC::Storage_Log_Storage
			// Storage close is a client-side dispose with no Mountain work;
			// `storage:isUsed` is a real query and must stay on the Echo path.
			| Store::Vocabulary::IPC::Storage_Close
			| Store::Vocabulary::IPC::Configuration_On_Did_Change
			| Store::Vocabulary::IPC::Workspaces_On_Did_Change_Workspace_Folders
			| Store::Vocabulary::IPC::Workspaces_On_Did_Change_Workspace_Name
			// Command registry stubs
			| Store::Vocabulary::IPC::Commands_Register_Command
			| Store::Vocabulary::IPC::Commands_Unregister_Command
			| Store::Vocabulary::IPC::Commands_On_Did_Register_Command
			| Store::Vocabulary::IPC::Commands_On_Did_Execute_Command
			// Editor model + view events - per-keystroke/scroll frequency
			| "sky:model:contentChanged"
			| "sky:editor:selectionChanged"
			| "sky:editor:activeChanged"
			| "sky:editor:visibleChanged"
			| "sky:editor:tabsChanged"
			| "sky:editor:visibleRangesChanged"
			| "sky:editor:optionsChanged"
			| "sky:editor:diffInformationChanged"
			| "sky:editor:viewColumnChanged"
	);

	let OTLPStart = if IsHighFrequencyCommand {
		0
	} else {
		crate::IPC::DevLog::NowNano::Fn()
	};

	// Silence the per-call invoke log for high-frequency methods that are
	// not useful in forensic review. The workbench emits thousands of
	// `logger:log` invocations per boot (every `console.*` call inside VS
	// Code code becomes an IPC round-trip); keeping those lines only
	// expands log volume without adding signal. The actual dispatch below
	// still runs - this just skips the `[DEV:IPC] invoke:` line.

	if !IsHighFrequencyCommand {
		dev_log!("ipc", "invoke: {} args_count={}", command, Arguments.len());
	}

	// Ensure userdata directories exist on first IPC call
	ensure_userdata_dirs();

	// Get the application RunTime - deref the Tauri State into an owned Arc
	// so we can hand it to an Echo scheduler task below (State<T> isn't
	// Send across task boundaries).
	let RunTime:Arc<ApplicationRunTime> =
		ApplicationHandle.state::<Arc<ApplicationRunTime>>().inner().clone();

	// Shim interception pre-check (gated behind TierShim)
	match crate::Shim::Gate::Enabled::Fn() {
		true => {
			match crate::Shim::SwallowMap::ShouldSwallow(&command) {
				true => {
					match crate::Shim::SwallowMap::GetRedirectTarget(&command) {
						crate::Shim::SwallowMap::RedirectTarget::Mountain => {
							// Handle directly in Rust - bypass Cocoon gRPC
							match crate::Shim::NativeBus::handle(
								&ApplicationHandle,
								&command,
								&Arguments,
							)
							.await
							{
								Ok(result) => return Ok(result),

								Err(e) => {
									dev_log!(
										"shim",
										"NativeBus error for {}: {}",
										command,
										e
									);

									return Err(e);
								},
							}
						},

						crate::Shim::SwallowMap::RedirectTarget::None => {
							// Discard silently
							return Discard::Ack(Reason::New("ShimSwallowed"));
						},

						_ => {
							// Passthrough - fall through to original dispatch
						},
					}
				},

				false => {},
			}
		},

		false => {},
	}

	// Short-circuit known no-op commands BEFORE Echo scheduler submission
	// to avoid oneshot channel allocation, String clone, and scheduler
	// overhead for calls that return an intentional null acknowledgement
	// unconditionally. These account for the bulk of high-frequency IPC traffic
	// (logger, file watch, storage events, command registration).
	if IsHighFrequencyCommand {
		Compositional::Trigger! {
			Match: command.as_str(),

			Rows: {

			// Logger: forward error/warn/critical to dev_log; drop the rest.
			// `logger:log` (info/debug/trace) fires thousands of times per boot
			// from VS Code console.* calls - we gate those to `vscode-log`
			// which is opt-in. Errors and warnings are always surfaced.
			Store::Vocabulary::IPC::Logger_Error | Store::Vocabulary::IPC::Logger_Critical => {

				let Message = Arguments.get(1).and_then(|V| V.as_str()).unwrap_or(
					Arguments.first().and_then(|V| V.as_str()).unwrap_or(""),
				);

				match Message.is_empty() {
					false => dev_log!("vscode-log", "[ERROR] {}", Message),

					true => {},
				}

				return Discard::Ack(Reason::New("Logger:Forwarded"));
				},

				Store::Vocabulary::IPC::Logger_Warn => {

				let Message = Arguments.get(1).and_then(|V| V.as_str()).unwrap_or(
					Arguments.first().and_then(|V| V.as_str()).unwrap_or(""),
				);

				match Message.is_empty() {
					false => dev_log!("vscode-log", "[WARN] {}", Message),

					true => {},
				}

				return Discard::Ack(Reason::New("Logger:Forwarded"));
			},

			// Logger message methods (hot path: every console.* becomes one
			// IPC call): forward to `vscode-log` at the matching level.
			Store::Vocabulary::IPC::Logger_Log | Store::Vocabulary::IPC::Logger_Info
			| Store::Vocabulary::IPC::Logger_Debug | Store::Vocabulary::IPC::Logger_Trace => {
				let Level = command.trim_start_matches("logger:");

				let Message = LoggerMessage(&Arguments);

				if !Message.is_empty() {
					match Level {
						"debug" => dev_log!("vscode-log", "[DEBUG] {}", Message),

						"trace" => dev_log!("vscode-log", "[TRACE] {}", Message),

						_ => dev_log!("vscode-log", "{}", Message),
					}
				}

				return Discard::Ack(Reason::New("Logger:Forwarded"));
			},

			Store::Vocabulary::IPC::Logger_Flush => {
				log::logger().flush();

				return Discard::Ack(Reason::New("Logger:Flushed"));
			},

			Store::Vocabulary::IPC::Logger_Set_Level => {
				let mut Level =
					Arguments.first().and_then(|Each| Each.as_u64()).unwrap_or(3);

				let mut Resource = Value::Null;

				if Arguments.first().and_then(|Each| Each.as_u64()).is_none() {
					if let Some(ScopedLevel) =
						Arguments.get(1).and_then(|Each| Each.as_u64())

					{
						Level = ScopedLevel;

						Resource = Arguments.first().cloned().unwrap_or(Value::Null);
					}
				}

				log::set_max_level(match Level {
					0 => log::LevelFilter::Off,

					1 => log::LevelFilter::Trace,

					2 => log::LevelFilter::Debug,

					3 => log::LevelFilter::Info,

					4 => log::LevelFilter::Warn,

					5 => log::LevelFilter::Error,

					_ => log::LevelFilter::Info,
				});

				let Payload = if Resource.is_null() {
					json!([Level])
				} else {
					json!([Level, Resource])
				};

				// Forward the workbench level to the extension host even on
				// the high-frequency path so `LogOutputChannel.logLevel` /
				// `onDidChangeLogLevel` track it.
				let _ = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),

					"ExtHostLoggerService$setLogLevel".to_string(),

					Payload,
				)
				.await;

				return Discard::Ack(Reason::New("Logger:LevelApplied"));
			},

			Store::Vocabulary::IPC::Logger_Create_Logger
			| Store::Vocabulary::IPC::Logger_Register_Logger
			| Store::Vocabulary::IPC::Log_Register_Logger
			| Store::Vocabulary::IPC::Log_Create_Logger => {
				LoggerRegistry::Register_From_Arguments(&Arguments);

				return Discard::Ack(Reason::New("Logger:Registered"));
			},

			Store::Vocabulary::IPC::Logger_Deregister_Logger => {
				LoggerRegistry::Deregister_From_Arguments(&Arguments);

				return Discard::Ack(Reason::New("Logger:Deregistered"));
			},

			Store::Vocabulary::IPC::Logger_Get_Registered_Loggers => {
				return Ok(json!(LoggerRegistry::List()));
			},

			Store::Vocabulary::IPC::Logger_Set_Visibility => {
				LoggerRegistry::Set_Visibility_From_Arguments(&Arguments);

				return Discard::Ack(Reason::New("Logger:VisibilityApplied"));
			},

			// Command registry notifications from Wind/Sky: the commands
			// themselves live on the renderer/Cocoon side; Mountain records
			// the notification and acks it.
			Store::Vocabulary::IPC::Commands_Register_Command
			| Store::Vocabulary::IPC::Commands_Unregister_Command => {
				dev_log!("commands-verbose", "[Commands] {}", command);

				return Discard::Ack(Reason::New("Commands:RegistryAck"));
			},

			Store::Vocabulary::IPC::Commands_On_Did_Register_Command
			| Store::Vocabulary::IPC::Commands_On_Did_Execute_Command => {
				return Discard::Ack(Reason::New("Commands:EventAck"));
			},

			// Configuration/workspace change notifications inbound from the
			// renderer: acked explicitly (the renderer already owns the new
			// value; Mountain emits its own change events when it mutates).
			Store::Vocabulary::IPC::Configuration_On_Did_Change => {
				dev_log!("config-verbose", "[Configuration] onDidChange");

				return Discard::Ack(Reason::New("Configuration:EventAck"));
			},

			Store::Vocabulary::IPC::Workspaces_On_Did_Change_Workspace_Folders
			| Store::Vocabulary::IPC::Workspaces_On_Did_Change_Workspace_Name => {
				dev_log!("workspaces-verbose", "[Workspaces] {}", command);

				return Discard::Ack(Reason::New("Workspaces:EventAck"));
			},

			// Storage event + close Null-acks (storage:optimize and
			// storage:isUsed excluded - they must flush pending writes and
			// answer the caller's path query). Tier-guarded: under
			// `TierStorage=Node` the storage backing lives in Cocoon, and
			// `close` carries real lifecycle semantics there - fall through
			// to the Echo path so the family gate forwards it instead of
			// swallowing the ack.
			Store::Vocabulary::IPC::Storage_On_Did_Change_Items | Store::Vocabulary::IPC::Storage_Log_Storage
				if !TierRoutesToNode(TierStorage, "TierStorage") => {

				// Emit `sky://storage/changed` so Wind's listen() bridge
				// receives storage events for reactive consumers.
				let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

				let _ = ApplicationHandle.emit("sky://storage/changed", &Payload);

				return Discard::Ack(Reason::New("Storage:EventAck"));
			},

			// `storage:close` is a client-side dispose: acknowledge without
			// fabricating a storage-changed event.
			Store::Vocabulary::IPC::Storage_Close
				if !TierRoutesToNode(TierStorage, "TierStorage") => {
				return Discard::Ack(Reason::New("Storage:Closed"));
			},

			// Menubar: acknowledged with atomic counter in the Echo path,
			// but fast-path here to save scheduler overhead per call.
			Store::Vocabulary::IPC::Menubar_Update_Menubar => {

				use std::sync::atomic::{AtomicU64, Ordering as AO};

				static MenubarCallsFast:AtomicU64 = AtomicU64::new(0);

				let N = MenubarCallsFast.fetch_add(1, AO::Relaxed) + 1;

				match (N == 1) || (N % 100 == 0) {
					true => dev_log!("menubar", "menubar:updateMenubar (fast-path call #{})", N),

					false => {},
				}

				return Discard::Ack(Reason::New("Menubar:Ack"));
			},

			},

			Fallback: {}, // fall through to Echo dispatch for real work
		};
	}

	// Tag the pending IPC with its priority lane and submit the dispatch
	// future to Echo. Results flow back through a oneshot channel so the
	// Tauri caller still awaits a plain `Result<Value, String>`.
	// Cancellation admission. `CorrelationID` is the id the sender stamped on
	// the invoke; the `Cancel` envelope names the same id. The gate refuses a
	// request the envelope already tombstoned, and registers the rest so the
	// dispatch task can stop at its first boundary and a handler can bind its
	// internal id (see `IPC::Cancellation`). The high-frequency stubs above
	// return before this point: they have no tail to cancel, and registering
	// thousands of `logger:log` calls per boot would churn the table for
	// nothing.
	let Cancellation = crate::IPC::Cancellation::Admit(
		&ApplicationHandle,
		CorrelationID.as_deref(),
		&command,
	);

	if Cancellation.Refused {
		return Err("IPC request was cancelled before dispatch".to_string());
	}

	let DispatchCorrelation = Cancellation.CorrelationID.clone();

	let DispatchToken = Cancellation.Token.clone();

	let DispatchLogCorrelation = DispatchCorrelation.clone();

	let CommandPriority = ResolveChannelPriority(&command);

	let (ResultSender, ResultReceiver) =
		tokio::sync::oneshot::channel::<Result<Value, String>>();

	let DispatchAppHandle = ApplicationHandle.clone();

	let DispatchRuntime = RunTime.clone();

	let DispatchCommand = command.clone();

	// Bound to a name so the cancellation scope can wrap it without
	// re-indenting the match below.

	RunTime.Scheduler.clone().Submit(
		crate::IPC::Cancellation::Scoped(
			Cancellation.Scope.clone(),

			async move {
		let ApplicationHandle = DispatchAppHandle;

		let RunTime = DispatchRuntime;

		let command = DispatchCommand;

		let Arguments = Arguments;

		// First cancellation boundary: a `Cancel` that arrived while the
		// task sat in the scheduler queue stops the work before the match
		// runs. Everything admitted after this point is a genuine
		// mid-flight cancel, which only a family with its own stop verb
		// can act on.
		if crate::IPC::Cancellation::IsCancelled(&DispatchToken) {
			dev_log!(
				"ipc",

				"invoke: {} cancelled before the handler started (id={:?})",

				command,

				DispatchLogCorrelation
			);

			let _ = ResultSender.send(Err("IPC request was cancelled before \
			                               the handler started"
				.to_string()));

			return;
		}

		// Defined here (not at module level) so macro hygiene resolves
		// `RunTime`, `ApplicationHandle`, and `command` from this scope.
		macro_rules! call {
			(rt, $tag:literal, $Fn:path, $Arguments:ident) => {{
				dev_log!($tag, "{}", command);

				$Fn(RunTime.clone(), $Arguments).await
			}};

			(rt, $tag:literal, $Fn:path) => {{
				dev_log!($tag, "{}", command);

				$Fn(RunTime.clone()).await
			}};

			(rt, $tag:literal, $msg:expr, $Fn:path, $Arguments:ident) => {{
				dev_log!($tag, "{}", $msg);

				$Fn(RunTime.clone(), $Arguments).await
			}};

			(rt, $tag:literal, $msg:expr, $Fn:path) => {{
				dev_log!($tag, "{}", $msg);

				$Fn(RunTime.clone()).await
			}};

			(app, $tag:literal, $Fn:path, $Arguments:ident) => {{
				dev_log!($tag, "{}", command);

				$Fn(ApplicationHandle.clone(), $Arguments).await
			}};

			(app, $tag:literal, $msg:expr, $Fn:path, $Arguments:ident) => {{
				dev_log!($tag, "{}", $msg);

				$Fn(ApplicationHandle.clone(), $Arguments).await
			}};

			(app, $tag:literal, $msg:expr, $Fn:path) => {{
				dev_log!($tag, "{}", $msg);

				$Fn(ApplicationHandle.clone()).await
			}};
		}


		if ResultSender.send(Compositional::Trigger! {
			Match: command.as_str(),


			Rows: {
			// Cocoon bridge. Wind's Node-tier channel calls and Sky's
			// `cocoon:notify` / `cocoon:request` messages travel through
			// `MountainIPCInvoke`; the handlers already own the gRPC relay.
			"cocoon:notify" => Cocoon::Notify::Fn(Arguments).await,

			"cocoon:request" => Cocoon::Request::Fn(Arguments).await,

			// Electron-main channels the desktop workbench calls that have no
			// Mountain backend: the browser-view service (no embedded browser
			// host in Tauri) and Electron's main storage `getValue` (mapped
			// onto the workspace storage reader).
			"browserView:updateWindowConfiguration" => {
				Discard::Ack(Reason::New("BrowserView:UpdateWindowConfiguration"))
			},

			// Native MCP discovery environment: VS Code's
			// `NativeMcpDiscoveryHelper:load` feeds the discovery adapters
			// (homedir/platform/config dirs). Returning a partial object made
			// `URI.revive(undefined)` throw in `getFilePath`.
			"NativeMcpDiscoveryHelper:load" => {
				let Home = std::env::var("HOME")
					.or_else(|_| std::env::var("USERPROFILE"))
					.unwrap_or_default();

				let Platform = if cfg!(target_os = "macos") {
					1
				} else if cfg!(target_os = "windows") {
					3
				} else {
					2
				};

				Ok(json!({
					"platform": Platform,
					"homedir": { "scheme": "file", "path": Home },
				}))
			},

			// Electron-main metered-connection flag: no browser connection in
			// Tauri, so every setter is acknowledged as a no-op.
			command if command.starts_with("meteredConnection:") => {
				Discard::Ack(Reason::New("MeteredConnection:SetIsBrowserConnectionMetered"))
			},

			"storage:getValue" => {
				let Key = Arguments
					.first()
					.and_then(|Each| Each.get("key"))
					.and_then(|Each| Each.as_str())
					.map(str::to_owned);

				match Key {
					Some(Key) => {
						StorageGet(RunTime.clone(), vec![Value::String(Key)]).await
					},

					None => Discard::Ack(Reason::New("Storage:GetValue:MissingKey")),
				}
			},

			// =============================================================
			// Tier gates - one prefix guard per subsystem family, evaluated
			// BEFORE any Mountain-native arm so `Tier<Family>=Node` cleanly
			// reroutes the whole family to Cocoon (Routing-Schema.md "Tier
			// resolution" table; keep that file in lockstep). Defaults are
			// Mountain (Rust-native); tasks/auth default Node so their
			// gates route to Cocoon out of the box. `NodeDeferred` keeps the
			// Mountain arms and lets unimplemented family members defer to
			// Cocoon via the unknown-command catch-all. The storage and
			// git gates live with their family arms (predate this block);
			// same semantics. Guard cost is one short `starts_with` per
			// family per call - nanoseconds, even on the file:* hot path.
			// =============================================================
			_ if (command.starts_with("terminal:")
				|| command.starts_with("localPty:"))

				&& TierRoutesToNode(TierTerminal, "TierTerminal") =>
			{
				forward_to_cocoon!("terminal", command, Arguments)
			},

			_ if command.starts_with("output:")

				&& TierRoutesToNode(
					TierOutputChannel,

					"TierOutputChannel",
				) =>
			{
				forward_to_cocoon!("output", command, Arguments)
			},

			_ if command.starts_with("search:")

				&& TierRoutesToNode(TierSearch, "TierSearch") =>
			{
				forward_to_cocoon!("search", command, Arguments)
			},

			_ if (command.starts_with("tree:")
				|| command.starts_with("tree."))

				&& TierRoutesToNode(TierTreeView, "TierTreeView") =>
			{
				forward_to_cocoon!("tree", command, Arguments)
			},

			// `file:*` has its own gate (`TierFileSystem`) - routing raw file
			// I/O to Cocoon would break disk access since Cocoon has no
			// disk provider. Keep `model:` / `textFile:` under `TierModel`.
			_ if command.starts_with("file:")

				&& TierRoutesToNode(TierFileSystem, "TierFileSystem") =>
			{
				forward_to_cocoon!("file", command, Arguments)
			},

			_ if (command.starts_with("model:")
				|| command.starts_with("textFile:"))

				&& TierRoutesToNode(TierModel, "TierModel") =>
			{
				forward_to_cocoon!("model", command, Arguments)
			},

			_ if (command.starts_with("language:")
				|| command.starts_with("languages:"))

				&& TierRoutesToNode(
					TierLanguageFeatures,

					"TierLanguageFeatures",
				) =>
			{
				forward_to_cocoon!("language", command, Arguments)
			},

			_ if (command.starts_with("debug:")
				|| command.starts_with("extensionhostdebugservice:")
				|| command.starts_with("extensionHostStarter:"))

				&& TierRoutesToNode(TierDebug, "TierDebug") =>
			{
				forward_to_cocoon!("debug", command, Arguments)
			},

			_ if command.starts_with("tasks:")

				&& TierRoutesToNode(TierTasks, "TierTasks") =>
			{
				forward_to_cocoon!("tasks", command, Arguments)
			},

			_ if command.starts_with("auth:")

				&& TierRoutesToNode(TierAuth, "TierAuth") =>
			{
				forward_to_cocoon!("auth", command, Arguments)
			},

			_ if command.starts_with("encryption:")

				&& TierRoutesToNode(TierEncryption, "TierEncryption") =>
			{
				forward_to_cocoon!("encryption", command, Arguments)
			},

			// nativeHost:* to Node only makes sense for the few methods a
			// headless Cocoon can serve (env paths, proxy resolution);
			// window/clipboard/dialog calls will Null out. The gate exists
			// for parity with the Wind-side table - default stays Mountain.
			_ if command.starts_with("nativeHost:")

				&& TierRoutesToNode(TierNativeHost, "TierNativeHost") =>
			{
				forward_to_cocoon!("nativeHost", command, Arguments)
			},

			_ if command.starts_with("storage:")

				&& TierRoutesToNode(TierStorage, "TierStorage") =>
			{
				forward_to_cocoon!("storage", command, Arguments)
			},

			_ if command.starts_with("git:")

				&& TierRoutesToNode(TierSCM, "TierSCM") =>
			{
				forward_to_cocoon!("scm", command, Arguments)
			},

			// Configuration commands (`configuration:*` and
			// `workbench:getConfiguration`) are routed by the single
			// `Configuration::Router::route` guard arm below; the
			// `VSCodeAPI/workspace/getConfiguration` tile owns the key
			// decision inside `Configuration/Get` and `Configuration/Workbench`.

			// Logger commands - all logger:* are high-frequency and handled in
			// the fast-path short-circuit above. These Echo arms are only
			// reached if `IsHighFrequencyCommand` detection changes; they
			// provide the same dev_log output as the fast-path for safety.
			Store::Vocabulary::IPC::Logger_Log | Store::Vocabulary::IPC::Logger_Warn | Store::Vocabulary::IPC::Logger_Error | Store::Vocabulary::IPC::Logger_Info
			| Store::Vocabulary::IPC::Logger_Debug | Store::Vocabulary::IPC::Logger_Trace => {
				let Level = command.trim_start_matches("logger:");

				let Message = match Arguments.len() >= 2 {
					true => {
						let Tail:Vec<String> = Arguments
							.iter()
							.skip(1)
							.filter_map(|V| {
								V.as_str()
									.map(str::to_owned)
									.or_else(|| serde_json::to_string(V).ok())
							})
							.collect();

						Tail.join(" ")
					},

					false => {
						M!(Arguments
							.first()
							.and_then(|V| V.as_str().map(str::to_owned))
							|> Default)
					},
				};

				match Message.is_empty() {
					false => {
						match Level {
							"error" | "critical" => {
								dev_log!("vscode-log", "[ERROR] {}", Message)
							},

							"warn" => {
								dev_log!("vscode-log", "[WARN] {}", Message)
							},

							_ => dev_log!("vscode-log", "{}", Message),
						}
					},

					true => {},
				}

				Discard::Ack(Reason::New("Logger:Forwarded"))
			},

			Store::Vocabulary::IPC::Logger_Flush
			| Store::Vocabulary::IPC::Logger_Set_Level
			| Store::Vocabulary::IPC::Logger_Create_Logger
			| Store::Vocabulary::IPC::Logger_Register_Logger
			| Store::Vocabulary::IPC::Logger_Deregister_Logger
			| Store::Vocabulary::IPC::Logger_Set_Visibility => Discard::Ack(Reason::New("Logger:StubAck")),

			// `logger:getLevel` - VS Code expects its LogLevel enum:
			// Off=0, Trace=1, Debug=2, Info=3, Warning=4, Error=5 (the
			// `log` crate's LevelFilter numbering is different, so map).
			Store::Vocabulary::IPC::Logger_Get_Level => {
				let Level = match log::max_level() {
					log::LevelFilter::Off => 0,

					log::LevelFilter::Trace => 1,

					log::LevelFilter::Debug => 2,

					log::LevelFilter::Info => 3,

					log::LevelFilter::Warn => 4,

					log::LevelFilter::Error => 5,
				};

				Ok(json!(Level))
			},

			// `logger:setLogLevel(level)` - apply the workbench's LogLevel
			// enum to the runtime log filter and forward it to the extension
			// host's logger service so `LogOutputChannel.logLevel` stays
			// current. The workbench LogLevel enum is Off=0, Trace=1, Debug=2,
			// Info=3, Warning=4, Error=5 - the same numeric values the ext
			// host's `$setLogLevel(logLevel, resource?)` expects.
			"logger:setLogLevel" => {
				let mut Level =
					Arguments.first().and_then(|Each| Each.as_u64()).unwrap_or(3);

				let mut Resource = Value::Null;

				// Resource-scoped form `[resource, level]`: the first argument
				// is the logger resource and the second is the level.
				if Arguments.first().and_then(|Each| Each.as_u64()).is_none() {
					if let Some(ScopedLevel) =
						Arguments.get(1).and_then(|Each| Each.as_u64())

					{
						Level = ScopedLevel;

						Resource = Arguments.first().cloned().unwrap_or(Value::Null);
					}
				}

				let Filter = match Level {
					0 => log::LevelFilter::Off,

					1 => log::LevelFilter::Trace,

					2 => log::LevelFilter::Debug,

					3 => log::LevelFilter::Info,

					4 => log::LevelFilter::Warn,

					5 => log::LevelFilter::Error,

					_ => log::LevelFilter::Info,
				};

				log::set_max_level(Filter);

				let Payload = if Resource.is_null() {
					json!([Level])
				} else {
					json!([Level, Resource])
				};

				let _ = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),

					"ExtHostLoggerService$setLogLevel".to_string(),

					Payload,
				)
				.await;

				Discard::Ack(Reason::New("Logger:LevelApplied"))
			},

			// Return the registered logger resources so the VS Code Output
			// view can iterate the result without crashing on null.
			Store::Vocabulary::IPC::Logger_Get_Registered_Loggers => {
				Ok(json!(LoggerRegistry::List()))
			},

			// File system commands - use native handlers with URI support.
			//
			// The primary names (`file:read`, `file:write`, `file:move`)
			// match Mountain's original dispatch table and are what
			// Wind's Effect-TS layer calls. VS Code's
			// `DiskFileSystemProviderClient` (reached through the
			// binary IPC bridge in Output/IPCRendererShim) uses the
			// stock channel-client method names `readFile`,
			// `writeFile`, `rename`; aliasing them here keeps both
			// rails pointing at the same handler without duplicating
			// logic or introducing a per-caller translation table.
			// `read`/`write` are OVERLOADED: the fd-based stream path
			// (`DiskFileSystemProviderClient.read/write` - behind every
			// editor file open via `readFileStream` and every streamed
			// save) sends a NUMERIC fd as the first argument, while the
			// legacy whole-file form sends a URI/path. Dispatch on the
			// argument shape; routing fd calls into FileReadNative made
			// PathExtraction reject the number and every editor open
			// land in `workbench.editors.errorEditor`.
			Store::Vocabulary::IPC::File_Read if Arguments.first().is_some_and(Value::is_number) => {
				FileReadFd(Arguments).await
			},

			Store::Vocabulary::IPC::File_Read | Store::Vocabulary::IPC::File_Read_File => FileReadNative(Arguments).await,

			Store::Vocabulary::IPC::File_Write if Arguments.first().is_some_and(Value::is_number) => {
				FileWriteFd(Arguments).await
			},

			Store::Vocabulary::IPC::File_Write | Store::Vocabulary::IPC::File_Write_File => FileWriteNative(Arguments).await,

			Store::Vocabulary::IPC::File_Stat => FileStatNative(Arguments).await,

			Store::Vocabulary::IPC::File_Exists => FileExistsNative(Arguments).await,

			Store::Vocabulary::IPC::File_Delete => {
				FileDeleteNative(RunTime.clone(), Arguments).await
			},

			Store::Vocabulary::IPC::File_Copy => {
				FileCloneNative(RunTime.clone(), Arguments).await
			},

			Store::Vocabulary::IPC::File_Move | Store::Vocabulary::IPC::File_Rename => {
				FileRenameNative(RunTime.clone(), Arguments).await
			},

			// `file:renameFileAtomic` - overwrite-aware atomic rename used by
			// the workbench's disk file-system provider client.
			"file:renameFileAtomic" => {
				FileRenameAtomic(RunTime.clone(), Arguments).await
			},

			Store::Vocabulary::IPC::File_Mkdir => {
				FileMkdirNative(RunTime.clone(), Arguments).await
			},

			Store::Vocabulary::IPC::File_Readdir => FileReaddirNative(Arguments).await,

			Store::Vocabulary::IPC::File_Read_Binary => {
				FileReadBinary(RunTime.clone(), Arguments).await
			},

			Store::Vocabulary::IPC::File_Write_Binary => {
				FileWriteBinary(RunTime.clone(), Arguments).await
			},

			// File watcher channel methods - `DiskFileSystemProvider`
			// opens `watch` / `unwatch` channel calls to receive file
			// events.
			Store::Vocabulary::IPC::File_Watch => FileWatch(RunTime.clone(), Arguments).await,

			Store::Vocabulary::IPC::File_Unwatch => FileUnwatch(RunTime.clone(), Arguments).await,

			// Storage commands. VS Code's
			// `ApplicationStorageDatabaseClient` channel methods are
			// `getItem` / `updateItem` / `optimize` / `close` /
			// `isUsed`; the shorter `storage:get` / `storage:set` are
			// Mountain-native conveniences. All route through the
			// same ApplicationState storage backing.
			//
			// TierStorage gate: `TierStorage=Node` forwards every
			// storage:* call to Cocoon (vscode.ExtensionContext's
			// globalState/workspaceState lives there too). Default
			// is Mountain - ApplicationState in-memory map with the
			// MementoLoader crash-safe boot hydration and the
			// debounced disk writer.
			Store::Vocabulary::IPC::Storage_Get
			| Store::Vocabulary::IPC::Storage_Set
			| Store::Vocabulary::IPC::Storage_Get_Items
			| Store::Vocabulary::IPC::Storage_Update_Items
			| Store::Vocabulary::IPC::Storage_Optimize
			| Store::Vocabulary::IPC::Storage_Is_Used
			| Store::Vocabulary::IPC::Storage_Close
			| Store::Vocabulary::IPC::Storage_Delete
			| Store::Vocabulary::IPC::Storage_Keys
			| Store::Vocabulary::IPC::Storage_On_Did_Change_Items
			| Store::Vocabulary::IPC::Storage_Log_Storage
				if TierRoutesToNode(TierStorage, "TierStorage") =>
			{
				forward_to_cocoon!("storage", command, Arguments)
			},

			Store::Vocabulary::IPC::Storage_Get => StorageGet(RunTime.clone(), Arguments).await,

			Store::Vocabulary::IPC::Storage_Set => StorageSet(RunTime.clone(), Arguments).await,

			// Workbench services poll this on every theme / scope
			// change; suppress the bare banner and rely on the IPC
			// `invoke:`/`done:` summary for volume + latency.
			Store::Vocabulary::IPC::Storage_Get_Items => {
				call!(
					rt,

					"storage-verbose",

					Store::Vocabulary::IPC::Storage_Get_Items,

					StorageGetItems,

					Arguments
				)
			},

			Store::Vocabulary::IPC::Storage_Update_Items => {
				call!(
					rt,

					"storage-verbose",

					Store::Vocabulary::IPC::Storage_Update_Items,

					StorageUpdateItems,

					Arguments
				)
			},

			Store::Vocabulary::IPC::Storage_Optimize => {
				// Flush pending debounced writes for both scopes
				// immediately. VS Code calls this
				// before workspace close and hot-reload to
				// ensure state is fully persisted without waiting for the
				// 100 ms debounce window. The call
				// carries no scope argument, so global
				// and workspace stores flush together - a partial flush
				// could persist one scope while losing
				// in-flight writes to the other.
				dev_log!("storage", "storage:optimize → flush");

				let GlobalPath = Some(
					(*RunTime
						.Environment
						.ApplicationState
						.GlobalMementoPath
						.lock())
					.clone(),
				);

				let WorkSpacePath = (*RunTime
					.Environment
					.ApplicationState
					.WorkSpaceMementoPath
					.lock())
				.clone();

				let GlobalData = RunTime
					.Environment
					.ApplicationState
					.Configuration
					.GetGlobalMemento();

				let WorkSpaceData = RunTime
					.Environment
					.ApplicationState
					.Configuration
					.GetWorkSpaceMemento();

				crate::Environment::StorageProvider::FlushPendingWrites(
					GlobalPath,

					WorkSpacePath,

					GlobalData,

					WorkSpaceData,
				)
				.await;

				Discard::Ack(Reason::New("Storage:Flushed"))
			},

			Store::Vocabulary::IPC::Storage_Is_Used => {
				dev_log!("storage", "{}", Store::Vocabulary::IPC::Storage_Is_Used);

				StorageIsUsed(RunTime.clone(), Arguments).await
			},

			Store::Vocabulary::IPC::Storage_Close => {
				dev_log!("storage", "{}", Store::Vocabulary::IPC::Storage_Close);

				Discard::Ack(Reason::New("Storage:Closed"))
			},

			// Stock VS Code exposes `onDidChangeItem` / `logStorage` as
			// channel events. Mirror the high-frequency path: emit the
			// payload as `sky://storage/changed` so Wind's listen() bridge
			// observes the change, then acknowledge the listen-request.
			Store::Vocabulary::IPC::Storage_On_Did_Change_Items | Store::Vocabulary::IPC::Storage_Log_Storage => {
				let Payload = Arguments.first().cloned().unwrap_or(Value::Null);

				let _ = ApplicationHandle.emit("sky://storage/changed", &Payload);

				Discard::Ack(Reason::New("Storage:EventAck"))
			},

			// Environment commands
			Store::Vocabulary::IPC::Environment_Get => {
				call!(
					rt,

					"config",

					Store::Vocabulary::IPC::Environment_Get,

					EnvironmentGet,

					Arguments
				)
			},

			// `env:asExternalUri` / `env:resolveExternalUri` - VS Code resolves
			// extension-provided URIs through these before opening them
			// externally or embedding them in webviews. VS Code's
			// `URI.revive()` destructures the URI payload: { scheme, authority,
			// path, query, fragment }. Resolve through the shared tunnel/remote
			// resolver so this path agrees with `Window.AsExternalUri` and the
			// generic-request `asExternalUri` provider, and return the shared
			// `Components` shape (including the resolved `uri` string).
			Store::Vocabulary::IPC::Env_As_External_Uri | Store::Vocabulary::IPC::Env_Resolve_External_Uri => {
				let URIStr = ArgString(&Arguments, 0);

				// Parse the URI into its components so VS Code can
				// reconstruct the URI object without
				// undefined fields. A malformed URI falls back to the
				// empty file URI; only a literal that cannot parse at all
				// is refused.
				match URIStr
					.parse::<url::Url>()
					.or_else(|_| url::Url::parse("file:///"))

				{
					Ok(Parsed) => {
						match crate::RPC::CocoonService::GenericRequest::Providers::AsExternalUri::ResolveWithTunnel(
							&Parsed,

							&RunTime.Environment,
						)
						.await
						{
							Ok(Resolved) => Ok(
								crate::RPC::CocoonService::GenericRequest::Providers::AsExternalUri::Components(
									&Resolved,
								),
							),

							Err(Why) => Err(format!(
								"asExternalUri: {} ({})",

								URIStr, Why
							)),
						}
					},

					Err(Why) => {
						Err(format!("invalid URI: {} ({})", URIStr, Why))
					},
				}
			},

			// Native host commands
			Store::Vocabulary::IPC::Native_Show_Item_In_Folder => {
				ShowItemInFolder(RunTime.clone(), Arguments).await
			},

			Store::Vocabulary::IPC::Native_Open_External => {
				OpenExternal(RunTime.clone(), Arguments).await
			},

			// Diagnostic: webview -> Mountain dev-log bridge.
			// First arg is a tag ("boot", "extService", ...), second is the
			// message, rest are optional structured fields we stringify.
			// Added so workbench.js can surface diagnostic state into the
			// same Mountain.dev.log that carries Rust-side events.
			Store::Vocabulary::IPC::Diagnostic_Log => {
				let Tag = ArgStringOr(&Arguments, 0, "webview");

				let Message = ArgString(&Arguments, 1);

				let Extras = match Arguments.len() > 2 {
					true => {
						let Tail:Vec<String> = Arguments
							.iter()
							.skip(2)
							.map(|V| {
								let S = M!(serde_json::to_string(V) |> Default);

								// Char-aware truncation - JSON-encoded
								// values may
								// embed multi-byte UTF-8 (extension names,
								// repo
								// paths with non-ASCII, debug payloads).
								// Slicing
								// at a fixed byte offset can land
								// mid-codepoint
								// and panic the tokio worker.
								match S.len() > 240 {
									true => {
										let CutAt = S
											.char_indices()
											.map(|(Index, _)| Index)
											.take_while(|Index| *Index <= 240)
											.last()
											.unwrap_or(0);

										format!("{}...", &S[..CutAt])
									},
									false => S,
								}
							})
							.collect();

						format!(" {}", Tail.join(" "))
					},

					false => String::new(),
				};

				dev_log!("diagnostic", "[{}] {}{}", Tag, Message, Extras);

				Discard::Ack(Reason::New("Diagnostic:Logged"))
			},

			// `diagnostic:getBootMarks` - webview performance-mark round-trip:
			// emit a request id, wait (1500 ms) for the Sky listener to answer
			// through `diagnostic:bootMarksResponse`.
			Store::Vocabulary::IPC::Diagnostic_Get_Boot_Marks => {
				Diagnostic::BootMarks::Get(ApplicationHandle.clone()).await
			},

			// The webview's answer to the boot-marks request.
			"diagnostic:bootMarksResponse" => {
				Diagnostic::BootMarks::Respond(Arguments).await
			},

			// Command registry commands. Stock VS Code
			// `MainThreadCommands` / `CommandService` channel methods
			// are `executeCommand` and `getCommands`; Mountain's
			// Effect-TS rail uses `execute` / `getAll`. Alias both.
			Store::Vocabulary::IPC::Commands_Execute | Store::Vocabulary::IPC::Commands_Execute_Command => {
				CommandsExecute(RunTime.clone(), Arguments).await
			},

			Store::Vocabulary::IPC::Commands_Get_All | Store::Vocabulary::IPC::Commands_Get_Commands => {
				call!(rt, "commands", CommandsGetAll)
			},

			// Register/unregister from a side-car channel perspective
			// is a no-op: Cocoon sends `$registerCommand` via gRPC
			// (handled elsewhere). Ack Null so the workbench side
			// doesn't hang on a promise.
			Store::Vocabulary::IPC::Commands_Register_Command
			| Store::Vocabulary::IPC::Commands_Unregister_Command
			| Store::Vocabulary::IPC::Commands_On_Did_Register_Command
			| Store::Vocabulary::IPC::Commands_On_Did_Execute_Command => Discard::Ack(Reason::New("Commands:RegistryAck")),

			// Extension host commands - routed through ExtensionsRouter
			command if command.starts_with("extensions:") => {
				Extensions::ExtensionsRouter::route(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// Singular `extension:*` compatibility aliases (the handler
			// registry's path-derived spelling). Rewrite onto the plural
			// family so install/uninstall/getManifest share one implementation.
			command if command.starts_with("extension:") => {
				let Rewritten = match command {
					"extension:zIP" => String::from("extensions:zip"),

					_ => command.replacen("extension:", "extensions:", 1),
				};

				Extensions::ExtensionsRouter::route(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&Rewritten,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// Grove service registry commands (Spine JSON): registerService,
			// updateService, heartbeat, unregisterService, getServiceInfo,
			// getAllServices. `Grove::Route` answers ServiceRegistrationResult
			// or ServiceRegistration JSON; unknown `grove:*` commands refuse.
			command if command.starts_with("grove:") => {
				Grove::Route(&command, &Arguments)
					.unwrap_or_else(|| Err(format!("Unhandled grove command: {}", command)))
			},

			// Main-process `webview` channel (R5): find-in-frame requests are
			// forwarded to the renderer as Tauri events; the renderer bridge
			// performs the find and publishes `onFoundInFrame`.
			command if command.starts_with("webview:") => {
				Webview::Route(&ApplicationHandle, &command, &Arguments)
					.unwrap_or_else(|| {
						Err(format!(
							"Method not found: webview.{}",

							command.trim_start_matches("webview:")
						))
					})
			},

			// Profile-storage change listener: event-only channel
			// (`onDidChange` is delivered through ChannelServer listeners);
			// direct calls have no handler.
			command if command.starts_with("profileStorageListener:") => {
				Err(format!(
					"Method not found: profileStorageListener.{} (event-only \
					 channel)",
					command.trim_start_matches("profileStorageListener:")
				))
			},

			// StubRows channels served from Mountain so Wind can drop the
			// inert rows: keyboardLayout, externalTerminal, sign,
			// userDataProfiles, watcher, urlHandler and the MCP channels.
			command if command.starts_with("keyboardLayout:") => {
				KeyboardLayout::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: keyboardLayout.{}",

						command.trim_start_matches("keyboardLayout:")
					))
				})
			},

			command if command.starts_with("externalTerminal:") => {
				ExternalTerminal::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: externalTerminal.{}",

						command.trim_start_matches("externalTerminal:")
					))
				})
			},

			command if command.starts_with("sign:") => {
				Sign::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: sign.{}",

						command.trim_start_matches("sign:")
					))
				})
			},

			command if command.starts_with("userDataProfiles:") => {
				UserDataProfiles::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: userDataProfiles.{}",

						command.trim_start_matches("userDataProfiles:")
					))
				})
			},

			command if command.starts_with("watcher:") => {
				Watcher::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: watcher.{}",

						command.trim_start_matches("watcher:")
					))
				})
			},

			command if command.starts_with("urlHandler:") => {
				URLHandler::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: urlHandler.{}",

						command.trim_start_matches("urlHandler:")
					))
				})
			},

			// URL service channel (`url`): `open` opens through registered
			// extension openers or the platform opener; `create` builds the
			// URI; `registerHandler` acks. `url:registerExternalUriOpener`
			// stays owned by its constant arm below.
			command
				if command.starts_with("url:")

					&& command != Store::Vocabulary::IPC::Url_Register_External_Uri_Opener =>
			{
				URLService::Route(RunTime.clone(), &command, &Arguments)
					.await
					.unwrap_or_else(|| {
						Err(format!(
							"Method not found: url.{}",

							command.trim_start_matches("url:")
						))
					})
			},

			command
				if command.starts_with("mcpManagement:")

					|| command.starts_with("mcpWorkbenchManagement:")

					|| command.starts_with("mcpGalleryManifest:")

					|| command.starts_with("NativeMcpDiscoveryHelper:") =>
			{
				MCP::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: {}",

						command.replacen(':', ".", 1)
					))
				})
			},

			command if command.starts_with("mcpGateway:") => {
				Err(format!(
					"Method not found: mcpGateway.{}",

					command.trim_start_matches("mcpGateway:")
				))
			},

			// Checksum channel: SHA-256 hex of the string argument.
			command if command.starts_with("checksum:") => {
				Checksum::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: checksum.{}",

						command.trim_start_matches("checksum:")
					))
				})
			},

			// Telemetry appender channels: local log forwarding only.
			command
				if command.starts_with("telemetryAppender:")

					|| command.starts_with("customEndpointTelemetry:") =>
			{
				Telemetry::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: {}",

						command.replacen(':', ".", 1)
					))
				})
			},

			// Policy channel: empty policy registry.
			command if command.starts_with("policy:") => {
				Policy::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: policy.{}",

						command.trim_start_matches("policy:")
					))
				})
			},

			// Utility process worker channel: accepted with no worker process.
			command if command.starts_with("utilityProcessWorker:") => {
				UtilityProcessWorker::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: utilityProcessWorker.{}",

						command.trim_start_matches("utilityProcessWorker:")
					))
				})
			},

			// Remote tunnel channel: disconnected state.
			command if command.starts_with("remoteTunnel:") => {
				RemoteTunnel::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: remoteTunnel.{}",

						command.trim_start_matches("remoteTunnel:")
					))
				})
			},

			// Playwright automation channel: no automation engine attached.
			command if command.starts_with("playwright:") => {
				Playwright::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: playwright.{}",

						command.trim_start_matches("playwright:")
					))
				})
			},

			// User data sync family: no account/provider configured.
			command
				if command.starts_with("userDataSync:")

					|| command.starts_with("userDataSyncAccount:")

					|| command.starts_with("userDataSyncStoreManagement:")

					|| command.starts_with("userDataAutoSync:")

					|| command.starts_with("userDataSyncMachines:")

					|| command.starts_with("IUserDataSyncResourceProviderService:") =>
			{
				UserDataSync::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: {}",

						command.replacen(':', ".", 1)
					))
				})
			},

			// User data sync util channel: documented defaults.
			command if command.starts_with("userDataSyncUtil:") => {
				UserDataSyncUtil::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: userDataSyncUtil.{}",

						command.trim_start_matches("userDataSyncUtil:")
					))
				})
			},

			// Shared web content extractor channel: no extractor available.
			command if command.starts_with("sharedWebContentExtractor:") => {
				SharedWebContentExtractor::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: sharedWebContentExtractor.{}",

						command.trim_start_matches("sharedWebContentExtractor:")
					))
				})
			},

			// Language pack channel: no packs configured/installed.
			command if command.starts_with("languagePacks:") => {
				LanguagePacks::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: languagePacks.{}",

						command.trim_start_matches("languagePacks:")
					))
				})
			},

			// Extension tips channel: no tips provider configured.
			command if command.starts_with("extensionTipsService:") => {
				ExtensionTipsService::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: extensionTipsService.{}",

						command.trim_start_matches("extensionTipsService:")
					))
				})
			},

			// Language detection channel: no detection model configured.
			command if command.starts_with("languageDetection:") => {
				LanguageDetection::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: languageDetection.{}",

						command.trim_start_matches("languageDetection:")
					))
				})
			},

			// Diagnostics channel: real system/performance info via sysinfo.
			command if command.starts_with("diagnostics:") => {
				Diagnostics::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: diagnostics.{}",

						command.trim_start_matches("diagnostics:")
					))
				})
			},

			// Browser view group channel: single Tauri webview, no Electron views.
			command if command.starts_with("browserViewGroup:") => {
				BrowserViewGroup::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: browserViewGroup.{}",

						command.trim_start_matches("browserViewGroup:")
					))
				})
			},

			// Extension gallery manifest channel: process-local setter.
			command if command.starts_with("extensionGalleryManifest:") => {
				ExtensionGalleryManifest::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: extensionGalleryManifest.{}",

						command.trim_start_matches("extensionGalleryManifest:")
					))
				})
			},

			// Extension gallery channel family (`extensionGallery:*` /
			// `extensionsGallery:*`): manifest and gallery service requests
			// delegate to `ExtensionManagement::Gallery`.
			command
				if command.starts_with("extensionGallery:")

					|| command.starts_with("extensionsGallery:") =>
			{
				Extensions::GalleryManifest::Route(&command, &Arguments)
					.await
					.unwrap_or_else(|| {
						Err(format!(
							"Method not found: {}",

							command.replacen(':', ".", 1)
						))
					})
			},

			// Product channel family: product configuration and host version.
			command if command.starts_with("product:") => {
				Product::ProductRouter::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: product.{}",

						command.trim_start_matches("product:")
					))
				})
			},

			// V8 inspector profiling channel: process-local start/stop timestamps.
			command if command.starts_with("v8InspectProfiling:") => {
				V8InspectProfiling::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: v8InspectProfiling.{}",

						command.trim_start_matches("v8InspectProfiling:")
					))
				})
			},

			// Test results channel: process-local results list.
			command if command.starts_with("test:") => {
				TestResults::Route(&command, &Arguments).unwrap_or_else(|| {
					Err(format!(
						"Method not found: test.{}",

						command.trim_start_matches("test:")
					))
				})
			},

			// Download channel - routed through Download
			command if command.starts_with("download:") => {
				Download::route(&command, Arguments)
					.await
					.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// Terminal commands - routed through TerminalRouter
			command
				if command.starts_with("terminal:")

					|| command.starts_with("localPty:") =>
			{
				Terminal::TerminalRouter::route(
					RunTime.clone(),

					ApplicationHandle.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// Output channel commands - routed through OutputRouter
			command if command.starts_with("output:") => {
				Output::OutputRouter::route(
					ApplicationHandle.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// Text model + textFile commands - routed through ModelRouter
			command
				if command.starts_with("textFile:")

					|| command.starts_with("model:")

					|| command.starts_with("text:")

					|| command == Store::Vocabulary::IPC::Workspace_Open_Text_Document =>
			{
				Model::ModelRouter::route(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// Storage commands (additional)
			Store::Vocabulary::IPC::Storage_Delete => {
				call!(rt, "storage", Store::Vocabulary::IPC::Storage_Delete, StorageDelete, Arguments)
			},

			Store::Vocabulary::IPC::Storage_Keys => {
				dev_log!("storage", "{}", Store::Vocabulary::IPC::Storage_Keys);

				StorageKeys(RunTime.clone()).await
			},

			// Progress commands
			Store::Vocabulary::IPC::Progress_Begin => {
				call!(
					app,

					"progress",

					Store::Vocabulary::IPC::Progress_Begin,

					ProgressBegin,

					Arguments
				)
			},

			Store::Vocabulary::IPC::Progress_Report => {
				call!(
					app,

					"progress",

					Store::Vocabulary::IPC::Progress_Report,

					ProgressReport,

					Arguments
				)
			},

			Store::Vocabulary::IPC::Progress_End => {
				call!(app, "progress", Store::Vocabulary::IPC::Progress_End, ProgressEnd, Arguments)
			},

			// QuickInput commands
			Store::Vocabulary::IPC::Quick_Input_Show_Quick_Pick => {
				call!(
					rt,

					"quickinput",

					Store::Vocabulary::IPC::Quick_Input_Show_Quick_Pick,

					QuickInputShowQuickPick,

					Arguments
				)
			},

			Store::Vocabulary::IPC::Quick_Input_Show_Input_Box => {
				call!(
					rt,

					"quickinput",

					Store::Vocabulary::IPC::Quick_Input_Show_Input_Box,

					QuickInputShowInputBox,

					Arguments
				)
			},

			// Workspaces commands - routed through WorkSpacesRouter
			command if command.starts_with("workspaces:") => {
				Workspaces::WorkSpacesRouter::route(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// Extension host commands - routed through ExtensionHostRouter
			command
				if command.starts_with("extensionHostStarter:")

					|| command.starts_with("extensionhostdebugservice:")

					|| command == Store::Vocabulary::IPC::Cocoon_Extension_Host_Message =>
			{
				ExtensionHost::ExtensionHostRouter::route(
					RunTime.clone(),

					ApplicationHandle.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// Themes commands - routed through ThemesRouter
			command if command.starts_with("themes:") => {
				ThemesRoute(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// Search commands. Stock VS Code `SearchService` channel
			// uses `textSearch` / `fileSearch`; Mountain's Effect-TS
			// rail uses `findInFiles` / `findFiles`. Alias both.
			command if command.starts_with("search:") => {
				Search::SearchRouter::route(
					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// `workspace:find` (Wind swallow rule) and `workspace:findFiles`
			// (Grove's vscode.workspace.findFiles bridge) share the search
			// file-finder. Accept the positional include/exclude shape and the
			// `{ include, exclude }` object shape.
			"workspace:find" | "workspace:findFiles" => {
				let Object = Arguments
					.first()
					.and_then(Value::as_object)
					.map(|Object| {
						(
							Object.get("include").cloned(),

							Object.get("exclude").cloned(),
						)
					});

				let Effective = match Object {
					Some((Include, Exclude)) => vec![
						Include
							.filter(|Value| !Value.is_null())
							.unwrap_or_else(|| json!("**/*")),
						Exclude.unwrap_or(Value::Null),
					],

					None => {
						if Arguments.is_empty() {
							vec![json!("**/*")]
						} else {
							Arguments
						}
					},
				};

				SearchFindFiles(RunTime.clone(), Effective).await
			},

			// Decorations commands
			Store::Vocabulary::IPC::Decorations_Get => {
				call!(
					rt,

					"decorations",

					Store::Vocabulary::IPC::Decorations_Get,

					DecorationsGet,

					Arguments
				)
			},

			Store::Vocabulary::IPC::Decorations_Get_Many => {
				call!(
					rt,

					"decorations",

					Store::Vocabulary::IPC::Decorations_Get_Many,

					DecorationsGetMany,

					Arguments
				)
			},

			Store::Vocabulary::IPC::Decorations_Set => {
				call!(
					rt,

					"decorations",

					Store::Vocabulary::IPC::Decorations_Set,

					DecorationsSet,

					Arguments
				)
			},

			Store::Vocabulary::IPC::Decorations_Clear => {
				call!(
					rt,

					"decorations",

					Store::Vocabulary::IPC::Decorations_Clear,

					DecorationsClear,

					Arguments
				)
			},

			// WorkingCopy commands
			Store::Vocabulary::IPC::Working_Copy_Is_Dirty => {
				call!(
					rt,

					"workingcopy",

					Store::Vocabulary::IPC::Working_Copy_Is_Dirty,

					WorkingCopyIsDirty,

					Arguments
				)
			},

			Store::Vocabulary::IPC::Working_Copy_Set_Dirty => {
				call!(
					rt,

					"workingcopy",

					Store::Vocabulary::IPC::Working_Copy_Set_Dirty,

					WorkingCopySetDirty,

					Arguments
				)
			},

			Store::Vocabulary::IPC::Working_Copy_Get_All_Dirty => {
				dev_log!("workingcopy", "{}", Store::Vocabulary::IPC::Working_Copy_Get_All_Dirty);

				WorkingCopyGetAllDirty(RunTime.clone()).await
			},

			Store::Vocabulary::IPC::Working_Copy_Get_Dirty_Count => {
				dev_log!("workingcopy", "{}", Store::Vocabulary::IPC::Working_Copy_Get_Dirty_Count);

				WorkingCopyGetDirtyCount(RunTime.clone()).await
			},

			// Keybinding commands - routed through KeybindingRouter
			command if command.starts_with("keybinding:") => {
				KeybindingRoute(RunTime.clone(), &command, Arguments)
					.await
					.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// Label commands - routed through LabelRouter
			command if command.starts_with("label:") => {
				Label::route(RunTime.clone(), &command, Arguments)
					.await
					.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// Navigation history commands - routed through HistoryRouter
			command if command.starts_with("history:") => {
				History::route(
					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// Notification commands - routed through NotificationRouter
			command if command.starts_with("notification:") => {
				Notification::route(
					ApplicationHandle.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// Lifecycle commands - routed through LifecycleRouter
			command if command.starts_with("lifecycle:") => {
				Lifecycle::Router::route(
					RunTime.clone(),

					ApplicationHandle.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// Git commands - routed through GitRouter
			command if command.starts_with("git:") => {
				Git::Router::route(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// NativeHost commands - routed through NativeHostRouter
			command if command.starts_with("nativeHost:") => {
				NativeHost::Router::route(
					ApplicationHandle.clone(),

					RunTime.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// `nativeDialog:*` - the standalone dialog atoms (the same
			// implementations NativeHost delegates to).
			command if command.starts_with("nativeDialog:") => {
				match command {
					"nativeDialog:showOpenDialog" => {
						NativeDialog::ShowOpenDialog::Fn(
							ApplicationHandle.clone(),

							Arguments,
						)
						.await
					},

					"nativeDialog:parseDialogFilters" => {
						let Options = Arguments
							.first()
							.cloned()
							.unwrap_or(Value::Null);

						let Filters =
							NativeDialog::ParseDialogFilters::Fn(&Options);

						Ok(json!(Filters
							.into_iter()
							.map(|Filter| json!({
								"extensions": Filter.Extensions,
								"name": Filter.Name,
							}))
							.collect::<Vec<_>>()))
					},

					_ => Err(format!(
						"Method not found: nativeDialog.{}",

						command.trim_start_matches("nativeDialog:")
					)),
				}
			},

			// Extension lock commands - one exclusive lock per extension id
			// across every window (`IExtensionLockService`).
			command if command.starts_with("extensionLock:") => {
				ExtensionLock::Router::route(&command, Arguments)
					.await
					.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// Managed settings channels - the desktop workbench reads the
			// well-known managed-settings.json file and the OS-native policy
			// store through these.
			command
				if command.starts_with("nativeManagedSettings:")

					|| command.starts_with("fileManagedSettings:")

					|| command.starts_with("managedSettings:") =>
			{
				ManagedSettings::Router::route(&command, Arguments)
					.await
					.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// Configuration commands - routed through ConfigurationRouter
			// Also handles environment:get and workbench:getConfiguration
			command
				if command.starts_with("configuration:")

					|| command == Store::Vocabulary::IPC::Environment_Get
					|| command == Store::Vocabulary::IPC::Workbench_Get_Configuration =>
			{
				Configuration::Router::route(
					RunTime.clone(),

					ApplicationHandle.clone(),

					&command,

					Arguments,
				)
				.await
				.unwrap_or_else(|| Discard::Unhandled(&command))
			},

			// IPC status commands
			"mountain_get_status" => {
				let status = json!({
					"connected": true,
					"version": "1.0.0"
				});

				Ok(status)
			},

			"mountain_get_configuration" => {
				// Return the live effective configuration object: the merged
				// base, every open folder's workspaceFolder layer in index
				// order, and the in-memory `Memory` layer (shared read helper).
				let Config = crate::Environment::ConfigurationProvider::Loading::EffectiveConfigurationForRead(
					RunTime.Environment.as_ref(),

					None,
				)
				.await
				.unwrap_or_else(|_| {
					RunTime
						.Environment
						.ApplicationState
						.Configuration
						.GetGlobalConfiguration()
				});

				Ok(Config)
			},

			"mountain_get_services_status" => {
				let CocoonConnected =
					crate::Vine::Client::IsClientConnected::Fn("cocoon-main");

				Ok(json!({
					"cocoon": { "connected": CocoonConnected },
					"vine": { "running": true }
				}))
			},

			"mountain_get_state" => {
				let FolderCount = RunTime
					.Environment
					.ApplicationState
					.Workspace
					.GetWorkSpaceFolders()
					.len();

				Ok(json!({
					"workspace": { "folderCount": FolderCount },
					"activeDocument": RunTime.Environment.ApplicationState.Workspace.GetActiveDocumentURI()
				}))
			},

			// =====================================================================
			// File system command ALIASES
			// VS Code's DiskFileSystemProviderClient calls
			// readFile/writeFile/rename but Mountain's original handlers use
			// read/write/move.
			// =====================================================================
			Store::Vocabulary::IPC::File_Realpath => FileRealpath(Arguments).await,

			Store::Vocabulary::IPC::File_Open => FileOpenFd(Arguments).await,

			Store::Vocabulary::IPC::File_Close => FileCloseFd(Arguments).await,

			Store::Vocabulary::IPC::File_Clone_File => {
				FileCloneNative(RunTime.clone(), Arguments).await
			},

			// =====================================================================

			// Wind's `Files/Live.ts` calls `UserInterface.ShowOpenDialog` via
			// IPC and expects a bare `string[]` (file paths). The
			// `NativeShowOpenDialog` handler returns `{ canceled, filePaths }`.
			// Unwrap here so Wind's `Array.isArray(Result) ? Result : []`
			// finds the array rather than silently falling back to `[]`.
			// Wind's dialog redirects (`dialog:showOpenDialog`/`showOpenDialog`)
			// land on the same handler.
			"UserInterface.ShowOpenDialog"
			| "dialog:showOpenDialog"
			| "showOpenDialog" => {
				match NativeShowOpenDialog(ApplicationHandle.clone(), Arguments)
					.await
				{
					Ok(Response) => {
						let Paths = M!(Response
							|> Key("filePaths")
							|> Listed
							|> Map(|V| V.clone())
							|> Default);

						Ok(Value::Array(Paths))
					},

					Err(Error) => Err(Error),
				}
			},

			// Wind's `Files/Live.ts` calls `UserInterface.ShowSaveDialog` via
			// IPC and expects a bare path string (or undefined).
			// Wind's dialog redirects (`dialog:showSaveDialog`/`showSaveDialog`)
			// land on the same handler.
			"UserInterface.ShowSaveDialog"
			| "dialog:showSaveDialog"
			| "showSaveDialog" => {
				UserInterfaceShowSaveDialog(
					ApplicationHandle.clone(),

					Arguments,
				)
				.await
			},

			// VS Code's `IWindowsMainService.getWindowCount()` equivalent
			// for the renderer side. Land runs a single window; returning
			// 1 is accurate and avoids the "last window" guard in VS Code's
			// lifecycle service from suppressing quit prompts.
			Store::Vocabulary::IPC::Window_Get_Active_Window_Count => Ok(json!(1)),

			// `window:setTitle` - explicit title override from extensions
			// or the workbench title service.
			Store::Vocabulary::IPC::Window_Set_Title => {
				dev_log!("window", "{}", command);

				let Title = ArgString(&Arguments, 0);

				match Title.is_empty() {
					false => {
						match ApplicationHandle.get_webview_window("main") {
							Some(Win) => {
								let _ = Win.set_title(&Title);
							},

							None => {},
						}
					},

					true => {},
				}

				Discard::Ack(Reason::New("Window:TitleSet"))
			},

			// `window:setZoom` / `window:getZoom` - real native webview zoom
			// backed by Tauri's `WebviewWindow::set_zoom` and the workspace
			// `WindowStateDTO.ZoomLevel`. Literal wire names: the Common
			// Channel registry does not carry them yet; Wind's `webFrame`
			// calls these exact names and keeps the `--zoom-level` CSS
			// property as a browser fallback.
			"window:setZoom" => {
				dev_log!("window", "window:setZoom");

				NativeHost::WindowExtras::Set_Zoom(
					&ApplicationHandle,

					&RunTime,

					&Arguments,
				)
			},

			"window:getZoom" => {
				NativeHost::WindowExtras::Get_Zoom(&ApplicationHandle, &RunTime)
			},

			// Electron BrowserView management - not applicable under Tauri.
			// updateKeybindings/updateTheme/updateConfiguration forward the
			// payload to Sky so webview overlays receive live config updates.
			// openDevTools/closeDevTools are no-ops (devtools are native).
			Store::Vocabulary::IPC::Browser_View_Update_Keybindings => {
				use tauri::Emitter;

				let Payload = ArgVal(&Arguments, 0);

				let _ = ApplicationHandle
					.emit("sky://webview/keybindings-update", &Payload);

				Discard::Ack(Reason::New("BrowserView:KeybindingsForwarded"))
			},

			Store::Vocabulary::IPC::Browser_View_Update_Theme => {
				use tauri::Emitter;

				let Payload = ArgVal(&Arguments, 0);

				let _ = ApplicationHandle
					.emit("sky://webview/theme-update", &Payload);

				Discard::Ack(Reason::New("BrowserView:ThemeForwarded"))
			},

			Store::Vocabulary::IPC::Browser_View_Update_Configuration => {
				use tauri::Emitter;

				let Payload = ArgVal(&Arguments, 0);

				let _ = ApplicationHandle
					.emit("sky://webview/configuration-update", &Payload);

				Discard::Ack(Reason::New("BrowserView:ConfigurationForwarded"))
			},

			Store::Vocabulary::IPC::Browser_View_Open_Dev_Tools | Store::Vocabulary::IPC::Browser_View_Close_Dev_Tools => {
				Discard::Ack(Reason::New("BrowserView:DevToolsNoOp"))
			},

			Store::Vocabulary::IPC::Browser_View_Get_Browser_Views => Ok(serde_json::json!([])),

			// =====================================================================
			// Update service - release feed check; install stays the platform's job
			// =====================================================================
			"update:_getInitialState" => UpdateGetInitialState().await,

			Store::Vocabulary::IPC::Update_Is_Latest_Version => UpdateIsLatestVersion().await,

			Store::Vocabulary::IPC::Update_Check_For_Updates => UpdateCheckForUpdates().await,

			Store::Vocabulary::IPC::Update_Download_Update => UpdateDownloadUpdate().await,

			Store::Vocabulary::IPC::Update_Apply_Update => UpdateApplyUpdate().await,

			Store::Vocabulary::IPC::Update_Quit_And_Install => {
				UpdateQuitAndInstall(ApplicationHandle.clone()).await
			},

			"update:_applySpecificUpdate" => {
				UpdateApplySpecificUpdate(Arguments).await
			},

			// Internal-org and early-staging feed selection have no Land
			// backing feed (the public GitHub release feed is the only one),
			// so these stay documented no-op acks.
			"update:setEarlyStagingDefault"
			| "update:setInternalOrg" => Discard::Ack(Reason::New("Update:StubAck")),

			// =====================================================================
			// Menubar
			// =====================================================================
			// VS Code fires `updateMenubar` on every active-editor / dirty /
			// selection change - now handled in the high-frequency fast-path
			// (see the `if IsHighFrequencyCommand` block above). This fallback
			// only fires if the command somehow bypasses the fast-path.

			// =====================================================================
			// URL handler
			// =====================================================================
			Store::Vocabulary::IPC::Url_Register_External_Uri_Opener => {
				// Two accepted shapes:
				//   positional: [0] opener_id: String, [1] schemes: String |
				//     String[], [2] extension_id: String, [3] options?: Object
				//   object: { id | openerId, schemes, extensionId, options?,
				//     label?, priority? }
				let (
					OpenerID,

					SchemesValue,

					ExtensionIDValue,

					OptionsValue,

					LabelValue,
				) = match Arguments.first() {
					Some(Value::Object(Object)) => (
						Object
							.get("id")
							.or_else(|| Object.get("openerId"))
							.or_else(|| Object.get("openerID"))
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_owned(),

						Object
							.get("schemes")
							.cloned()
							.unwrap_or(Value::Null),

						Object
							.get("extensionId")
							.or_else(|| Object.get("extension"))
							.cloned()
							.unwrap_or(Value::Null),

						Object
							.get("options")
							.cloned()
							.unwrap_or(Value::Null),

						Object
							.get("label")
							.cloned()
							.unwrap_or(Value::Null),
					),

					_ => (
						Arguments
							.first()
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_owned(),

						Arguments
							.get(1)
							.cloned()
							.unwrap_or(Value::Null),

						Arguments
							.get(2)
							.cloned()
							.unwrap_or(Value::Null),

						Arguments
							.get(3)
							.cloned()
							.unwrap_or(Value::Null),

						Arguments
							.get(4)
							.cloned()
							.unwrap_or(Value::Null),
					),
				};

				let ExtensionID = match &ExtensionIDValue {
					Value::String(Text) => Text.clone(),

					Value::Object(Object) => Object
						.get("value")
						.or_else(|| Object.get("id"))
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_owned(),

					_ => String::new(),
				};

				let mut Schemes:Vec<String> = Vec::new();

				match &SchemesValue {
					Value::Array(Items) => {
						for Item in Items {
							if let Some(Text) = Item.as_str() {
								let Scheme = Text.trim().to_lowercase();

								if !Scheme.is_empty()

									&& !Schemes.contains(&Scheme)

								{
									Schemes.push(Scheme);
								}
							}
						}
					},

					Value::String(Text) => {
						let Scheme = Text.trim().to_lowercase();

						if !Scheme.is_empty() {
							Schemes.push(Scheme);
						}
					},

					_ => {},
				}

				let Label = match &LabelValue {
					Value::String(Text) => Text.clone(),

					_ => OptionsValue
						.get("label")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_owned(),
				};

				let Priority = OptionsValue
					.get("priority")
					.and_then(Value::as_i64)
					.or_else(|| {
						OptionsValue
							.get("priority")
							.and_then(Value::as_f64)
							.map(|Number| Number as i64)
					});

				let RegisteredAt = std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|Duration| Duration.as_millis() as u64)
					.unwrap_or(0);

				dev_log!(
					"url",

					"url:registerExternalUriOpener: id={} ext={} schemes={:?}",

					OpenerID,

					ExtensionID,

					Schemes
				);

				if !OpenerID.is_empty() {
					let State = &RunTime
						.Environment
						.ApplicationState
						.Feature
						.MainThread
						.Services;

					State.UriOpeners.Insert(
						OpenerID.clone(),

						json!({
							"extensionId": ExtensionID.clone(),
							"id": OpenerID.clone(),
							"kind": "externalUriOpener",
							"label": Label.clone(),
							"options": OptionsValue.clone(),
							"priority": Priority,
							"registeredAt": RegisteredAt,
							"schemes": Schemes.clone(),
							"source": "url:registerExternalUriOpener",
							"state": "Registered",
						}),
					);

					use crate::ApplicationState::State::FeatureState::State::ExternalURIOpenerRegistration;

					for Scheme in &Schemes {
						let _ = RunTime
							.Environment
							.ApplicationState
							.Feature
							.ExternalURIOpeners
							.insert(
								Scheme.to_string(),

								ExternalURIOpenerRegistration {
									Scheme:Scheme.to_string(),
									ExtensionID:ExtensionID.clone(),
									OpenerID:OpenerID.clone(),
								},
							);
					}
				}

				Discard::Ack(Reason::New("URL:OpenerRegistered"))
			},

			// =====================================================================
			// Encryption
			// =====================================================================
			Store::Vocabulary::IPC::Encryption_Encrypt => Encrypt(Arguments).await,

			Store::Vocabulary::IPC::Encryption_Decrypt => Decrypt(Arguments).await,

			// =====================================================================
			// Process introspection - Wind queries platform/arch/pid/memory
			// =====================================================================
			// VS Code's shared-process service calls these for diagnostics and
			// for the "About" dialog. Most values are also in
			// ISandboxConfiguration but Wind may request them independently
			// after boot.
			"process:createTunnel"
			| "process:startTunnel"
			| "process:setAddress"
			| "process:setTunnelInUse"
			| "process:destroyTunnel" => ProcessTunnel::Route(&command, &Arguments)
				.unwrap_or_else(|| Err(format!("Method not found: {command}"))),

			Store::Vocabulary::IPC::Process_Get_Platform => {
				Ok(json!(match std::env::consts::OS {
					"windows" => "win32",
					"macos" => "darwin",
					_ => "linux",
				}))
			},

			Store::Vocabulary::IPC::Process_Get_Arch => {
				Ok(json!(match std::env::consts::ARCH {
					"x86_64" => "x64",
					"aarch64" => "arm64",
					"x86" => "ia32",
					_ => "x64",
				}))
			},

			Store::Vocabulary::IPC::Process_Get_Pid => Ok(json!(std::process::id())),

			Store::Vocabulary::IPC::Process_Get_Exec_Path => {
				Ok(json!(
					M!(std::env::current_exe() |> Default)
						.to_string_lossy()
						.into_owned()
				))
			},

			Store::Vocabulary::IPC::Process_Get_Memory_Info => {
				// Electron's `process.getProcessMemoryInfo()` shape, in
				// KILOBYTES (VS Code's About/diagnostics panel multiplies
				// accordingly). Real resident-set numbers via sysinfo;
				// peak and private/shared splits aren't exposed by
				// sysinfo, so resident is reported for all three
				// resident-derived fields - close enough for the
				// diagnostics display this feeds.
				let ResidentKB = sysinfo::get_current_pid()
					.ok()
					.and_then(|PID| {
						let mut System = sysinfo::System::new().ok()?;

						System.refresh_processes(
							sysinfo::ProcessesToUpdate::Some(&[PID]),

							true,
						);

						System
							.process(PID)
							.map(|Process| Process.memory() / 1024)
					})
					.unwrap_or(0);

				Ok(json!({
					"workingSetSize": ResidentKB,
					"peakWorkingSetSize": ResidentKB,
					"privateBytes": ResidentKB,
					"sharedBytes": 0u64,
				}))
			},

			Store::Vocabulary::IPC::Process_Get_Cpu_Info => {
				// Return a single-entry array matching Node.js `os.cpus()`
				// shape.
				Ok(json!([{
					"model": format!("{} ({})", std::env::consts::ARCH, std::env::consts::OS),
					"speed": 0u32,
					"times": { "user": 0u64, "nice": 0u64, "sys": 0u64, "idle": 0u64, "irq": 0u64 },
				}]))
			},

			// Tree-view child lookup from the renderer side. Sends the
			// vanilla `ExtHostTreeViews.$getChildren` request to Cocoon;
			// the legacy typed gRPC `GetTreeChildren` handler was removed
			// (no RPC in `Vine.proto` reaches it). Invoked by the Wind/Sky
			// tree-view bridge so the UI can request children directly
			// without waiting for Cocoon to ask first. Delegated to atomic
			// handler.
			Store::Vocabulary::IPC::Tree_Get_Children => {
				TreeGetChildren(
					ApplicationHandle.clone(),

					RunTime.clone(),

					Arguments,
				)
				.await
			},

			// Workbench checkbox toggles (`onDidChangeCheckboxState`): mirror
			// `{ viewId, updates: [{ treeItemHandle, newState }] }` into
			// `ActiveTreeViews[viewId].CheckboxStates` and forward
			// `$treeView:checkboxChanged` to Cocoon (which calls
			// `ExtHostTreeViews.$changeCheckboxState`).
			"tree:checkboxChanged" | "tree.checkboxChanged" => {
				crate::IPC::WindServiceHandlers::TreeView::CheckboxChanged(
					ApplicationHandle.clone(),

					RunTime.clone(),

					Arguments,
				)
				.await
			},

			// `tree:hasResolve` asks the ext host whether the tree data provider
			// implements `resolveTreeItem` (`ExtHostTreeViews.$hasResolve`) and
			// mirrors the boolean into `ActiveTreeViews[viewId].HasResolve`.
			"tree:hasResolve" | "tree.hasResolve" => {
				crate::IPC::WindServiceHandlers::TreeView::HasResolve(
					ApplicationHandle.clone(),

					RunTime.clone(),

					Arguments,
				)
				.await
			},

			// `treeView.reveal(element)` - focus/expand a specific item in the
			// tree. Emits a Sky event that triggers
			// `IViewsService.openView(viewID)`.
			"tree.reveal" | Store::Vocabulary::IPC::Tree_Reveal => {
				use tauri::Emitter;

				let ViewID = ArgString(&Arguments, 0);

				let Handle = ArgString(&Arguments, 1);

				let Options = ArgVal(&Arguments, 2);

				dev_log!(
					"ipc",

					"tree.reveal viewId={} handle={}",

					ViewID,

					Handle
				);

				let _ = ApplicationHandle.emit(
					"sky://tree-view/reveal",

					json!({
						"viewId": ViewID,
						"handle": Handle,
						"options": Options,
					}),
				);

				Discard::Ack(Reason::New("Tree:RevealForwarded"))
			},

			// Tree view UI interaction events forwarded from Sky -> Mountain ->
			// Cocoon. Sky emits these when the VS Code workbench fires
			// treeView.onDidChangeSelection, onDidCollapseElement,
			// onDidExpandElement, onDidChangeVisibility.
			Store::Vocabulary::IPC::Tree_Selection_Changed
			| Store::Vocabulary::IPC::Tree_Collapse_Element
			| Store::Vocabulary::IPC::Tree_Expand_Element
			| Store::Vocabulary::IPC::Tree_Visibility_Changed => {
				let Payload = ArgVal(&Arguments, 0);

				let Method = match command.as_str() {
					Store::Vocabulary::IPC::Tree_Selection_Changed => "$treeView:selectionChanged",

					Store::Vocabulary::IPC::Tree_Collapse_Element => "$treeView:collapseElement",

					Store::Vocabulary::IPC::Tree_Expand_Element => "$treeView:expandElement",

					_ => "$treeView:visibilityChanged",
				};

				// Mirror visibility state into ApplicationState so native
				// queries (sky:replay-events, treeView.visible getter) read
				// the current value without a Cocoon round-trip.
				match command.as_str() {
					Store::Vocabulary::IPC::Tree_Visibility_Changed => {
						match (
							M!(Payload |> Key("viewId") |> Texted),

							M!(Payload |> Key("visible") |> Flagged),
						) {
							(Some(ViewID), Some(Visible)) => {
								RunTime
									.Environment
									.ApplicationState
									.Feature
									.TreeViews
									.SetVisible(ViewID, Visible);
							},

							_ => {},
						}
					},

					_ => {},
				}

				tokio::spawn(async move {
					match crate::Vine::Client::SendNotification::Fn(
						"cocoon-main".to_string(),

						Method.to_string(),

						Payload,
					)
					.await
					{
						Ok(()) => {},
						Err(E) => {
							dev_log!(
								"ipc",

								"warn: [tree] Cocoon notify {} failed: {:?}",

								Method,

								E
							)
						},
					}
				});

				Discard::Ack(Reason::New("Tree:EventForwarded"))
			},

			// SkyBridge event replay - delegated to atomic handler.
			"sky:replay-events" => {
				SkyReplayEvents(ApplicationHandle.clone(), RunTime.clone())
					.await
			},

			// `sky:comments:snapshot` - Sky's comment bridge asks for the full
			// current comment state on install and on `cel:services-ready` so
			// its mirror starts populated (`CommentLoaded` -> `Synced`). The
			// reply is `{ controllers, threads, activeThread }`, the same shape
			// as Sky's `__CEL_COMMENTS_SEED__`/`cel:comments:seed` seed, built
			// from `ServiceState.{CommentControllers,CommentThreads,
			// CommentingRanges}` by `CommentsProvider::CommentsSnapshot`.
			"sky:comments:snapshot" => Ok(
				crate::Environment::CommentsProvider::CommentsSnapshot(
					&RunTime.Environment,
				),
			),

			// `sky:notebook:closed` - Sky closed a notebook editor. Run the
			// MainThreadNotebooks close effect so the document, its editors
			// and its executions are evicted and the ext host receives the
			// removedDocuments/removedEditors delta.
			"sky:notebook:closed" => {
				let Direct = ArgStringOr(&Arguments, 0, "");

				let UriValue = if !Direct.is_empty() {
					json!(Direct)
				} else {
					Arguments
						.first()
						.and_then(|Item| Item.get("uri"))
						.cloned()
						.unwrap_or(Value::Null)
				};

				if !UriValue.is_null() {
					if let Err(Error) = crate::Track::Effect::CreateEffectForRequest::MainThread::MainThreadNotebooks::CloseNotebook(
						&RunTime,

						json!([{ "uri": UriValue }]),
					)
					.await
					{
						dev_log!(
							"ipc",

							"warn: sky:notebook:closed effect failed: {}",

							Error
						);
					}
				}

				Ok(json!(null))
			},

			// `sky:notebook:provideKernelSourceActions` - Sky asks Mountain to
			// pull the kernel source actions for one provider handle through
			// `ExtHostNotebookKernels$provideKernelSourceActions`; returns the
			// action DTO array and caches it in `Notebooks.KernelSourceActions`.
			"sky:notebook:provideKernelSourceActions" => {
				let Handle = ArgStringOr(&Arguments, 0, "");

				let Handle = if Handle.is_empty() {
					Arguments
						.first()
						.and_then(|Item| Item.get("handle"))
						.and_then(|Handle| {
							Handle.as_str().map(str::to_string).or_else(
								|| {
									Handle
										.as_u64()
										.map(|Each| Each.to_string())
								},
							)
						})
						.unwrap_or_default()
				} else {
					Handle
				};

				if Handle.is_empty() {
					Ok(json!([]))
				} else {
					crate::Track::Effect::CreateEffectForRequest::MainThread::MainThreadNotebooks::ProvideKernelSourceActions(
						&RunTime,

						&Handle,
					)
					.await
				}
			},

			// `sky:notebook:provideVariables` - Sky asks Mountain to pull
			// notebook variables for one kernel handle; the ext host streams
			// each variable back through `receiveVariable` and the reply
			// carries the variables received for the request.
			"sky:notebook:provideVariables" => {
				let Handle = ArgStringOr(&Arguments, 0, "");

				let RequestID = ArgStringOr(&Arguments, 1, "");

				let NotebookURI = Arguments
					.get(2)
					.cloned()
					.filter(|Value| !Value.is_null())
					.or_else(|| {
						Arguments
							.first()
							.and_then(|Item| {
								Item.get("notebookUri").cloned()
							})
					})
					.unwrap_or(Value::Null);

				let ParentID =
					Arguments.get(3).cloned().unwrap_or(Value::Null);

				let Kind = ArgStringOr(&Arguments, 4, "named");

				let Start = Arguments
					.get(5)
					.and_then(Value::as_u64)
					.unwrap_or(0);

				if Handle.is_empty()

					|| RequestID.is_empty()

					|| NotebookURI.is_null()

				{
					Ok(json!([]))
				} else {
					crate::Track::Effect::CreateEffectForRequest::MainThread::MainThreadNotebooks::ProvideVariables(
						&RunTime,

						&Handle,

						&RequestID,

						NotebookURI,

						ParentID,

						if Kind.is_empty() {
							"named"
						} else {
							Kind.as_str()
						},

						Start,
					)
					.await
				}
			},

			// `sky:notebook:postRendererMessage` - Sky's notebook renderer
			// posts a message to an extension; Mountain forwards it through
			// `ExtHostNotebookRenderers$postRendererMessage(editorId,
			// rendererId, message)`.
			"sky:notebook:postRendererMessage" => {
				let EditorID = ArgStringOr(&Arguments, 0, "");

				let RendererID = ArgStringOr(&Arguments, 1, "");

				let Message = ArgVal(&Arguments, 2);

				if EditorID.is_empty() && RendererID.is_empty() {
					Ok(json!(null))
				} else {
					crate::Track::Effect::CreateEffectForRequest::MainThread::MainThreadNotebooks::PostRendererMessage(
						&RunTime,

						&EditorID,

						&RendererID,

						Message,
					)
					.await
				}
			},

			// `sky:test:refresh` - Sky's Testing adapter asks Mountain to
			// refresh a test controller. `Testing::Trait::RefreshTestController`
			// records the reverse state, reverse-calls Cocoon
			// `test.refreshTests` and emits `sky://test/payload`; a native
			// (sidecar-less) controller reports an explicit unsupported state.
			"sky:test:refresh" => {
				let Direct = ArgStringOr(&Arguments, 0, "");

				let ControllerID = if Direct.is_empty() {
					Arguments
						.first()
						.and_then(|Item| Item.get("controllerId"))
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string()
				} else {
					Direct
				};

				if ControllerID.is_empty() {
					Err(
						"sky:test:refresh requires a controllerId".to_string()
					)
				} else {
					match Common::Testing::Trait::RefreshTestController(
						&*RunTime.Environment,

						ControllerID,
					)
					.await
					{
						Ok(_) => Ok(json!(true)),

						Err(Error) => {
							Err(format!("test refresh failed: {:?}", Error))
						},
					}
				}
			},

			// `editor.revealRange` - sky-side shortcut to scroll Monaco to a
			// range. Extensions can also call this via `Context.SendToMountain`
			// (gRPC Track Effect path). This IPC arm lets Wind call it directly
			// without gRPC.
			Store::Vocabulary::IPC::Editor_Reveal_Range | Store::Vocabulary::IPC::Window_Reveal_Range => {
				use tauri::Emitter;

				let Payload = ArgVal(&Arguments, 0);

				let _ = ApplicationHandle
					.emit("sky://editor/revealRange", &Payload);

				Discard::Ack(Reason::New("Editor:RevealRangeForwarded"))
			},

			// =====================================================================
			// Sky -> Mountain editor state pushes
			// =====================================================================

			// Sky pushes current selection whenever the user changes cursor
			// position. Mountain stores it and forwards to Cocoon so
			// `activeTextEditor.selection` and `onDidChangeTextEditorSelection`
			// stay live.
			"sky:editor:selectionChanged" => {
				let URI = M!(Arguments
					|> First
					|> Child("uri")
					|> Texted
					|> Default)
				.to_string();

				let Selections = M!(Arguments
					|> First
					|> Child("selections")
					|> Clone
					|> Or(Value::Array(Vec::new())));

				dev_log!("model", "[SelectionChanged] uri={}", URI);

				// Store on workspace state
				match URI.is_empty() {
					false => {
						RunTime
							.Environment
							.ApplicationState
							.Workspace
							.SetActiveDocumentURI(Some(URI.clone()))
					},

					true => {},
				}

				let ViewColumn = M!(Arguments
					|> First
					|> Child("viewColumn")
					|> Numbered
					|> Or(1));

				// Forward to Cocoon - include viewColumn so extensions
				// calling `activeTextEditor.viewColumn` see the correct
				// pane number in split-editor layouts.
				let Payload = json!({ "uri": URI, "selections": Selections, "viewColumn": ViewColumn });

				tokio::spawn(async move {
					tokio::spawn(async move {
						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),

							"window.didChangeTextEditorSelection".to_string(),

							Payload,
						)
						.await;
					});
				});

				Discard::Ack(Reason::New("Sky:SelectionForwarded"))
			},

			// Sky sends model content changes (debounced) so Cocoon's
			// DocumentContentCache stays in sync with what the user is typing.
			// This enables LSP-backed diagnostics, completions, hover to see
			// up-to-date content without waiting for a file save.
			//
			// Incremental `changes` / `batches` are preferred so a keystroke
			// burst does not ship the whole document; full `content` remains
			// accepted for first flushes and error fallbacks.
			"sky:model:contentChanged" => {
				let Payload = ArgVal(&Arguments, 0);

				let URI =
					M!(Payload |> Key("uri") |> Texted |> Or("") |> Genic);

				match URI.is_empty() {
					false => {
						let Version = M!(Payload
							|> Key("version")
							|> Signed
							|> Or(1));

						match ParseModelChangeBatches(&Payload, Version) {
							Some(Batches) => {
								let mut AppliedAny = false;

								let Tracked = RunTime
									.Environment
									.ApplicationState
									.Feature
									.Documents
									.OpenDocuments
									.update(URI.as_str(), |_, Document| {
										for (BatchVersion, Changes) in &Batches {
											let ZeroBased =
												ToZeroBasedModelChanges(Changes);

											match Document.ApplyChanges(
												*BatchVersion,
												&ZeroBased,

												true,
											) {
												Ok(crate::ApplicationState::DTO::DocumentStateDTO::ApplyOutcome::Applied) => {
													AppliedAny = true;
												}

												Ok(crate::ApplicationState::DTO::DocumentStateDTO::ApplyOutcome::Stale) => {
													dev_log!(
														"model",

														"warn: [sky:model:contentChanged] stale batch v{} for {}",

														BatchVersion,

														URI
													);
												}

												Err(Error) => {
													dev_log!(
														"model",

														"error: [sky:model:contentChanged] delta apply failed for {}: {:?}",

														URI,

														Error
													);
												}
											}
										}

										if AppliedAny {
											if Version > Document.Version {
												Document.Version = Version;
											}

											Document.IsDirty = true;
										}

										ContentChangedIsDirty(Some(&*Document))
									});

								let IsDirty = match Tracked {
									Some(IsDirty) => IsDirty,

									None => {
										// Mountain does not track this URI,
										// but Cocoon may; still forward.
										AppliedAny = true;

										ContentChangedIsDirty(None)
									},
								};

								match AppliedAny {
									true => {
										let Events:Vec<Value> = Batches
											.iter()
											.map(|(BatchVersion, Changes)| {
												json!([
													{ "external": URI.clone(), "$mid": 1 },

													ContentDeltaEventData(
														json!(Changes),

														*BatchVersion,
														IsDirty
													)
												])
											})
											.collect();

										tokio::spawn(async move {
											// Send in order: later batches'
											// ranges assume earlier ones
											// applied to Cocoon's model.
											for Event in Events {
												let _ = crate::Vine::Client::SendNotification::Fn(
													"cocoon-main".to_string(),

													"$acceptModelChanged".to_string(),

													Event
												)
												.await;
											}
										});
									}

									false => {
										dev_log!(
											"model",

											"warn: [sky:model:contentChanged] ignored stale delta for {} at version {}",

											URI,

											Version
										);
									},
								}
							}

							None => {
								let Content = M!(Payload
									|> Key("content")
									|> Texted
									|> Or("")
									|> Genic);

								// Update in-memory document state. The dirty flag
								// Cocoon is told comes from that state, not a
								// literal.
								let IsDirty = RunTime
									.Environment
									.ApplicationState
									.Feature
									.Documents
									.OpenDocuments
									.update(URI.as_str(), |_, Document| {
										Document.Version = Version;

										Document.Lines.clear();

										Document.Lines.extend(
											Content.lines().map(str::to_owned),
										);

										Document.IsDirty = true;

										ContentChangedIsDirty(Some(&*Document))
									})
									.unwrap_or_else(|| {
										ContentChangedIsDirty(None)
									});

								// Notify Cocoon so onDidChangeTextDocument fires in
								// extensions.
								let Payload2 = json!([
									{ "external": URI.clone(), "$mid": 1 },

									ContentReplacedEventData(
										&Content,

										Version,

										IsDirty
									)
								]);

								tokio::spawn(async move {
									let _ = crate::Vine::Client::SendNotification::Fn(
										"cocoon-main".to_string(),

										"$acceptModelChanged".to_string(),

										Payload2
									)
									.await;
								});
							},
						}
					},

					true => {},
				}

				Discard::Ack(Reason::New("Sky:ModelContentForwarded"))
			},

			"sky:editor:activeChanged" => {
				use tauri::Emitter;

				let Payload = ArgVal(&Arguments, 0);

				let URI =
					M!(Payload |> Key("uri") |> Texted |> Or("") |> Genic);

				dev_log!("model", "[ActiveEditorChanged] uri={}", URI);

				match URI.is_empty() {
					false => {
						RunTime
							.Environment
							.ApplicationState
							.Workspace
							.SetActiveDocumentURI(Some(URI.clone()))
					},

					true => {},
				}

				// Canonical renderer event (SkyEvent.EditorActiveChanged)
				// so Wind's Editor layer tracks the
				// active editor.
				let _ = ApplicationHandle
					.emit("sky://editor/active-changed", Payload.clone());

				tokio::spawn(async move {
					tokio::spawn(async move {
						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),

							"window.didChangeActiveTextEditor".to_string(),

							Payload,
						)
						.await;
					});
				});

				// Fire onLanguage:<id> activation event for the newly
				// active editor so extensions that gate on the language
				// type (e.g. Rust Analyzer, ESLint, Prettier) activate
				// without needing an explicit `$activateByEvent` call from
				// the workbench. The languageID is looked up from the
				// in-memory document registry; unknown URIs are skipped.
				match URI.is_empty() {
					false => {
						match RunTime
							.Environment
							.ApplicationState
							.Feature
							.Documents
							.Get(&URI)
							.map(|Document| Document.LanguageIdentifier.clone())

						{
							Some(LanguageID) => {
								match LanguageID.is_empty()

									|| LanguageID == "plaintext"
								{
									true => {},

									false => {
										dev_log!(
											"extensions",

											"onLanguage:{} activation for \
											 uri={}",
											LanguageID,

											URI
										);

										let _ = crate::Vine::Client::SendNotification::Fn(
												"cocoon-main".to_string(),

												"$activateByEvent".to_string(),

												json!({ "activationEvent": format!("onLanguage:{}", LanguageID) }),
											)
											.await;
									},
								}
							},

							None => {},
						}
					},

					true => {},
				}

				Discard::Ack(Reason::New("Sky:ActiveEditorForwarded"))
			},

			// Sky-detected visible-editors change. Forwarded by
			// `Bridge/InstallEditorOperations.ts` whenever
			// `IEditorService.onDidVisibleEditorsChange` fires. Payload:
			// `{ uris: string[] }` (the URIs of editors currently visible
			// in any group). Mountain fans to Cocoon as
			// `$acceptVisibleEditorsChanged` so
			// `vscode.window.onDidChangeVisibleTextEditors` subscribers
			// receive the change. Without this, linters that clear
			// diagnostics on close (rust-analyzer, ESLint) leave stale
			// markers when the user navigates between files.
			"sky:editor:visibleChanged" => {
				let Payload = ArgVal(&Arguments, 0);

				tokio::spawn(async move {
					tokio::spawn(async move {
						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),

							"$acceptVisibleEditorsChanged".to_string(),

							Payload,
						)
						.await;
					});
				});

				Discard::Ack(Reason::New("Sky:VisibleEditorsForwarded"))
			},

			// Sky-detected tab-model snapshot. Forwarded whenever any
			// `IEditorGroupsService` group's model mutates (open / close /
			// move / activate / pin / dirty / split). Payload: `{ groups: [{
			// id, isActive, viewColumn, tabs: [{ id, label, uri, isActive,
			// isDirty, isPinned, isPreview, input }] }] }` (`viewColumn`
			// 1-based; `input` is the vanilla `AnyInputDto` descriptor).
			// Mountain normalizes it and diffs it against the mirrored tab
			// model: tab changes become `$acceptTabOperation` (open / close /
			// move / update per tab, ext-host `onDidChangeTabs`), group-level
			// changes become `$acceptTabGroupUpdate` for the changed group
			// only (ext-host `onDidChangeTabGroups`), and only a group-set or
			// order change (or the first snapshot) sends the full
			// `$acceptTabsChanged` resync. The mirror in
			// `Feature.MainThread.Editors` keeps stable tab ids shared with
			// `closeTab`/`closeGroup`/`moveTab`. A tab already dropped from the
			// mirror by `closeTab`/`closeGroup` is not closed again here: a
			// matching snapshot emits no operation, while a workbench veto
			// (the tab still present) re-opens it with `TAB_OPEN`.
			"sky:editor:tabsChanged" => {
				let Payload = ArgVal(&Arguments, 0);

				let Groups = NormalizeSkyTabGroups(&Payload);

				let State = &RunTime
					.Environment
					.ApplicationState
					.Feature
					.MainThread
					.Editors;

				let Notifications = ApplySkyTabSnapshot(State, &Groups);

				tokio::spawn(async move {
					tokio::spawn(async move {
						for (Method, Body) in Notifications {
							let _ = crate::Vine::Client::SendNotification::Fn(
								"cocoon-main".to_string(),

								Method,

								Body,
							)
							.await;
						}
					});
				});

				Discard::Ack(Reason::New("Sky:TabsForwarded"))
			},

			// Monaco scroll-driven visible-range change. Sky debounces
			// to ~60 ms before forwarding. Payload: `{ uri, viewColumn,
			// visibleRanges }`. Fans to Cocoon as
			// `$acceptVisibleRangesChanged` so
			// `vscode.window.onDidChangeTextEditorVisibleRanges`
			// subscribers (code lens, lazy-load gutter contributions)
			// see scroll changes without the workbench-level event
			// loop.
			"sky:editor:visibleRangesChanged" => {
				let Payload = ArgVal(&Arguments, 0);

				tokio::spawn(async move {
					tokio::spawn(async move {
						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),

							"$acceptVisibleRangesChanged".to_string(),

							Payload,
						)
						.await;
					});
				});

				Discard::Ack(Reason::New("Sky:VisibleRangesForwarded"))
			},

			// Monaco config-driven editor-option change (tab size,
			// insert-spaces, word-wrap, line numbers, etc.). Sky
			// forwards the resolved option set. Fans to Cocoon as
			// `$acceptTextEditorOptionsChanged` so
			// `vscode.window.onDidChangeTextEditorOptions` subscribers
			// fire. Most extensions only care about tab-size /
			// insert-spaces; the full Monaco change-set is included
			// so future consumers can read whatever they need.
			"sky:editor:optionsChanged" => {
				let Payload = ArgVal(&Arguments, 0);

				tokio::spawn(async move {
					tokio::spawn(async move {
						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),

							"$acceptTextEditorOptionsChanged".to_string(),

							Payload,
						)
						.await;
					});
				});

				Discard::Ack(Reason::New("Sky:OptionsForwarded"))
			},

			// `sky:editor:diffInformationChanged` - Sky detects when the
			// active editor pane is a diff editor and Monaco's
			// `onDidUpdateDiff` fires. Payload:
			//   `{ modifiedUri, originalUri, changes: LineChange[] }`.
			// Fans to Cocoon as `$acceptTextEditorDiffInformationChanged`
			// so subscribers of
			// `vscode.window.onDidChangeTextEditorDiffInformation` fire.
			"sky:editor:diffInformationChanged" => {
				let Payload = ArgVal(&Arguments, 0);

				// Also feed quick-diff diff-information providers: every
				// `createSourceControlDiffInformation` handle remembered in
				// `Editors.DiffInformation` whose resource matches the diff
				// editor's modified URI receives
				// `ExtHostQuickDiff$acceptSourceControlDiffInformation`.
				let ModifiedText = Payload
					.get("modifiedUri")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let mut QuickDiffNotifications:Vec<(String, Value)> = Vec::new();

				if !ModifiedText.is_empty() {
					let State = &RunTime
						.Environment
						.ApplicationState
						.Feature
						.MainThread
						.Editors;

					let RawChanges = Payload
						.get("changes")
						.and_then(Value::as_array)
						.cloned()
						.unwrap_or_default();

					// Monaco `LineChange` (inclusive end line, 0 for an empty
					// side) -> `ITextEditorChange` 4-tuple (exclusive end).
					let Changes:Vec<Value> = RawChanges
						.iter()
						.map(|Change| {
							let OriginalStart = Change
								.get("originalStartLineNumber")
								.and_then(Value::as_u64)
								.unwrap_or(0) as i64;

							let OriginalEnd = Change
								.get("originalEndLineNumber")
								.and_then(Value::as_u64)
								.unwrap_or(0) as i64;

							let ModifiedStart = Change
								.get("modifiedStartLineNumber")
								.and_then(Value::as_u64)
								.unwrap_or(0) as i64;

							let ModifiedEnd = Change
								.get("modifiedEndLineNumber")
								.and_then(Value::as_u64)
								.unwrap_or(0) as i64;

							let OriginalEndExclusive = if OriginalEnd >= OriginalStart
							{
								OriginalEnd + 1
							} else {
								OriginalStart
							};

							let ModifiedEndExclusive = if ModifiedEnd >= ModifiedStart
							{
								ModifiedEnd + 1
							} else {
								ModifiedStart
							};

							json!([
								OriginalStart,

								OriginalEndExclusive,

								ModifiedStart,

								ModifiedEndExclusive
							])
						})
						.collect();

					let Original = Payload
						.get("originalUri")
						.cloned()
						.unwrap_or(Value::Null);

					let Modified = Payload
						.get("modifiedUri")
						.cloned()
						.unwrap_or(Value::Null);

					let DocumentVersion = Payload
						.get("documentVersion")
						.and_then(Value::as_u64)
						.unwrap_or(0);

					for Key in State.DiffInformation.Keys() {
						if !Key.starts_with("quickDiff:") {
							continue;
						}

						let Some(Entry) = State.DiffInformation.Get(&Key) else {
							continue;
						};

						let ResourceText = match Entry.get("uri") {
							Some(Value::String(Text)) => Text.clone(),

							Some(Value::Object(Object)) => Object
								.get("external")
								.or_else(|| Object.get("path"))
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string(),

							_ => String::new(),
						};

						if ResourceText.is_empty()

							|| (!ModifiedText.ends_with(&ResourceText)
								&& ResourceText != ModifiedText)

						{
							continue;
						}

						let Handle = Entry
							.get("handle")
							.and_then(Value::as_u64)
							.unwrap_or(0);

						QuickDiffNotifications.push((
							"ExtHostQuickDiff$acceptSourceControlDiffInformation"
								.to_string(),

							json!([
								Handle,

								{
									"changes": Changes.clone(),
									"documentVersion": DocumentVersion,
									"modified": Modified.clone(),
									"original": Original.clone(),
								}
							]),
						));
					}
				}

				tokio::spawn(async move {
					tokio::spawn(async move {
						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),

							"$acceptTextEditorDiffInformationChanged"
								.to_string(),

							Payload,
						)
						.await;

						for (Method, Params) in QuickDiffNotifications {
							let _ = crate::Vine::Client::SendNotification::Fn(
								"cocoon-main".to_string(),

								Method,

								Params,
							)
							.await;
						}
					});
				});

				Discard::Ack(Reason::New("Sky:DiffInformationForwarded"))
			},

			// `sky:editor:viewColumnChanged` - Sky detects when an editor
			// is moved between editor groups (split-view shuffle,
			// drag-and-drop tab, `View: Move Editor to Group`) via
			// per-group `onDidMoveEditor`. Payload: `{ uri, viewColumn }`
			// where viewColumn is 1-based. Fans to Cocoon as
			// `$acceptTextEditorViewColumnChanged` so subscribers of
			// `vscode.window.onDidChangeTextEditorViewColumn` fire.
			"sky:editor:viewColumnChanged" => {
				let Payload = ArgVal(&Arguments, 0);

				tokio::spawn(async move {
					tokio::spawn(async move {
						let _ = crate::Vine::Client::SendNotification::Fn(
							"cocoon-main".to_string(),

							"$acceptTextEditorViewColumnChanged".to_string(),

							Payload,
						)
						.await;
					});
				});

				Discard::Ack(Reason::New("Sky:ViewColumnForwarded"))
			},

			// =====================================================================
			// Language features (Mountain provider registry)
			// =====================================================================
			// Inline completions and cancellation use Mountain's native
			// provider registry. The remaining provider calls
			// (`language:provide*` / `language:prepareRename`) are routed by
			// `LanguageFeatures::Route` below through the same registry;
			// hierarchy calls still forward to Cocoon. Sky Bridge inline
			// completion request: Sky's Monaco InlineCompletionsProvider
			// calls this when the editor requests ghost text for a cursor
			// position. Uses the public LanguageFeatureProviderRegistry trait
			// to call the same pipeline as Mountain's own gRPC
			// ProvideInlineCompletionItems handler.
			Store::Vocabulary::IPC::Language_Provide_Inline_Completions => {
				let Payload = ArgVal(&Arguments, 0);

				let URIStr =
					M!(Payload |> Key("uri") |> Texted |> Or("") |> Genic);

				match URIStr.is_empty() {
					true => Ok(json!({ "items": [] })),

					false => {
						let Line = M!(Payload
							|> Key("position")
							|> Child("line")
							|> Numbered
							|> Default)

							as i64;

						let Character = M!(Payload
							|> Key("position")
							|> Child("character")
							|> Numbered
							|> Default)

							as i64;

						let Context = M!(Payload
							|> Key("context")
							|> Clone
							|> Or(json!({ "triggerKind": 0 })));

						match url::Url::parse(&URIStr) {
							Ok(URI) => {
								let Position = Position::Struct {
									LineNumber:Line as u32,

									Column:Character as u32,
								};

								match RunTime
									.Environment
									.ProvideInlineCompletionItems(
										URI, Position, Context,
									)
									.await
								{
									Ok(Some(Result)) => {
										// Forward the whole annotated reply so Sky
										// receives the list-level `pid`, `commands`,
										// `enableForwardStability`,
										// `suppressSuggestions` and `_providerHandle`
										// fields, not only the items.
										Ok(match Result {
											Value::Object(_) => Result,

											Value::Array(Items) => {
												json!({ "items": Items })
											},

											_ => json!({ "items": [] }),
										})
									},

									Ok(None) => Ok(json!({ "items": [] })),

									Err(Error) => {
										dev_log!(
											"ipc",

											"warn: language:\
											 provideInlineCompletions error: \
											 {}",
											Error
										);

										Ok(json!({ "items": [] }))
									},
								}
							},

							Err(_) => Ok(json!({ "items": [] })),
						}
					},
				}
			},

			// Renderer-side cancellation: Wind/Sky sends a request id when
			// the user types away or scrolls, so Mountain flips the
			// matching watch sender to cancel the in-flight provider
			// forward instead of computing a result nobody is waiting for.
			Store::Vocabulary::IPC::Language_Cancel_Request => {
				let RequestID = M!(Arguments
					|> First
					|> Child("requestId")
					|> Texted
					|> Default);

				dev_log!("language", "[cancelRequest] requestId={}", RequestID);

				match RequestID.is_empty() {
					false => {
						match RunTime
							.Environment
							.ApplicationState
							.Feature
							.LanguageProviderCancellations
							.remove(RequestID)

						{
							Some(Sender) => {
								let _ = Sender.send(true);

								dev_log!(
									"language",

									"[cancelRequest] cancelled requestId={}",

									RequestID
								);
							},

							None => {
								dev_log!(
									"language",

									"[cancelRequest] requestId={} not found",

									RequestID
								);
							},
						}
					},

					true => {},
				}

				Discard::Ack(Reason::New("Language:CancellationAcknowledged"))
			},

			Store::Vocabulary::IPC::Language_Get_Languages | Store::Vocabulary::IPC::Languages_Get_Languages => {
				// Builtin baseline merged with every
				// `contributes.languages` id from the
				// scanned extensions, so the language picker /
				// `vscode.languages.getLanguages()` reflects what's
				// actually installed instead of a
				// frozen 14-entry list.
				let mut Languages:Vec<String> = [
					"plaintext",

					"typescript",

					"javascript",

					"rust",

					"python",

					"go",

					"java",

					"cpp",

					"c",

					"html",

					"css",

					"json",

					"yaml",

					"markdown",
				]
				.iter()
				.map(|S| (*S).to_string())
				.collect();

				let Extensions = RunTime
					.Environment
					.ApplicationState
					.Extension
					.ScannedExtensions
					.ScannedExtensions
					.range_cloned::<String, _>(..)
					.collect::<HashMap<_, _>>();

				for Extension in Extensions.values() {
					match Extension
						.Contributes
						.as_ref()
						.and_then(|C| M!(C |> Key("languages") |> Listed))

					{
						Some(Contributed) => {
							for Entry in Contributed {
								match M!(Entry |> Key("id") |> Texted) {
									Some(ID) => {
										Languages.push(ID.to_string());
									},

									None => {},
								}
							}
						},

						None => {},
					}
				}

				Languages.sort();

				Languages.dedup();

				Ok(json!(Languages))
			},

			Store::Vocabulary::IPC::Languages_Get_All => {
				dev_log!("extensions", "languages: {} (→ Cocoon)", command);

				let Payload =
					Arguments.into_iter().next().unwrap_or(Value::Null);

				// Skip the 3-second blocking wait at boot. If Cocoon isn't
				// connected yet, return an empty fallback immediately so
				// the tokenizer doesn't stall the
				// worker for up to 3 s on first
				// editor open. The workbench retries on the next keystroke.
				// NOTE: must be an if/else expression, not `return
				// Ok(...)`. A bare `return` inside this
				// match arm exits the enclosing
				// async block (not just the arm), changing the block's
				// inferred return type from `()` to
				// `Result<Value, _>` and breaking
				// Scheduler::Submit's Output = () bound.
				if !crate::Vine::Client::IsClientConnected::Fn("cocoon-main") {
					Ok(Value::Array(Vec::new()))
				} else {
					Ok(crate::Vine::Client::SendRequest::Fn(
						"cocoon-main",

						command.clone(),

						Payload,

						5_000,
					)
					.await
					.unwrap_or(Value::Array(Vec::new())))
				}
			},

			// `languages:getEncodedLanguageId` is answered natively from the
			// same sorted language list `Languages.GetAll` exposes, so the
			// renderer always receives a numeric id instead of the empty-array
			// Cocoon fallback.
			Store::Vocabulary::IPC::Languages_Get_Encoded_Language_Id => {
				let Payload = ArgVal(&Arguments, 0);

				let LanguageID = match &Payload {
					Value::String(Text) => Text.clone(),

					Value::Object(Object) => Object
						.get("languageId")
						.or_else(|| Object.get("language"))
						.or_else(|| Object.get("id"))
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string(),

					_ => String::new(),
				};

				RunTime
					.Environment
					.GetEncodedLanguageID(LanguageID)
					.await
					.map(|Encoded| json!(Encoded))
					.map_err(|Error| Error.to_string())
			},

			// =====================================================================
			// Sky language-feature bridge - provider trait dispatch
			// =====================================================================
			// Monaco language-feature providers registered by
			// `Sky/Bridge/InstallLanguageFeatures.ts` call these channels.
			// Each one resolves the registered Cocoon provider handle and
			// forwards through `Environment::LanguageFeatureProvider`; the
			// handler binds the payload's request id for
			// `language:cancelRequest`.
			command if LanguageFeatures::Matches(command) => {
				LanguageFeatures::Route(RunTime.clone(), command, &Arguments)
					.await
			},

			// =====================================================================
			// Call hierarchy - forward to Cocoon's LanguageProviderRegistry
			// =====================================================================
			// VS Code calls these when the user invokes "Show Call Hierarchy"
			// (Shift+Alt+H). The extension host registers providers via
			// `vscode.languages.registerCallHierarchyProvider`; Cocoon's
			// LanguageProviderRegistry routes each request to the correct
			// extension. Mountain's gRPC handlers exist but are thin shims;
			// the authoritative implementation lives in the extension host.
			Store::Vocabulary::IPC::Language_Prepare_Call_Hierarchy
			| Store::Vocabulary::IPC::Language_Provide_Call_Hierarchy_Incoming_Calls
			| Store::Vocabulary::IPC::Language_Provide_Call_Hierarchy_Outgoing_Calls => {
				forward_to_cocoon!("language", command, Arguments)
			},

			// =====================================================================
			// Type hierarchy - forward to Cocoon's LanguageProviderRegistry
			// =====================================================================
			Store::Vocabulary::IPC::Language_Prepare_Type_Hierarchy
			| Store::Vocabulary::IPC::Language_Provide_Type_Hierarchy_Supertypes
			| Store::Vocabulary::IPC::Language_Provide_Type_Hierarchy_Subtypes => {
				forward_to_cocoon!("language", command, Arguments)
			},

			// =====================================================================
			// Linked editing ranges - forward to Cocoon
			// =====================================================================
			Store::Vocabulary::IPC::Language_Provide_Linked_Editing_Ranges => {
				forward_to_cocoon!("language", command, Arguments)
			},

			// =====================================================================
			// SCM - Mountain-native reads; mutations forwarded to Cocoon
			// =====================================================================

			// Returns the serialized list of all registered SCM providers
			// directly from ApplicationState, avoiding a Cocoon round-trip.
			Store::Vocabulary::IPC::Scm_Get_Source_Controls => {
				let Providers:Vec<_> = RunTime
					.Environment
					.ApplicationState
					.Feature
					.Markers
					.SourceControlManagementProviders
					.range_cloned::<u64, _>(..)
					.map(|(_, Provider)| Provider)
					.collect();

				Ok(json!(Providers))
			},

			// Records the active provider handle in ApplicationState so
			// sky:replay-events and future Mountain-native SCM queries can
			// surface the current focus without a Cocoon round-trip.
			Store::Vocabulary::IPC::Scm_Set_Active_Provider => {
				use std::sync::atomic::Ordering as AtomicOrdering;

				let Handle = ArgU64(&Arguments, 0) as u32;

				RunTime
					.Environment
					.ApplicationState
					.Feature
					.Markers
					.ActiveSourceControlManagementProvider
					.store(Handle, AtomicOrdering::Relaxed);

				dev_log!("scm", "scm:setActiveProvider handle={}", Handle);

				Discard::Ack(Reason::New("SCM:ActiveProviderSet"))
			},

			Store::Vocabulary::IPC::Scm_Create_Source_Control => {
				forward_to_cocoon!("scm", command, Arguments)
			},

			// =====================================================================
			// Debug - Mountain-native pre-processing + Cocoon forward
			// =====================================================================

			// `debug:startDebugging`: call DebugProvider::StartDebugging
			// (via the Debug.Start effect) to register the session and
			// optionally spawn the DAP adapter before forwarding to
			// Cocoon so vscode.debug extension listeners see a live
			// session.
			Store::Vocabulary::IPC::Debug_Start_Debugging => {
				let _ = TierDebug;

				let FolderURIStr = ArgStringOr(&Arguments, 0, "");

				let Config = ArgVal(&Arguments, 1);

				let DebugStartParams = json!([FolderURIStr, Config]);

				let StartEffect = crate::Track::Effect::CreateEffectForRequest::Debug::CreateEffect::<tauri::Wry>(
						"Debug.Start",

						DebugStartParams,
					);

				match StartEffect {
					Some(EffectResult) => {
						match EffectResult {
							Ok(task) => {
								match task(RunTime.clone()).await {
									Ok(_) => {},

									Err(e) => {
										dev_log!(
											"exthost",

											"warn: debug:startDebugging \
											 effect failed: {}",
											e
										)
									},
								}
							},

							Err(e) => {
								dev_log!(
									"exthost",

									"warn: debug:startDebugging effect build \
									 error: {}",
									e
								);
							},
						}
					},

					None => {},
				}

				forward_to_cocoon!("debug", command, Arguments)
			},

			// `debug:addBreakpoints`: store in ApplicationState and emit
			// sky://debug/breakpointsChanged for renderer decorations,
			// then forward to Cocoon for onDidChangeBreakpoints.
			Store::Vocabulary::IPC::Debug_Add_Breakpoints => {
				let _ = TierDebug;

				match Arguments.first() {
					Some(serde_json::Value::Array(RawBreakpoints)) => {
						let Entries:Vec<
								crate::ApplicationState::State::FeatureState::Debug::BreakpointEntry,

							> = crate::IPC::WindServiceHandlers::Debug::BreakpointEntries(
								RawBreakpoints,
							);

						match Entries.is_empty() {
							false => {
								RunTime
									.Environment
									.ApplicationState
									.Feature
									.Debug
									.AddBreakpoints(Entries);

								let _ = ApplicationHandle.emit(
									"sky://debug/breakpointsChanged",

									json!({
										"added": RawBreakpoints,
										"removed": [],
										"changed": [],
									}),
								);
							},

							true => {},
						}
					},

					_ => {},
				}

				forward_to_cocoon!("debug", command, Arguments)
			},

			// `debug:getBreakpoints`: served from Mountain's local store;
			// no Cocoon round-trip needed.
			Store::Vocabulary::IPC::Debug_Get_Breakpoints => {
				let _ = TierDebug;

				let Bps = RunTime
					.Environment
					.ApplicationState
					.Feature
					.Debug
					.GetBreakpoints();

				Ok(json!(Bps))
			},

			// `debug:removeBreakpoints`: evict from local store and emit
			// change event, then forward to Cocoon.
			Store::Vocabulary::IPC::Debug_Remove_Breakpoints => {
				let _ = TierDebug;

				match Arguments.first() {
					Some(serde_json::Value::Array(RawIDs)) => {
						let IDs:Vec<String> = RawIDs
							.iter()
							.filter_map(|V| V.as_str().map(str::to_string))
							.collect();

						match IDs.is_empty() {
							false => {
								RunTime
									.Environment
									.ApplicationState
									.Feature
									.Debug
									.RemoveBreakpoints(&IDs);

								let _ = ApplicationHandle.emit(
									"sky://debug/breakpointsChanged",

									json!({
										"added": [],
										"removed": RawIDs,
										"changed": [],
									}),
								);
							},

							true => {},
						}
					},

					_ => {},
				}

				forward_to_cocoon!("debug", command, Arguments)
			},

			// `debug:stopDebugging`: tear the session down in Mountain (DAP
			// `disconnect`, unregister, Cocoon termination notice,
			// `sky://debug/sessionEnd`) via the Debug.Stop effect before
			// forwarding to Cocoon, mirroring `Debug_Start_Debugging`.
			Store::Vocabulary::IPC::Debug_Stop_Debugging => {
				let _ = TierDebug;

				let SessionID = ArgStringOr(&Arguments, 0, "");

				let StopEffect =
					crate::Track::Effect::CreateEffectForRequest::Debug::CreateEffect::<tauri::Wry>(
						"Debug.Stop",

						json!([SessionID]),
					);

				match StopEffect {
					Some(EffectResult) => {
						match EffectResult {
							Ok(task) => {
								match task(RunTime.clone()).await {
									Ok(_) => {},

									Err(e) => {
										dev_log!(
											"exthost",

											"warn: debug:stopDebugging \
										 effect failed: {}",
											e
										)
									},
								}
							},

							Err(e) => {
								dev_log!(
									"exthost",

									"warn: debug:stopDebugging effect build \
									 error: {}",
									e
								);
							},
						}
					},

					None => {},
				}

				forward_to_cocoon!("debug", command, Arguments)
			},

			Store::Vocabulary::IPC::Debug_Get_Sessions => {
				let _ = TierDebug;

				forward_to_cocoon!("debug", command, Arguments)
			},

			// =====================================================================
			// Tasks - forward to Cocoon's vscode.tasks namespace
			// =====================================================================
			Store::Vocabulary::IPC::Tasks_Execute_Task | Store::Vocabulary::IPC::Tasks_Get_Tasks => {
				forward_to_cocoon!("tasks", command, Arguments)
			},

			// Look up an active task execution by run-ID from the
			// in-process registry. Returns the stored definition JSON
			// or null if the ID is unknown (task already ended or never
			// started via Mountain's gRPC path).
			Store::Vocabulary::IPC::Tasks_Get_Task_Execution => {
				let ID = ArgU64(&Arguments, 0);

				let Result =
					RunTime.Environment.ApplicationState.Feature.Tasks.Get(ID);

				Ok(Result.unwrap_or(Value::Null))
			},

			// =====================================================================
			// Authentication - forward to Cocoon's vscode.authentication
			// namespace
			// =====================================================================
			Store::Vocabulary::IPC::Auth_Get_Sessions | Store::Vocabulary::IPC::Auth_Create_Session
			| Store::Vocabulary::IPC::Auth_Remove_Session | Store::Vocabulary::IPC::Auth_Validate_Token => {
				forward_to_cocoon!("auth", command, Arguments)
			},

			// Unknown-command fallback.
			// When `TierIPC` is `NodeDeferred` or `Node`, forward unknown
			// commands to Cocoon's Node.js runtime via gRPC and answer `null`
			// if Cocoon rejects them. Otherwise report a registered channel
			// without a dispatch arm as unimplemented, and an unregistered
			// command as unknown.
			},

			Fallback: {
				use std::{str::FromStr, sync::OnceLock};

				// Deferral is read from the process `TierIPC` environment
				// variable once and cached; absent means `Mountain`. This runs
				// per unknown command and env lookup is a syscall.
				static TierIPCCache:OnceLock<String> = OnceLock::new();

				let TierIPC:&str = TierIPCCache.get_or_init(|| {
					std::env::var("TierIPC")
						.unwrap_or_else(|_| "Mountain".into())
				});

				let ShouldDefer =
					TierIPC == "NodeDeferred" || TierIPC == "Node";

				if ShouldDefer {
					// Forward to Cocoon via cocoon:request bridge.
					// Cocoon's RequestRoutingHandler + extension namespaces
					// cover language:*, scm:*, debug:*, tasks:*, auth:*,
					// etc.
					let Payload = Utilities::CocoonPayload::Fn(Arguments);

					dev_log!("ipc", "deferred → Cocoon: {}", command);

					let _ = crate::Vine::Client::WaitForClientConnection::Fn(
						"cocoon-main",

						3000,
					)
					.await;

					match crate::Vine::Client::SendRequest::Fn(
						"cocoon-main",

						command.clone(),

						Payload,

						15_000,
					)
					.await
					{
						Ok(Response) => Ok(Response),

						Err(CocoonError) => {
							dev_log!(
								"ipc",

								"warn: [NodeDeferred] {} deferred but Cocoon \
								 rejected: {:?}",
								command,

								CocoonError
							);

							Discard::Ack(Reason::New("CocoonDeferredRejected"))
						},
					}
				} else {
					match Common::IPC::Channel::Enum::from_str(&command)

					{
						Ok(KnownChannel) => {
							dev_log!(
								"ipc",

								"error: [WindServiceHandlers] Channel {:?} is \
								 registered but has no dispatch arm",
								KnownChannel
							);

							Err(format!(
								"IPC channel registered but unimplemented: {}",

								command
							))
						},

						Err(_) => {
							dev_log!(
								"ipc",

								"error: [WindServiceHandlers] Unknown IPC \
								 command: {}",
								command
							);

							Err(format!("Unknown IPC command: {}", command))
						},
					}
				}
			},
		}).is_err() {
			dev_log!(
				"ipc",

				"warn: [WindServiceHandlers] IPC result receiver dropped \
				 before dispatch completed"
			);
		}
	},
		),

		CommandPriority,
	);

	let Result = M!(Take_Ok_Or(ResultReceiver.await, Dispatched, _, {
		dev_log!(
			"ipc",
			"error: [WindServiceHandlers] IPC task cancelled before producing \
			 a result"
		);

		Err("IPC task cancelled before result was produced".to_string())
	}));

	// The handler returned (or the task was dropped): the request is no longer
	// cancellable, so drop its in-flight entry. `Consume` may already have
	// taken it - the removal is idempotent.
	crate::IPC::Cancellation::Settle(&Cancellation);

	// Emit OTLP span for every IPC call - visible in Jaeger at localhost:16686
	// Skip for high-frequency silenced calls to avoid thousands of spans
	// per session (logger, file I/O, storage polling).
	if !IsHighFrequencyCommand {
		let SpanName = match Result.is_err() {
			true => format!("land:mountain:ipc:{}:error", command),

			false => format!("land:mountain:ipc:{}", command),
		};

		otel_span!(&SpanName, OTLPStart, &[("ipc.command", command.as_str())]);
	}

	// Paired entry/exit line per non-high-frequency invoke: `invoke: <cmd>` on
	// the way in (emitted at the top of this fn) and
	// `done: <cmd> ok=... t_ns=...` on the way out. High-frequency commands
	// skip both lines along with OTLP spans.
	if !IsHighFrequencyCommand {
		dev_log!(
			"ipc",
			"done: {} ok={} t_ns={}",
			command,
			!Result.is_err(),
			crate::IPC::DevLog::NowNano::Fn().saturating_sub(OTLPStart)
		);
	}

	Result
}

/// Joins `logger:*` message arguments into one string: the first argument is
/// the logger id, the rest are the message parts; a single string argument is
/// the message itself.
fn LoggerMessage(Arguments:&[Value]) -> String {
	if Arguments.len() >= 2 {
		{
			let Eliminated:Vec<String> = Arguments
				.iter()
				.skip(1)
				.filter_map(|Each| {
					Each.as_str()
						.map(str::to_owned)
						.or_else(|| serde_json::to_string(Each).ok())
				})
				.collect();

			Eliminated
		}
		.join(" ")
	} else {
		Arguments
			.first()
			.and_then(|Each| Each.as_str().map(str::to_owned))
			.unwrap_or_default()
	}
}

/// Logs handler registration and returns `Ok(())`; handlers are registered by
/// the Tauri `invoke_handler!` macro in the main binary.
pub fn register_wind_ipc_handlers(
	ApplicationHandle:&tauri::AppHandle,
) -> Result<(), String> {
	dev_log!("lifecycle", "registering IPC handlers");

	// Note: These handlers are automatically registered when included in the
	// Tauri invoke_handler macro in the main binary

	Ok(())
}

#[cfg(test)]
mod Test {
	//! Proves a Sky content push reports the stored document's dirty state.
	use url::Url;

	use super::*;
	use crate::ApplicationState::DTO::DocumentStateDTO::DocumentStateDTO;

	/// A Sky content push must report the stored document's dirty state.
	///
	/// The event body used to hard-code `isDirty: true`, so a document the
	/// user had undone back to the saved state - and a URI Mountain never
	/// opened - both reached Cocoon as dirty.
	#[test]
	fn content_changed_reports_the_document_dirty_state() {
		assert!(
			!ContentChangedIsDirty(None),
			"an untracked document is not known to be dirty"
		);

		let mut Document = DocumentStateDTO::Create(
			Url::parse("file:///tmp/content-changed.rs").expect("uri"),
			None,
			"let A = 1;\n".to_string(),
		)
		.expect("document");

		assert!(!ContentChangedIsDirty(Some(&Document)), "clean document");

		Document.IsDirty = true;

		assert!(ContentChangedIsDirty(Some(&Document)), "dirty document");
	}

	/// Delta parsing keeps batches ordered and converts Monaco's 1-based
	/// ranges to the 0-based shape DocumentStateDTO expects.
	#[test]
	fn model_change_batches_convert_one_based_ranges() {
		let Change = json!({
			"range": {
				"endColumn": 3,
				"endLineNumber": 2,
				"startColumn": 3,
				"startLineNumber": 2
			},
			"rangeLength": 0,
			"rangeOffset": 8,
			"text": "x"
		});

		let BatchesPayload = json!({
			"batches": [{ "changes": [Change.clone()], "version": 3 }],
			"uri": "file:///tmp/delta.ts",
			"version": 4
		});

		let Batches =
			ParseModelChangeBatches(&BatchesPayload, 4).expect("batches");

		assert_eq!(Batches.len(), 1);

		assert_eq!(Batches[0].0, 3);

		let ZeroBased = ToZeroBasedModelChanges(&Batches[0].1);

		assert_eq!(
			ZeroBased[0]["range"],
			json!({
				"startLineNumber": 1,
				"startColumn": 2,
				"endLineNumber": 1,
				"endColumn": 2
			})
		);

		assert_eq!(ZeroBased[0]["text"], json!("x"));

		// Cocoon receives the original 1-based range.
		assert_eq!(Batches[0].1[0]["range"]["startLineNumber"], json!(2));

		let SinglePayload = json!({
			"changes": [Change],
			"uri": "file:///tmp/delta.ts",
			"version": 9
		});

		let Single =
			ParseModelChangeBatches(&SinglePayload, 9).expect("single batch");

		assert_eq!(Single.len(), 1);

		assert_eq!(Single[0].0, 9);

		// A payload with an empty change list must fall back to full text.
		let Empty = json!({ "changes": [], "uri": "file:///tmp/delta.ts", "version": 5 });

		assert!(ParseModelChangeBatches(&Empty, 5).is_none());
	}

	/// Tab DTOs preserve Sky's `input` descriptor verbatim through
	/// normalization, the mirror and the operation/resync DTOs; a legacy
	/// snapshot without one keeps `uri` only.
	#[test]
	fn tab_snapshot_dto_preserves_input_descriptor() {
		let Input = json!({
			"kind": 2,
			"modified": "file:///tmp/b.ts",
			"original": "file:///tmp/a.ts"
		});

		let Groups = NormalizeSkyTabGroups(&json!({
			"groups": [{
				"id": "g1",
				"isActive": true,
				"tabs": [{
					"id": "g1~diff",
					"input": Input,
					"isActive": true,
					"label": "a.ts <-> b.ts",
					"uri": "file:///tmp/b.ts"
				}],
				"viewColumn": 1
			}]
		}));

		assert_eq!(Groups[0]["tabs"][0]["input"], Input);

		let Tab = TabSnapshotOf(&Groups[0]["tabs"][0]);

		let Dto = TabSnapshotDto(&Tab);

		assert_eq!(Dto["input"], Input);

		let Legacy = TabSnapshotOf(&json!({
			"id": "g1~text",
			"label": "a.ts",
			"uri": "file:///tmp/a.ts"
		}));

		let LegacyDto = TabSnapshotDto(&Legacy);

		assert!(LegacyDto.get("input").is_none());

		assert_eq!(LegacyDto["uri"], json!("file:///tmp/a.ts"));
	}
}
