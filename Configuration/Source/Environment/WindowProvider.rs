//! # LibraryMountain::Environment::WindowProvider: `Window::Trait` over live host state
//!
//! ## Contract
//!
//! - Implements `Common::Window::Trait` for `MountainEnvironment` on top of
//!   `ApplicationState.Feature.MainThread.Editors` (text editors, tabs and
//!   groups), `ApplicationState.Workspace` (active document and window state),
//!   `ApplicationState.Feature.Terminals` and
//!   `ApplicationState.Feature.MainThread.Services` (quick-pick and input-box
//!   sessions, browser tabs, link-presentation providers/watchers, share
//!   providers and profile-content handlers).
//! - `GetActiveTextEditor`/`GetVisibleTextEditors`/`ShowTextDocument`: the
//!   active document URI is the workspace's active document; `ShowTextDocument`
//!   records a visible active text-editor entry, makes it the active document
//!   and emits `sky://window/showTextDocument` with `{ uri, viewColumn }`.
//! - `GetActiveTab`/`GetTabs`/`GetTabGroups`: tab and group records come from
//!   the editor registry; when no tab records exist the tabs are derived from
//!   the tracked text editors (or the active document), and the active group
//!   defaults to the first group.
//! - `GetWindowState` maps the workspace window state (`IsFocused` -> `Focused`
//!   and `IsActive` -> `Active`); `GetActiveColorTheme` reads
//!   `workbench.colorTheme` through the configuration provider and classifies
//!   its kind; `GetActiveTerminal` returns the most recently created live
//!   terminal (Mountain tracks no separate focused-terminal id) and
//!   `GetTerminals` returns every live terminal as `{ id, name, pid, shellType,
//!   cwd, isPty }`.
//! - Quick-pick/input-box sessions: `CreateQuickPick`/`CreateInputBox` mint an
//!   id from `ServiceState.NextQuickPickID`/`NextInputBoxID` and store a full
//!   session snapshot; `Update*`, `SetQuickPick*`,
//!   `SetQuickPickValidationMessage`, `ValidateInputBox` and `ShowQuickInput`
//!   mutate that snapshot and emit the `sky://quickpick/show` /
//!   `sky://input-box/show` session payload (the Sky listener treats a payload
//!   with `id`/`sessionId` and no `RequestIdentifier` as a live
//!   create-or-update). `HideQuickInput` emits the dedicated
//!   `sky://quickpick/hide` / `sky://input-box/hide` channel with `{ id,
//!   sessionId, type, visible: false, dispose: false }` (the session stays
//!   stored and can be shown again); `DisposeQuickInput` removes the session
//!   and emits the same hide channel with `dispose: true`.
//!   `GetQuickPickSession` and `GetInputBoxSession` rebuild the DTO from the
//!   snapshot; unknown sessions answer `Ok(None)`.
//! - `ValidateInputBox` evaluates the session's optional `validation` rule
//!   (`minLength`, `maxLength`, `required`, `pattern`, `message`, `severity`),
//!   stores the resulting message/severity on the session and returns `{
//!   content, severity }` or `None` when the value is valid; with no rule
//!   configured every value is valid.
//! - Browser tabs: `OpenBrowserTab` mints `browser-tab-<n>` from
//!   `ServiceState.NextBrowserTabID`, marks it active (clearing other active
//!   flags) and stores `{ id, url, title, viewColumn, active, state }`;
//!   `CloseBrowserTab` removes it, promotes the next tab when the closed tab
//!   was active, and refuses an unknown id with `InvalidArgument`. Both notify
//!   the ext host: open sends `ExtHostBrowsers$onDidOpenBrowserTab(dto)` and
//!   `$onDidChangeActiveBrowserTab(id)`, close sends
//!   `$onDidCloseBrowserTab(id)` and (when a tab was promoted)
//!   `$onDidChangeActiveBrowserTab(next)`.
//! - `GetActiveChatPanelSessionResource` reads the active chat session from
//!   `Chat.ActiveChatSession` (`workspace` entry) and falls back to an active
//!   `Chat.Sessions` entry.
//! - Link presentation: `RegisterLinkPresentationProvider` stores the provider
//!   record, `GetLinkPresentationRules` derives `{ id, uriPattern, kind }` from
//!   every registered provider, `CreateLinkPresentationWatcher` mints a watcher
//!   from `ServiceState.NextWatcherID` for a known provider and
//!   `RegisterShareProvider`/`GetShareProviders` and
//!   `RegisterProfileContentHandler` store/read the share and profile handler
//!   registries.
//! - `GetNativeHandle` returns the Windows `HWND` pointer bytes of the `main`
//!   webview window when available and `None` on other platforms.
//!   `Binary/Main/AppLifecycle/Close.rs` pushes the same bytes (base64, or
//!   `undefined` on blur/non-Windows) to the ext host's
//!   `ExtHostWindow$onDidChangeActiveNativeWindowHandle` on window focus
//!   changes; the same handler records `WindowEvent::Focused` through
//!   `WorkspaceState::SetWindowFocused` and sends
//!   `ExtHostWindow$onDidChangeWindowFocus` / `$onDidChangeWindowActive` when
//!   the flags change. This provider only reads the recorded state and never
//!   sends those notifications itself.
//! - Every `OnDid*` method records its `ListenerHandle` through
//!   `SubscriptionProvider` under the matching `window.*` channel.
//! - Refuses an unknown session on a mutation, an unknown browser tab on close,
//!   an unknown link-presentation provider on watcher creation and an invalid
//!   URI with `Error::Common::Enum::InvalidArgument` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Quick-pick `ActiveItems`/`SelectedItems` are stored as identifiers
//!   (string/number/`id`/`label`/`handle`) in the DTO snapshot; the emitted Sky
//!   payload carries the original opaque item values.
//! - `ValidateInputBox` does not call the extension host's `validateInput`
//!   callback; it only applies the rule carried on the session. The Sky side
//!   validates through Cocoon's `quickInput.validate` route.
//! - Browser tabs and comments have no dedicated hide/dispose Sky channel;
//!   browser-tab state stays in memory only. Quick-input hide/dispose use the
//!   dedicated `sky://quickpick/hide` / `sky://input-box/hide` channels, and
//!   the payload still carries `visible: false` for a listener that only knows
//!   the show channel. The ext-host browser-tab callbacks are fire-and-forget:
//!   a failed Vine send is logged and does not roll back the tab change, and no
//!   CDP session is started by this provider.
//! - Tab and group records are only populated from the ext-host close/move
//!   calls (and derived from editors when absent); Sky's workbench tab feed is
//!   not consumed here.
//! - `GetNativeHandle` is a Windows-only pointer read; macOS/Linux answer
//!   `None`.
//! - The `OnDid*` overrides record listener handles in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only and delivers
//!   nothing; editor, tab, theme and terminal events are delivered out-of-band
//!   through `sky://window/*`/`sky://terminal/*` channels and Cocoon `$accept*`
//!   notifications.

use std::collections::BTreeMap;

use Common::{
	Configuration::{DTO::Overrides, Provider::Trait as _},
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Window,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;

use super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

/// Current wall-clock time in milliseconds since the Unix epoch.
fn NowMillis() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}

/// Builds the `InvalidArgument` error for an unknown session handle.
fn UnknownSession(Kind:&str, SessionID:u32) -> Error_Common::Enum {
	Error_Common::Enum::InvalidArgument {
		ArgumentName:"SessionID".to_string(),

		Reason:format!("Unknown {} session {}", Kind, SessionID),
	}
}

/// Reads a URI-shaped JSON value into its string form.
fn URIText(Value_:&Value) -> Option<String> {
	match Value_ {
		Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

		Value::Object(Object) => {
			Object
				.get("external")
				.or_else(|| Object.get("value"))
				.or_else(|| Object.get("fsPath"))
				.or_else(|| Object.get("path"))
				.and_then(Value::as_str)
				.filter(|Text| !Text.is_empty())
				.map(str::to_string)
		},

		_ => None,
	}
}

/// Parses `Text` as a URI, falling back to a filesystem path.
fn ParseURI(Text:&str) -> Result<Url, Error_Common::Enum> {
	if let Ok(Parsed) = Url::parse(Text) {
		return Ok(Parsed);
	}

	if let Ok(Parsed) = Url::from_file_path(Text) {
		return Ok(Parsed);
	}

	Err(Error_Common::Enum::InvalidArgument {
		ArgumentName:"URI".to_string(),
		Reason:format!("Cannot parse URI '{}'", Text),
	})
}

/// Reads a string field from a stored JSON record, trying each alias.
fn TextField(Stored:&Value, Names:&[&str]) -> Option<String> {
	let Object = Stored.as_object()?;

	for Name in Names {
		if let Some(Text) = Object.get(*Name).and_then(Value::as_str) {
			return Some(Text.to_string());
		}
	}

	None
}

/// Normalises a list of opaque item values to identifier strings.
fn IdentifierList(Value_:Option<&Value>) -> Vec<String> {
	let mut Out = Vec::new();

	if let Some(Value::Array(Items)) = Value_ {
		for Item in Items {
			match Item {
				Value::String(Text) => Out.push(Text.clone()),

				Value::Number(Number) => Out.push(Number.to_string()),

				Value::Object(Object) => {
					if let Some(Text) = Object
						.get("id")
						.or_else(|| Object.get("label"))
						.or_else(|| Object.get("handle"))
						.and_then(Value::as_str)
					{
						Out.push(Text.to_string());
					}
				},

				_ => {},
			}
		}
	}

	Out
}

/// Builds a `TextEditor` DTO from a stored editor record, or `None` when the
/// record carries no usable URI.
fn EditorFromStored(Stored:&Value) -> Option<Window::DTO::TextEditor> {
	let Text = Stored
		.get("uri")
		.or_else(|| Stored.get("documentURI"))
		.and_then(URIText)?;

	let DocumentURI = ParseURI(&Text).ok()?;

	let ViewColumn =
		Stored.get("viewColumn").and_then(Value::as_u64).unwrap_or(1) as u32;

	let IsActive =
		Stored.get("active").and_then(Value::as_bool).unwrap_or(false);

	let IsVisible =
		Stored.get("visible").and_then(Value::as_bool).unwrap_or(true);

	let Selections = Stored
		.get("selections")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let Options = Stored.get("options").cloned().unwrap_or_else(|| json!({}));

	let VisibleRanges = Stored
		.get("visibleRanges")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	Some(Window::DTO::TextEditor {
		DocumentURI,
		ViewColumn,
		IsActive,
		IsVisible,
		Selections,
		Options,
		VisibleRanges,
	})
}

/// Collects the tracked text editors, marking the one matching `ActiveURI` as
/// active.
fn StoredEditors(
	Environment:&MountainEnvironment,

	ActiveURI:Option<&str>,
) -> Vec<Window::DTO::TextEditor> {
	let Registry =
		&Environment.ApplicationState.Feature.MainThread.Editors.TextEditors;

	let mut Editors = Vec::new();

	for Key in Registry.Keys() {
		let Some(Stored) = Registry.Get(&Key) else {
			continue;
		};

		let Some(mut Editor) = EditorFromStored(&Stored) else {
			continue;
		};

		if !Editor.IsActive {
			if let Some(Active) = ActiveURI {
				if ParseURI(Active)
					.map(|Parsed| Parsed == Editor.DocumentURI)
					.unwrap_or(false)
				{
					Editor.IsActive = true;
				}
			}
		}

		Editors.push(Editor);
	}

	Editors
}

/// Builds a tab DTO from a stored tab record.
fn TabFromStored(Key:&str, Stored:&Value) -> Window::DTO::Tab {
	let Kind =
		Stored.get("inputKind").and_then(Value::as_u64).unwrap_or(1) as u8;

	let InputKind = match Kind {
		0 => Window::DTO::TabInputKind::UnknownInput,

		1 => Window::DTO::TabInputKind::TextInput,

		2 => Window::DTO::TabInputKind::TextDiffInput,

		3 => Window::DTO::TabInputKind::TextMergeInput,

		4 => Window::DTO::TabInputKind::NotebookInput,

		5 => Window::DTO::TabInputKind::NotebookDiffInput,

		6 => Window::DTO::TabInputKind::CustomEditorInput,

		7 => Window::DTO::TabInputKind::WebviewEditorInput,

		8 => Window::DTO::TabInputKind::TerminalEditorInput,

		9 => Window::DTO::TabInputKind::InteractiveEditorInput,

		10 => Window::DTO::TabInputKind::ChatEditorInput,

		11 => Window::DTO::TabInputKind::MultiDiffInput,

		_ => Window::DTO::TabInputKind::UnknownInput,
	};

	let Label =
		TextField(Stored, &["label"]).unwrap_or_else(|| Key.to_string());

	let Input = Stored.get("input").cloned().unwrap_or_else(
		|| json!({ "uri": Stored.get("uri").cloned().unwrap_or(Value::Null) }),
	);

	Window::DTO::Tab {
		Label,

		IsActive:Stored
			.get("active")
			.or_else(|| Stored.get("isActive"))
			.and_then(Value::as_bool)
			.unwrap_or(false),

		IsDirty:Stored
			.get("dirty")
			.or_else(|| Stored.get("isDirty"))
			.and_then(Value::as_bool)
			.unwrap_or(false),

		IsPinned:Stored
			.get("pinned")
			.or_else(|| Stored.get("isPinned"))
			.and_then(Value::as_bool)
			.unwrap_or(false),

		IsPreview:Stored
			.get("preview")
			.or_else(|| Stored.get("isPreview"))
			.and_then(Value::as_bool)
			.unwrap_or(false),

		IsGroupActive:Stored
			.get("groupActive")
			.or_else(|| Stored.get("isGroupActive"))
			.and_then(Value::as_bool)
			.unwrap_or(false),

		InputKind,

		Input,
	}
}

/// Derives a text tab from an editor when no tab record exists.
fn TabFromEditor(Editor:&Window::DTO::TextEditor) -> Window::DTO::Tab {
	let Label = Editor
		.DocumentURI
		.path()
		.rsplit('/')
		.next()
		.filter(|Name| !Name.is_empty())
		.unwrap_or("Untitled")
		.to_string();

	Window::DTO::Tab {
		Label,

		IsActive:Editor.IsActive,

		IsDirty:false,

		IsPinned:false,

		IsPreview:false,

		IsGroupActive:Editor.IsActive,

		InputKind:Window::DTO::TabInputKind::TextInput,

		Input:json!({ "uri": Editor.DocumentURI.to_string() }),
	}
}

/// Builds the complete tab/group state from the editor registry, deriving tabs
/// from the tracked editors when the tab registry is empty.
fn BuildTabGroups(Environment:&MountainEnvironment) -> Window::DTO::TabGroups {
	let Editors = &Environment.ApplicationState.Feature.MainThread.Editors;

	let ActiveURI =
		Environment.ApplicationState.Workspace.GetActiveDocumentURI();

	let EditorList = StoredEditors(Environment, ActiveURI.as_deref());

	let mut TabsById:BTreeMap<String, Window::DTO::Tab> = BTreeMap::new();

	for Key in Editors.Tabs.Keys() {
		if let Some(Stored) = Editors.Tabs.Get(&Key) {
			TabsById.insert(Key.clone(), TabFromStored(&Key, &Stored));
		}
	}

	if TabsById.is_empty() {
		for Editor in EditorList.iter() {
			TabsById
				.insert(Editor.DocumentURI.to_string(), TabFromEditor(Editor));
		}
	}

	let mut Groups:Vec<Window::DTO::TabGroup> = Vec::new();

	let mut AnyGroupActive = false;

	for GroupKey in Editors.Groups.Keys() {
		let Some(Stored) = Editors.Groups.Get(&GroupKey) else {
			continue;
		};

		let IsActive =
			Stored.get("active").and_then(Value::as_bool).unwrap_or(false);

		if IsActive {
			AnyGroupActive = true;
		}

		let ViewColumn =
			Stored.get("viewColumn").and_then(Value::as_u64).unwrap_or(1)
				as u32;

		let mut GroupTabs = Vec::new();

		if let Some(Ids) = Stored.get("tabs").and_then(Value::as_array) {
			for Id in Ids {
				let Key = match Id {
					Value::String(Text) => Text.clone(),

					Value::Number(Number) => Number.to_string(),

					Value::Object(Object) => {
						Object
							.get("id")
							.and_then(Value::as_str)
							.unwrap_or("")
							.to_string()
					},

					_ => String::new(),
				};

				if let Some(Tab) = TabsById.get(&Key) {
					GroupTabs.push(Tab.clone());
				}
			}
		}

		Groups.push(Window::DTO::TabGroup {
			IsActive,
			ViewColumn,
			Tabs:GroupTabs,
		});
	}

	if Groups.is_empty() {
		let Tabs:Vec<Window::DTO::Tab> = TabsById.values().cloned().collect();

		Groups.push(Window::DTO::TabGroup {
			IsActive:true,

			ViewColumn:1,

			Tabs,
		});
	}

	if !AnyGroupActive {
		if let Some(First) = Groups.first_mut() {
			First.IsActive = true;
		}
	}

	if Groups.iter().all(|Group| Group.Tabs.is_empty()) && !TabsById.is_empty()
	{
		let AllTabs:Vec<Window::DTO::Tab> =
			TabsById.values().cloned().collect();

		let TargetIndex =
			Groups.iter().position(|Group| Group.IsActive).unwrap_or(0);

		Groups[TargetIndex].Tabs = AllTabs;
	}

	let ActiveTabGroup =
		Groups.iter().find(|Group| Group.IsActive).cloned().unwrap_or_else(
			|| {
				Window::DTO::TabGroup {
					IsActive:true,

					ViewColumn:1,

					Tabs:Vec::new(),
				}
			},
		);

	Window::DTO::TabGroups { All:Groups, ActiveTabGroup }
}

/// Rebuilds a quick-pick session DTO from its stored snapshot.
fn QuickPickFromStored(
	SessionID:u32,

	Stored:&Value,
) -> Window::DTO::QuickPickSession {
	Window::DTO::QuickPickSession {
		ID:Stored.get("id").and_then(Value::as_u64).unwrap_or(SessionID as u64)
			as u32,

		Items:Stored
			.get("items")
			.and_then(Value::as_array)
			.cloned()
			.unwrap_or_default(),

		ActiveItems:IdentifierList(Stored.get("activeItems")),

		SelectedItems:IdentifierList(Stored.get("selectedItems")),

		Value:Stored
			.get("value")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string(),

		Title:Stored.get("title").and_then(Value::as_str).map(str::to_string),

		PlaceHolder:Stored
			.get("placeHolder")
			.or_else(|| Stored.get("placeholder"))
			.and_then(Value::as_str)
			.map(str::to_string),

		CanSelectMany:Stored
			.get("canSelectMany")
			.or_else(|| Stored.get("canPickMany"))
			.and_then(Value::as_bool)
			.unwrap_or(false),

		ValidationMessage:Stored
			.get("validationMessage")
			.and_then(Value::as_str)
			.map(str::to_string),

		Severity:Stored
			.get("severity")
			.and_then(Value::as_u64)
			.map(|Number| Number as u8),
	}
}

/// Rebuilds an input-box session DTO from its stored snapshot.
fn InputBoxFromStored(
	SessionID:u32,

	Stored:&Value,
) -> Window::DTO::InputBoxSession {
	Window::DTO::InputBoxSession {
		ID:Stored.get("id").and_then(Value::as_u64).unwrap_or(SessionID as u64)
			as u32,

		Value:Stored
			.get("value")
			.and_then(Value::as_str)
			.unwrap_or("")
			.to_string(),

		Title:Stored.get("title").and_then(Value::as_str).map(str::to_string),

		PlaceHolder:Stored
			.get("placeHolder")
			.or_else(|| Stored.get("placeholder"))
			.and_then(Value::as_str)
			.map(str::to_string),

		Prompt:Stored.get("prompt").and_then(Value::as_str).map(str::to_string),

		Password:Stored
			.get("password")
			.and_then(Value::as_bool)
			.unwrap_or(false),

		ValidationMessage:Stored
			.get("validationMessage")
			.and_then(Value::as_str)
			.map(str::to_string),

		Severity:Stored
			.get("severity")
			.and_then(Value::as_u64)
			.map(|Number| Number as u8),
	}
}

/// Merges option fields into a session snapshot, mirroring camelCase aliases.
fn MergeSessionOptions(
	Target:&mut serde_json::Map<String, Value>,

	Source:&serde_json::Map<String, Value>,
) {
	for (Name, Value_) in Source {
		if Name == "id" || Name == "sessionId" {
			continue;
		}

		Target.insert(Name.clone(), Value_.clone());

		if Name == "placeholder" {
			Target.insert("placeHolder".to_string(), Value_.clone());
		}

		if Name == "placeHolder" {
			Target.insert("placeholder".to_string(), Value_.clone());
		}

		if Name == "canPickMany" {
			Target.insert("canSelectMany".to_string(), Value_.clone());
		}

		if Name == "canSelectMany" {
			Target.insert("canPickMany".to_string(), Value_.clone());
		}
	}
}

/// Emits the live quick-pick session payload on `sky://quickpick/show`.
fn EmitQuickPick(
	Environment:&MountainEnvironment,

	SessionID:u32,

	Stored:&Value,

	Visible:bool,
) {
	let mut Payload = Stored.clone();

	if let Some(Object) = Payload.as_object_mut() {
		Object.insert("id".to_string(), json!(SessionID));

		Object.insert("sessionId".to_string(), json!(SessionID));

		Object.insert("type".to_string(), json!("quickPick"));

		Object.insert("visible".to_string(), json!(Visible));
	}

	let _ = Environment
		.ApplicationHandle
		.emit(SkyEvent::Enum::QuickPickShow.AsStr(), Payload);
}

/// Emits the live input-box session payload on `sky://input-box/show`.
fn EmitInputBox(
	Environment:&MountainEnvironment,

	SessionID:u32,

	Stored:&Value,

	Visible:bool,
) {
	let mut Payload = Stored.clone();

	if let Some(Object) = Payload.as_object_mut() {
		Object.insert("id".to_string(), json!(SessionID));

		Object.insert("sessionId".to_string(), json!(SessionID));

		Object.insert("type".to_string(), json!("inputBox"));

		Object.insert("visible".to_string(), json!(Visible));
	}

	let _ = Environment
		.ApplicationHandle
		.emit(SkyEvent::Enum::InputBoxShow.AsStr(), Payload);
}

/// Emits the hide/dispose payload on `sky://quickpick/hide`.
fn EmitQuickPickHide(
	Environment:&MountainEnvironment,

	SessionID:u32,

	Stored:&Value,

	Dispose:bool,
) {
	let mut Payload = Stored.clone();

	if let Some(Object) = Payload.as_object_mut() {
		Object.insert("id".to_string(), json!(SessionID));

		Object.insert("sessionId".to_string(), json!(SessionID));

		Object.insert("type".to_string(), json!("quickPick"));

		Object.insert("visible".to_string(), json!(false));

		Object.insert("dispose".to_string(), json!(Dispose));
	}

	let _ = Environment
		.ApplicationHandle
		.emit(SkyEvent::Enum::QuickPickHide.AsStr(), Payload);
}

/// Emits the hide/dispose payload on `sky://input-box/hide`.
fn EmitInputBoxHide(
	Environment:&MountainEnvironment,

	SessionID:u32,

	Stored:&Value,

	Dispose:bool,
) {
	let mut Payload = Stored.clone();

	if let Some(Object) = Payload.as_object_mut() {
		Object.insert("id".to_string(), json!(SessionID));

		Object.insert("sessionId".to_string(), json!(SessionID));

		Object.insert("type".to_string(), json!("inputBox"));

		Object.insert("visible".to_string(), json!(false));

		Object.insert("dispose".to_string(), json!(Dispose));
	}

	let _ = Environment
		.ApplicationHandle
		.emit(SkyEvent::Enum::InputBoxHide.AsStr(), Payload);
}

/// Evaluates a session validation rule against `Input`.
fn ValidateAgainst(Validator:&Value, Input:&str) -> Option<(String, u8)> {
	let Object = Validator.as_object()?;

	let Message = Object
		.get("message")
		.and_then(Value::as_str)
		.unwrap_or("Invalid value")
		.to_string();

	let Severity =
		Object.get("severity").and_then(Value::as_u64).unwrap_or(3) as u8;

	let Length = Input.chars().count() as u64;

	if let Some(Minimum) = Object.get("minLength").and_then(Value::as_u64) {
		if Length < Minimum {
			return Some((Message, Severity));
		}
	}

	if let Some(Maximum) = Object.get("maxLength").and_then(Value::as_u64) {
		if Length > Maximum {
			return Some((Message, Severity));
		}
	}

	if Object.get("required").and_then(Value::as_bool).unwrap_or(false)
		&& Input.trim().is_empty()
	{
		return Some((Message, Severity));
	}

	if let Some(Pattern) = Object.get("pattern").and_then(Value::as_str) {
		let Matched = regex::Regex::new(Pattern)
			.map(|Compiled| Compiled.is_match(Input))
			.unwrap_or(false);

		if !Matched {
			return Some((Message, Severity));
		}
	}

	None
}

/// Builds a browser-tab DTO from its stored record.
fn BrowserTabFromStored(Stored:&Value) -> Option<Window::DTO::BrowserTab> {
	let ID = Stored.get("id").and_then(Value::as_str)?.to_string();

	let URL =
		Stored.get("url").and_then(Value::as_str).unwrap_or("").to_string();

	let Title = Stored
		.get("title")
		.and_then(Value::as_str)
		.unwrap_or(URL.as_str())
		.to_string();

	let ViewColumn = Stored
		.get("viewColumn")
		.and_then(Value::as_u64)
		.map(|Number| Number as u32);

	let Active = Stored.get("active").and_then(Value::as_bool).unwrap_or(false);

	let State = Stored.get("state").filter(|Value_| !Value_.is_null()).cloned();

	Some(Window::DTO::BrowserTab { ID, URL, Title, ViewColumn, Active, State })
}

/// Converts a terminal record to the opaque terminal payload shape.
fn TerminalToValue(
	Terminal:&crate::ApplicationState::DTO::TerminalStateDTO::TerminalStateDTO,
) -> Value {
	json!({
		"cwd": Terminal
			.CurrentWorkingDirectory
			.as_ref()
			.map(|Path| Path.to_string_lossy().to_string()),

		"id": Terminal.Identifier,

		"isPty": Terminal.IsPTY,

		"name": if Terminal.Title.is_empty() {
			Terminal.Name.clone()
		} else {
			Terminal.Title.clone()
		},

		"pid": Terminal.OSProcessIdentifier,

		"shellType": Terminal.ShellType,
	})
}

#[async_trait]
impl Window::Trait for MountainEnvironment {
	/// Returns the active text editor from the active document and tracked
	/// editor records.
	async fn GetActiveTextEditor(
		&self,
	) -> Result<Option<Window::DTO::TextEditor>, Error_Common::Enum> {
		let ActiveURI = self.ApplicationState.Workspace.GetActiveDocumentURI();

		let Editors = StoredEditors(self, ActiveURI.as_deref());

		if let Some(Active) =
			Editors.iter().find(|Editor| Editor.IsActive).cloned()
		{
			return Ok(Some(Active));
		}

		if let Some(Active) = ActiveURI {
			let DocumentURI = ParseURI(&Active)?;

			return Ok(Some(Window::DTO::TextEditor {
				DocumentURI,

				ViewColumn:1,

				IsActive:true,

				IsVisible:true,

				Selections:Vec::new(),

				Options:json!({}),

				VisibleRanges:Vec::new(),
			}));
		}

		Ok(None)
	}

	/// Returns every visible text editor, including the active document when no
	/// record exists for it.
	async fn GetVisibleTextEditors(
		&self,
	) -> Result<Vec<Window::DTO::TextEditor>, Error_Common::Enum> {
		let ActiveURI = self.ApplicationState.Workspace.GetActiveDocumentURI();

		let mut Editors:Vec<Window::DTO::TextEditor> =
			StoredEditors(self, ActiveURI.as_deref())
				.into_iter()
				.filter(|Editor| Editor.IsVisible)
				.collect();

		if let Some(Active) = ActiveURI {
			let Present = Editors.iter().any(|Editor| {
				ParseURI(&Active)
					.map(|Parsed| Parsed == Editor.DocumentURI)
					.unwrap_or(false)
			});

			if !Present {
				if let Ok(DocumentURI) = ParseURI(&Active) {
					Editors.push(Window::DTO::TextEditor {
						DocumentURI,

						ViewColumn:1,

						IsActive:true,

						IsVisible:true,

						Selections:Vec::new(),

						Options:json!({}),

						VisibleRanges:Vec::new(),
					});
				}
			}
		}

		Ok(Editors)
	}

	/// Shows the document at `DocumentURI`, records the active editor and emits
	/// `sky://window/showTextDocument`.
	async fn ShowTextDocument(
		&self,

		DocumentURI:Url,

		Options:Value,
	) -> Result<Window::DTO::TextEditor, Error_Common::Enum> {
		let URI = DocumentURI.to_string();

		let ViewColumn =
			Options.get("viewColumn").and_then(Value::as_u64).unwrap_or(1)
				as u32;

		let Registry =
			&self.ApplicationState.Feature.MainThread.Editors.TextEditors;

		let mut EditorKey:Option<String> = None;

		for Key in Registry.Keys() {
			if let Some(Stored) = Registry.Get(&Key) {
				if let Some(Existing) = EditorFromStored(&Stored) {
					if Existing.DocumentURI == DocumentURI {
						EditorKey = Some(Key);

						break;
					}
				}
			}
		}

		let Key = EditorKey.unwrap_or_else(|| format!("text-editor:{}", URI));

		for OtherKey in Registry.Keys() {
			if OtherKey == Key {
				continue;
			}

			Registry.UpdateEntry(&OtherKey, |Record| {
				Record.insert("active".to_string(), json!(false));
			});
		}

		if !Registry.Contains(&Key) {
			Registry.Insert(
				Key.clone(),
				json!({
					"id": Key,

					"selections": [],

					"uri": URI,

					"visibleRanges": [],
				}),
			);
		}

		Registry.UpdateEntry(&Key, |Record| {
			Record.insert("active".to_string(), json!(true));

			Record.insert("visible".to_string(), json!(true));

			Record.insert("viewColumn".to_string(), json!(ViewColumn));

			Record.insert("options".to_string(), Options.clone());

			Record.insert("uri".to_string(), json!(URI));
		});

		self.ApplicationState.Workspace.SetActiveDocumentURI(Some(URI.clone()));

		let _ = self.ApplicationHandle.emit(
			SkyEvent::Enum::WindowShowTextDocument.AsStr(),
			json!({ "uri": URI, "viewColumn": ViewColumn }),
		);

		Ok(Window::DTO::TextEditor {
			DocumentURI,

			ViewColumn,

			IsActive:true,

			IsVisible:true,

			Selections:Vec::new(),

			Options,

			VisibleRanges:Vec::new(),
		})
	}

	/// Returns the active tab, deriving one from the active document when no
	/// tab record exists.
	async fn GetActiveTab(
		&self,
	) -> Result<Option<Window::DTO::Tab>, Error_Common::Enum> {
		let Editors = &self.ApplicationState.Feature.MainThread.Editors;

		for Key in Editors.Tabs.Keys() {
			if let Some(Stored) = Editors.Tabs.Get(&Key) {
				let Tab = TabFromStored(&Key, &Stored);

				if Tab.IsActive {
					return Ok(Some(Tab));
				}
			}
		}

		if let Some(Active) =
			self.ApplicationState.Workspace.GetActiveDocumentURI()
		{
			if let Ok(DocumentURI) = ParseURI(&Active) {
				let Editor = Window::DTO::TextEditor {
					DocumentURI,

					ViewColumn:1,

					IsActive:true,

					IsVisible:true,

					Selections:Vec::new(),

					Options:json!({}),

					VisibleRanges:Vec::new(),
				};

				return Ok(Some(TabFromEditor(&Editor)));
			}
		}

		Ok(None)
	}

	/// Returns every tab and tab group.
	async fn GetTabs(
		&self,
	) -> Result<Window::DTO::TabGroups, Error_Common::Enum> {
		Ok(BuildTabGroups(self))
	}

	/// Returns every tab group.
	async fn GetTabGroups(
		&self,
	) -> Result<Window::DTO::TabGroups, Error_Common::Enum> {
		Ok(BuildTabGroups(self))
	}

	/// Returns the workspace window state.
	async fn GetWindowState(
		&self,
	) -> Result<Window::DTO::WindowState, Error_Common::Enum> {
		let Stored = self.ApplicationState.Workspace.GetWindowState();

		Ok(Window::DTO::WindowState {
			Focused:Stored.IsFocused,

			Active:Stored.IsActive,
		})
	}

	/// Reads the active colour theme from configuration and classifies its
	/// kind.
	async fn GetActiveColorTheme(
		&self,
	) -> Result<Window::DTO::ColorTheme, Error_Common::Enum> {
		let Configured = self
			.GetConfigurationValue(
				Some("workbench.colorTheme".to_string()),
				Overrides::Struct::default(),
			)
			.await?;

		let ID =
			Configured.as_str().unwrap_or("Default Dark Modern").to_string();

		let Lower = ID.to_lowercase();

		let Kind = if Lower.contains("high contrast light") {
			Window::DTO::ColorThemeKind::HighContrastLight
		} else if Lower.contains("high contrast") {
			Window::DTO::ColorThemeKind::HighContrast
		} else if Lower.contains("light") {
			Window::DTO::ColorThemeKind::Light
		} else {
			Window::DTO::ColorThemeKind::Dark
		};

		Ok(Window::DTO::ColorTheme { Kind, Label:ID.clone(), ID })
	}

	/// Returns the most recently created live terminal, or `None`.
	async fn GetActiveTerminal(
		&self,
	) -> Result<Option<Value>, Error_Common::Enum> {
		let All = self.ApplicationState.Feature.Terminals.GetAll();

		let Latest = All.keys().copied().max();

		match Latest {
			Some(ID) => {
				match All.get(&ID) {
					Some(Terminal) => Ok(Some(TerminalToValue(Terminal))),

					None => Ok(None),
				}
			},

			None => Ok(None),
		}
	}

	/// Returns every live terminal.
	async fn GetTerminals(&self) -> Result<Vec<Value>, Error_Common::Enum> {
		let All = self.ApplicationState.Feature.Terminals.GetAll();

		let mut Ids:Vec<u64> = All.keys().copied().collect();

		Ids.sort_unstable();

		Ok(Ids
			.into_iter()
			.filter_map(|ID| All.get(&ID).map(TerminalToValue))
			.collect())
	}

	/// Creates a live quick-pick session and returns its handle.
	async fn CreateQuickPick(
		&self,

		Options:Option<Value>,
	) -> Result<u32, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let ID = State.NextQuickPickID.Next() as u32;

		let Options = Options.unwrap_or_else(|| json!({}));

		let mut Stored = json!({
			"activeItems": Options.get("activeItems").cloned().unwrap_or_else(|| json!([])),

			"canSelectMany": Options
				.get("canSelectMany")
				.or_else(|| Options.get("canPickMany"))
				.and_then(Value::as_bool)
				.unwrap_or(false),

			"createdAt": NowMillis(),

			"id": ID,

			"items": Options.get("items").cloned().unwrap_or_else(|| json!([])),

			"placeHolder": Options
				.get("placeHolder")
				.or_else(|| Options.get("placeholder"))
				.cloned()
				.unwrap_or(Value::Null),

			"selectedItems": Options.get("selectedItems").cloned().unwrap_or_else(|| json!([])),

			"sessionId": ID,

			"severity": Value::Null,

			"title": Options.get("title").cloned().unwrap_or(Value::Null),

			"validationMessage": Value::Null,

			"value": Options.get("value").and_then(Value::as_str).unwrap_or(""),

			"visible": false,
		});

		if let (Some(Target), Some(Source)) =
			(Stored.as_object_mut(), Options.as_object())
		{
			for (Name, Value_) in Source {
				if !Target.contains_key(Name) {
					Target.insert(Name.clone(), Value_.clone());
				}
			}

			MergeSessionOptions(Target, Source);
		}

		State.QuickPickSessions.Insert(ID.to_string(), Stored);

		Ok(ID)
	}

	/// Creates a live input-box session and returns its handle.
	async fn CreateInputBox(
		&self,

		Options:Option<Value>,
	) -> Result<u32, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let ID = State.NextInputBoxID.Next() as u32;

		let Options = Options.unwrap_or_else(|| json!({}));

		let mut Stored = json!({
			"createdAt": NowMillis(),

			"id": ID,

			"password": Options.get("password").and_then(Value::as_bool).unwrap_or(false),

			"placeHolder": Options
				.get("placeHolder")
				.or_else(|| Options.get("placeholder"))
				.cloned()
				.unwrap_or(Value::Null),

			"prompt": Options.get("prompt").cloned().unwrap_or(Value::Null),

			"sessionId": ID,

			"severity": Value::Null,

			"title": Options.get("title").cloned().unwrap_or(Value::Null),

			"validationMessage": Value::Null,

			"value": Options.get("value").and_then(Value::as_str).unwrap_or(""),

			"visible": false,
		});

		if let (Some(Target), Some(Source)) =
			(Stored.as_object_mut(), Options.as_object())
		{
			for (Name, Value_) in Source {
				if !Target.contains_key(Name) {
					Target.insert(Name.clone(), Value_.clone());
				}
			}

			MergeSessionOptions(Target, Source);
		}

		State.InputBoxSessions.Insert(ID.to_string(), Stored);

		Ok(ID)
	}

	/// Merges `Options` into the quick-pick session and re-emits it when
	/// visible.
	async fn UpdateQuickPick(
		&self,

		SessionID:u32,

		Options:Value,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Some(Current) = State.QuickPickSessions.Get(&SessionID.to_string())
		else {
			return Err(UnknownSession("quick-pick", SessionID));
		};

		let mut Updated = Current.clone();

		if let (Some(Target), Some(Source)) =
			(Updated.as_object_mut(), Options.as_object())
		{
			MergeSessionOptions(Target, Source);
		}

		State.QuickPickSessions.Insert(SessionID.to_string(), Updated.clone());

		if Updated.get("visible").and_then(Value::as_bool).unwrap_or(false) {
			EmitQuickPick(self, SessionID, &Updated, true);
		}

		Ok(())
	}

	/// Merges `Options` into the input-box session and re-emits it when
	/// visible.
	async fn UpdateInputBox(
		&self,

		SessionID:u32,

		Options:Value,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Some(Current) = State.InputBoxSessions.Get(&SessionID.to_string())
		else {
			return Err(UnknownSession("input-box", SessionID));
		};

		let mut Updated = Current.clone();

		if let (Some(Target), Some(Source)) =
			(Updated.as_object_mut(), Options.as_object())
		{
			MergeSessionOptions(Target, Source);
		}

		State.InputBoxSessions.Insert(SessionID.to_string(), Updated.clone());

		if Updated.get("visible").and_then(Value::as_bool).unwrap_or(false) {
			EmitInputBox(self, SessionID, &Updated, true);
		}

		Ok(())
	}

	/// Replaces the quick-pick item list and re-emits the session when visible.
	async fn SetQuickPickItems(
		&self,

		SessionID:u32,

		Items:Vec<Value>,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Some(Current) = State.QuickPickSessions.Get(&SessionID.to_string())
		else {
			return Err(UnknownSession("quick-pick", SessionID));
		};

		let mut Updated = Current.clone();

		if let Some(Object) = Updated.as_object_mut() {
			Object.insert("items".to_string(), json!(Items));
		}

		State.QuickPickSessions.Insert(SessionID.to_string(), Updated.clone());

		if Updated.get("visible").and_then(Value::as_bool).unwrap_or(false) {
			EmitQuickPick(self, SessionID, &Updated, true);
		}

		Ok(())
	}

	/// Replaces the quick-pick active items and re-emits the session when
	/// visible.
	async fn SetQuickPickActiveItems(
		&self,

		SessionID:u32,

		ActiveItems:Vec<Value>,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Some(Current) = State.QuickPickSessions.Get(&SessionID.to_string())
		else {
			return Err(UnknownSession("quick-pick", SessionID));
		};

		let mut Updated = Current.clone();

		if let Some(Object) = Updated.as_object_mut() {
			Object.insert("activeItems".to_string(), json!(ActiveItems));
		}

		State.QuickPickSessions.Insert(SessionID.to_string(), Updated.clone());

		if Updated.get("visible").and_then(Value::as_bool).unwrap_or(false) {
			EmitQuickPick(self, SessionID, &Updated, true);
		}

		Ok(())
	}

	/// Sets or clears the quick-pick validation message and severity.
	async fn SetQuickPickValidationMessage(
		&self,

		SessionID:u32,

		Message:Option<String>,

		Severity:Option<u8>,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Some(Current) = State.QuickPickSessions.Get(&SessionID.to_string())
		else {
			return Err(UnknownSession("quick-pick", SessionID));
		};

		let mut Updated = Current.clone();

		if let Some(Object) = Updated.as_object_mut() {
			Object.insert(
				"validationMessage".to_string(),
				Message.clone().map(Value::String).unwrap_or(Value::Null),
			);

			Object.insert(
				"severity".to_string(),
				Severity.map(|Each| json!(Each)).unwrap_or(Value::Null),
			);
		}

		State.QuickPickSessions.Insert(SessionID.to_string(), Updated.clone());

		if Updated.get("visible").and_then(Value::as_bool).unwrap_or(false) {
			EmitQuickPick(self, SessionID, &Updated, true);
		}

		Ok(())
	}

	/// Validates `Input` against the input-box session's rule and stores the
	/// result.
	async fn ValidateInputBox(
		&self,

		SessionID:u32,

		Input:String,
	) -> Result<Option<Value>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Some(Current) = State.InputBoxSessions.Get(&SessionID.to_string())
		else {
			return Err(UnknownSession("input-box", SessionID));
		};

		let Validator =
			Current.get("validation").cloned().unwrap_or(Value::Null);

		let Outcome = ValidateAgainst(&Validator, &Input);

		let mut Updated = Current.clone();

		if let Some(Object) = Updated.as_object_mut() {
			Object.insert("value".to_string(), json!(Input));

			match &Outcome {
				Some((Message, Severity)) => {
					Object.insert(
						"validationMessage".to_string(),
						json!(Message),
					);

					Object.insert("severity".to_string(), json!(Severity));
				},

				None => {
					Object.insert("validationMessage".to_string(), Value::Null);

					Object.insert("severity".to_string(), Value::Null);
				},
			}
		}

		State.InputBoxSessions.Insert(SessionID.to_string(), Updated.clone());

		if Updated.get("visible").and_then(Value::as_bool).unwrap_or(false) {
			EmitInputBox(self, SessionID, &Updated, true);
		}

		Ok(Outcome.map(
			|(Message, Severity)| json!({ "content": Message, "severity": Severity }),
		))
	}

	/// Shows the quick-pick or input-box session identified by `SessionID`.
	async fn ShowQuickInput(
		&self,

		SessionID:u32,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if let Some(Current) =
			State.QuickPickSessions.Get(&SessionID.to_string())
		{
			let mut Updated = Current.clone();

			if let Some(Object) = Updated.as_object_mut() {
				Object.insert("visible".to_string(), json!(true));
			}

			State
				.QuickPickSessions
				.Insert(SessionID.to_string(), Updated.clone());

			EmitQuickPick(self, SessionID, &Updated, true);

			return Ok(());
		}

		if let Some(Current) =
			State.InputBoxSessions.Get(&SessionID.to_string())
		{
			let mut Updated = Current.clone();

			if let Some(Object) = Updated.as_object_mut() {
				Object.insert("visible".to_string(), json!(true));
			}

			State
				.InputBoxSessions
				.Insert(SessionID.to_string(), Updated.clone());

			EmitInputBox(self, SessionID, &Updated, true);

			return Ok(());
		}

		Err(UnknownSession("quick-input", SessionID))
	}

	/// Hides the quick-pick or input-box session identified by `SessionID`.
	async fn HideQuickInput(
		&self,

		SessionID:u32,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if let Some(Current) =
			State.QuickPickSessions.Get(&SessionID.to_string())
		{
			let mut Updated = Current.clone();

			if let Some(Object) = Updated.as_object_mut() {
				Object.insert("visible".to_string(), json!(false));
			}

			State
				.QuickPickSessions
				.Insert(SessionID.to_string(), Updated.clone());

			EmitQuickPickHide(self, SessionID, &Updated, false);

			return Ok(());
		}

		if let Some(Current) =
			State.InputBoxSessions.Get(&SessionID.to_string())
		{
			let mut Updated = Current.clone();

			if let Some(Object) = Updated.as_object_mut() {
				Object.insert("visible".to_string(), json!(false));
			}

			State
				.InputBoxSessions
				.Insert(SessionID.to_string(), Updated.clone());

			EmitInputBoxHide(self, SessionID, &Updated, false);

			return Ok(());
		}

		Err(UnknownSession("quick-input", SessionID))
	}

	/// Disposes the quick-pick or input-box session; disposing an unknown
	/// session is an idempotent no-op.
	async fn DisposeQuickInput(
		&self,

		SessionID:u32,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if let Some(Removed) =
			State.QuickPickSessions.Remove(&SessionID.to_string())
		{
			EmitQuickPickHide(self, SessionID, &Removed, true);

			return Ok(());
		}

		if let Some(Removed) =
			State.InputBoxSessions.Remove(&SessionID.to_string())
		{
			EmitInputBoxHide(self, SessionID, &Removed, true);
		}

		Ok(())
	}

	/// Returns the stored quick-pick session snapshot, or `None`.
	async fn GetQuickPickSession(
		&self,

		SessionID:u32,
	) -> Result<Option<Window::DTO::QuickPickSession>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		Ok(State
			.QuickPickSessions
			.Get(&SessionID.to_string())
			.map(|Stored| QuickPickFromStored(SessionID, &Stored)))
	}

	/// Returns the stored input-box session snapshot, or `None`.
	async fn GetInputBoxSession(
		&self,

		SessionID:u32,
	) -> Result<Option<Window::DTO::InputBoxSession>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		Ok(State
			.InputBoxSessions
			.Get(&SessionID.to_string())
			.map(|Stored| InputBoxFromStored(SessionID, &Stored)))
	}

	/// Returns the active browser tab, or the first open one when none is
	/// marked active.
	async fn GetActiveBrowserTab(
		&self,
	) -> Result<Option<Window::DTO::BrowserTab>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Tabs:Vec<Window::DTO::BrowserTab> = State
			.BrowserTabs
			.Keys()
			.into_iter()
			.filter_map(|Key| State.BrowserTabs.Get(&Key))
			.filter_map(|Stored| BrowserTabFromStored(&Stored))
			.collect();

		if let Some(Active) = Tabs.iter().find(|Tab| Tab.Active) {
			return Ok(Some(Active.clone()));
		}

		Ok(Tabs.into_iter().next())
	}

	/// Returns every open browser tab.
	async fn GetBrowserTabs(
		&self,
	) -> Result<Vec<Window::DTO::BrowserTab>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		Ok(State
			.BrowserTabs
			.Keys()
			.into_iter()
			.filter_map(|Key| State.BrowserTabs.Get(&Key))
			.filter_map(|Stored| BrowserTabFromStored(&Stored))
			.collect())
	}

	/// Opens a browser tab, marks it active and returns its descriptor.
	async fn OpenBrowserTab(
		&self,

		URL:String,

		ViewColumn:Option<u32>,

		Options:Option<Value>,
	) -> Result<Window::DTO::BrowserTab, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if URL.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"URL".to_string(),

				Reason:"A browser tab requires a non-empty URL".to_string(),
			});
		}

		let ID = format!("browser-tab-{}", State.NextBrowserTabID.Next());

		let Options = Options.unwrap_or(Value::Null);

		for Key in State.BrowserTabs.Keys() {
			State.BrowserTabs.UpdateEntry(&Key, |Tab| {
				Tab.insert("active".to_string(), json!(false));
			});
		}

		let Stored = json!({
			"active": true,

			"favicon": Value::Null,

			"id": ID,

			"openedAt": NowMillis(),

			"options": Options.clone(),

			"state": if Options.is_null() { Value::Null } else { Options.clone() },

			"title": URL.clone(),

			"url": URL.clone(),

			"viewColumn": ViewColumn.map(|Column| json!(Column)).unwrap_or(Value::Null),
		});

		State.BrowserTabs.Insert(ID.clone(), Stored);

		if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),
			"ExtHostBrowsers$onDidOpenBrowserTab".to_string(),
			json!({
				"dto": {
					"favicon": Value::Null,
					"id": ID.clone(),
					"title": URL.clone(),
					"url": URL.clone(),
				},
			}),
		)
		.await
		{
			crate::dev_log!(
				"cocoon",
				"warn: [WindowProvider] onDidOpenBrowserTab failed: {:?}",
				Error
			);
		}

		if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),
			"ExtHostBrowsers$onDidChangeActiveBrowserTab".to_string(),
			json!({ "browserId": ID.clone() }),
		)
		.await
		{
			crate::dev_log!(
				"cocoon",
				"warn: [WindowProvider] onDidChangeActiveBrowserTab failed: \
				 {:?}",
				Error
			);
		}

		Ok(Window::DTO::BrowserTab {
			ID,

			URL:URL.clone(),

			Title:URL,

			ViewColumn,

			Active:true,

			State:if Options.is_null() { None } else { Some(Options) },
		})
	}

	/// Closes the browser tab identified by `BrowserID`.
	async fn CloseBrowserTab(
		&self,

		BrowserID:String,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Some(Removed) = State.BrowserTabs.Remove(&BrowserID) else {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"BrowserID".to_string(),

				Reason:format!("Unknown browser tab '{}'", BrowserID),
			});
		};

		if Removed.get("active").and_then(Value::as_bool).unwrap_or(false) {
			if let Some(Next) = State.BrowserTabs.Keys().into_iter().next() {
				State.BrowserTabs.UpdateEntry(&Next, |Tab| {
					Tab.insert("active".to_string(), json!(true));
				});

				if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
					"cocoon-main".to_string(),
					"ExtHostBrowsers$onDidChangeActiveBrowserTab".to_string(),
					json!({ "browserId": Next.clone() }),
				)
				.await
				{
					crate::dev_log!(
						"cocoon",
						"warn: [WindowProvider] \
						 onDidChangeActiveBrowserTab failed: {:?}",
						Error
					);
				}
			}
		}

		if let Err(Error) = crate::Vine::Client::SendNotification::Fn(
			"cocoon-main".to_string(),
			"ExtHostBrowsers$onDidCloseBrowserTab".to_string(),
			json!({ "browserId": BrowserID }),
		)
		.await
		{
			crate::dev_log!(
				"cocoon",
				"warn: [WindowProvider] onDidCloseBrowserTab failed: {:?}",
				Error
			);
		}

		Ok(())
	}

	/// Subscribes to active text editor changes.
	async fn OnDidChangeActiveTextEditor(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"window.onDidChangeActiveTextEditor",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to visible text editor changes.
	async fn OnDidChangeVisibleTextEditors(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"window.onDidChangeVisibleTextEditors",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to text editor selection changes.
	async fn OnDidChangeTextEditorSelection(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"window.onDidChangeTextEditorSelection",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to text editor visible-range changes.
	async fn OnDidChangeTextEditorVisibleRanges(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"window.onDidChangeTextEditorVisibleRanges",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to text editor option changes.
	async fn OnDidChangeTextEditorOptions(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"window.onDidChangeTextEditorOptions",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to text editor view-column changes.
	async fn OnDidChangeTextEditorViewColumn(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"window.onDidChangeTextEditorViewColumn",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to window state changes.
	async fn OnDidChangeWindowState(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"window.onDidChangeWindowState",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to active colour theme changes.
	async fn OnDidChangeActiveColorTheme(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"window.onDidChangeActiveColorTheme",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to tab changes.
	async fn OnDidChangeTabs(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"window.tabGroups.onDidChangeTabs",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to tab-group changes.
	async fn OnDidChangeTabGroups(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"window.tabGroups.onDidChangeTabGroups",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to active terminal changes.
	async fn OnDidChangeActiveTerminal(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"window.onDidChangeActiveTerminal",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to terminal-open events.
	async fn OnDidOpenTerminal(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"window.onDidOpenTerminal",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to terminal-close events.
	async fn OnDidCloseTerminal(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"window.onDidCloseTerminal",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to terminal-state changes.
	async fn OnDidChangeTerminalState(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"window.onDidChangeTerminalState",
			ListenerHandle,
		);

		Ok(())
	}

	/// Returns the active chat panel session resource.
	async fn GetActiveChatPanelSessionResource(
		&self,
	) -> Result<Option<Url>, Error_Common::Enum> {
		let Chat = &self.ApplicationState.Feature.MainThread.Chat;

		if let Some(Active) = Chat.ActiveChatSession.Get("workspace") {
			let Resource = Active
				.get("workspace")
				.or_else(|| Active.get("resource"))
				.or_else(|| Active.get("sessionResource"))
				.cloned();

			if let Some(Resource) = Resource {
				if let Some(Text) = URIText(&Resource) {
					if let Ok(Parsed) = Url::parse(&Text) {
						return Ok(Some(Parsed));
					}
				}

				if let Some(Text) = Resource
					.get("sessionResource")
					.or_else(|| Resource.get("resource"))
					.and_then(URIText)
				{
					if let Ok(Parsed) = Url::parse(&Text) {
						return Ok(Some(Parsed));
					}
				}
			}
		}

		for Key in Chat.Sessions.Keys() {
			let Some(Session) = Chat.Sessions.Get(&Key) else {
				continue;
			};

			let IsActive = Session
				.get("active")
				.or_else(|| Session.get("isActive"))
				.and_then(Value::as_bool)
				.unwrap_or(false);

			if !IsActive {
				continue;
			}

			let Resource = Session
				.get("resource")
				.or_else(|| Session.get("sessionResource"))
				.cloned()
				.and_then(|Value_| URIText(&Value_))
				.unwrap_or(Key);

			if let Ok(Parsed) = Url::parse(&Resource) {
				return Ok(Some(Parsed));
			}
		}

		Ok(None)
	}

	/// Subscribes to active chat panel session changes.
	async fn OnDidChangeActiveChatPanelSessionResource(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"window.onDidChangeActiveChatPanelSessionResource",
			ListenerHandle,
		);

		Ok(())
	}

	/// Returns the link-presentation rules derived from registered providers.
	async fn GetLinkPresentationRules(
		&self,
	) -> Result<Vec<Window::DTO::LinkPresentationRule>, Error_Common::Enum>
	{
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let mut Rules = Vec::new();

		for Key in State.LinkPresentationProviders.Keys() {
			let Some(Provider) = State.LinkPresentationProviders.Get(&Key)
			else {
				continue;
			};

			let ID = Provider
				.get("id")
				.and_then(Value::as_str)
				.map(str::to_string)
				.unwrap_or_else(|| Key.clone());

			let URIPattern = Provider
				.get("uriPattern")
				.or_else(|| Provider.get("pattern"))
				.and_then(Value::as_str)
				.unwrap_or(".*")
				.to_string();

			let Kind = Provider
				.get("kind")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			Rules.push(Window::DTO::LinkPresentationRule {
				ID,
				URIPattern,
				Kind,
			});
		}

		Ok(Rules)
	}

	/// Subscribes to link-presentation rule changes.
	async fn OnDidChangeLinkPresentationRules(
		&self,

		ListenerHandle:u32,
	) -> Result<(), Error_Common::Enum> {
		SubscriptionProvider::Subscribe(
			"window.onDidChangeLinkPresentationRules",
			ListenerHandle,
		);

		Ok(())
	}

	/// Creates a link-presentation watcher for `Resource` and returns its id.
	async fn CreateLinkPresentationWatcher(
		&self,

		ProviderID:String,

		Resource:Url,
	) -> Result<u32, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Known = State.LinkPresentationProviders.Contains(&ProviderID)
			|| State.LinkPresentationProviders.Values().iter().any(
				|Provider| {
					Provider.get("id").and_then(Value::as_str)
						== Some(ProviderID.as_str())
				},
			);

		if !Known {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ProviderID".to_string(),

				Reason:format!(
					"Unknown link-presentation provider '{}'",
					ProviderID
				),
			});
		}

		let WatcherID = State.NextWatcherID.Next() as u32;

		State.LinkPresentationWatchers.Insert(
			WatcherID.to_string(),
			json!({
				"createdAt": NowMillis(),

				"id": WatcherID,

				"presentation": Value::Null,

				"providerId": ProviderID,

				"resource": Resource.to_string(),
			}),
		);

		Ok(WatcherID)
	}

	/// Registers a link-presentation provider.
	async fn RegisterLinkPresentationProvider(
		&self,

		ProviderID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		if ProviderID.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"ProviderID".to_string(),

				Reason:"A link-presentation provider requires a non-empty id"
					.to_string(),
			});
		}

		let State = &self.ApplicationState.Feature.MainThread.Services;

		State.LinkPresentationProviders.Insert(
			ProviderID.clone(),
			json!({
				"handle": ProviderHandle,

				"id": ProviderID,

				"kind": "",

				"registeredAt": NowMillis(),

				"sidecar": SideCarIdentifier,

				"uriPattern": ".*",
			}),
		);

		Ok(())
	}

	/// Returns the native window handle bytes of the `main` window when
	/// available.
	async fn GetNativeHandle(
		&self,
	) -> Result<Option<Vec<u8>>, Error_Common::Enum> {
		#[cfg(target_os = "windows")]
		{
			use tauri::Manager;

			if let Some(Window_) =
				self.ApplicationHandle.get_webview_window("main")
			{
				if let Ok(Handle) = Window_.hwnd() {
					let Raw = Handle.0 as isize;

					return Ok(Some(Raw.to_ne_bytes().to_vec()));
				}
			}

			return Ok(None);
		}

		#[cfg(not(target_os = "windows"))]
		{
			Ok(None)
		}
	}

	/// Registers a profile-content handler.
	async fn RegisterProfileContentHandler(
		&self,

		HandlerID:String,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		if HandlerID.is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"HandlerID".to_string(),

				Reason:"A profile-content handler requires a non-empty id"
					.to_string(),
			});
		}

		let State = &self.ApplicationState.Feature.MainThread.Services;

		State.ProfileContentHandlers.Insert(
			HandlerID.clone(),
			json!({
				"description": Value::Null,

				"handle": ProviderHandle,

				"id": HandlerID,

				"name": HandlerID,

				"registeredAt": NowMillis(),

				"sidecar": SideCarIdentifier,
			}),
		);

		Ok(())
	}

	/// Registers a share provider for `SelectorDTO`.
	async fn RegisterShareProvider(
		&self,

		SelectorDTO:Value,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let ID = SelectorDTO
			.get("id")
			.or_else(|| SelectorDTO.get("providerId"))
			.or_else(|| SelectorDTO.get("provider"))
			.and_then(Value::as_str)
			.map(str::to_string)
			.unwrap_or_else(|| ProviderHandle.to_string());

		let Label = SelectorDTO
			.get("label")
			.or_else(|| SelectorDTO.get("title"))
			.and_then(Value::as_str)
			.map(str::to_string)
			.unwrap_or_else(|| ID.clone());

		let Priority =
			SelectorDTO.get("priority").and_then(Value::as_i64).unwrap_or(0)
				as i32;

		State.ShareProviders.Insert(
			ProviderHandle.to_string(),
			json!({
				"handle": ProviderHandle,

				"id": ID,

				"label": Label,

				"priority": Priority,

				"registeredAt": NowMillis(),

				"selector": SelectorDTO,

				"sidecar": SideCarIdentifier,
			}),
		);

		Ok(())
	}

	/// Returns every registered share provider.
	async fn GetShareProviders(
		&self,
	) -> Result<Vec<Window::DTO::ShareProvider>, Error_Common::Enum> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let mut Providers = Vec::new();

		for Key in State.ShareProviders.Keys() {
			let Some(Stored) = State.ShareProviders.Get(&Key) else {
				continue;
			};

			let ID = Stored
				.get("id")
				.and_then(Value::as_str)
				.map(str::to_string)
				.unwrap_or_else(|| Key.clone());

			let Label = Stored
				.get("label")
				.and_then(Value::as_str)
				.map(str::to_string)
				.unwrap_or_else(|| ID.clone());

			let Priority =
				Stored.get("priority").and_then(Value::as_i64).unwrap_or(0)
					as i32;

			Providers.push(Window::DTO::ShareProvider { ID, Label, Priority });
		}

		Providers.sort_by(|Left, Right| {
			Right.Priority.cmp(&Left.Priority).then(Left.ID.cmp(&Right.ID))
		});

		Ok(Providers)
	}
}
