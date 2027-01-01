//! # LibraryMountain::Environment::Interface::WindowProvider: `Window::SurfaceWindow` over live host state
//!
//! ## Contract
//!
//! - Implements `Common::Window::SurfaceWindow` for `MountainEnvironment` on
//!   top of `ApplicationState.Feature.MainThread.Editors` (text editors, tabs
//!   and groups), `ApplicationState.Workspace` (active document and window
//!   state), `ApplicationState.Feature.Terminals` and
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
//!   URI with `Error::Common::ErrorCommon::InvalidArgument` (mechanism:
//!   `Result`).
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
//! - Share registration is bookkeeping only: `MainThreadShare` and the ext-host
//!   `$provideShare` callback are owned by the stock workbench on the native
//!   route, Rest's telemetry-consent rewrite forces
//!   `workbench.experimental.share.enabled` off, and no Land share channel or
//!   Sky flow calls a provider; `RegisterShareProvider`/`GetShareProviders`
//!   never issue a reverse `$provideShare` call.

#[async_trait]
impl Window::SurfaceWindow for MountainEnvironment {
	/// Returns the active text editor from the active document and tracked
	/// editor records.
	async fn GetActiveTextEditor(
		&self,
	) -> Result<
		Option<Window::DTO::Editor::TextEditor::EditorTextEditor>,
		Error_Common::ErrorCommon,
	> {
		let ActiveURI = self.ApplicationState.Workspace.GetActiveDocumentURI();

		if let Some(Active) = StoredEditors::Fn(self, ActiveURI.as_deref())
			.iter()
			.find(|Editor| Editor.IsActive)
			.cloned()
		{
			return Ok(Some(Active));
		}

		if let Some(Active) = ActiveURI {
			return Ok(Some(
				Window::DTO::Editor::TextEditor::EditorTextEditor {
					DocumentURI: ParseURI::Fn(&Active)?,

					ViewColumn: 1,

					IsActive: true,

					IsVisible: true,

					Selections: Vec::new(),

					Options: json!({}),

					VisibleRanges: Vec::new(),
				},
			));
		}

		Ok(None)
	}

	/// Returns every visible text editor, including the active document when no
	/// record exists for it.
	async fn GetVisibleTextEditors(
		&self,
	) -> Result<
		Vec<Window::DTO::Editor::TextEditor::EditorTextEditor>,
		Error_Common::ErrorCommon,
	> {
		let ActiveURI = self.ApplicationState.Workspace.GetActiveDocumentURI();

		let mut Editors: Vec<
			Window::DTO::Editor::TextEditor::EditorTextEditor,
		> = StoredEditors::Fn(self, ActiveURI.as_deref())
			.into_iter()
			.filter(|Editor| Editor.IsVisible)
			.collect();

		if let Some(Active) = ActiveURI {
			let Present = Editors.iter().any(|Editor| {
				ParseURI::Fn(&Active)
					.map(|Parsed| Parsed == Editor.DocumentURI)
					.unwrap_or(false)
			});

			if !Present {
				if let Ok(DocumentURI) = ParseURI::Fn(&Active) {
					Editors.push(
						Window::DTO::Editor::TextEditor::EditorTextEditor {
							DocumentURI,

							ViewColumn: 1,

							IsActive: true,

							IsVisible: true,

							Selections: Vec::new(),

							Options: json!({}),

							VisibleRanges: Vec::new(),
						},
					);
				}
			}
		}

		Ok(Editors)
	}

	/// Shows the document at `DocumentURI`, records the active editor and emits
	/// `sky://window/showTextDocument`.
	async fn ShowTextDocument(
		&self,

		DocumentURI: Url,

		Options: Value,
	) -> Result<
		Window::DTO::Editor::TextEditor::EditorTextEditor,
		Error_Common::ErrorCommon,
	> {
		let URI = DocumentURI.to_string();

		let ViewColumn =
			Options.get("viewColumn").and_then(Value::as_u64).unwrap_or(1)
				as u32;

		let Registry =
			&self.ApplicationState.Feature.MainThread.Editors.TextEditors;

		let mut EditorKey: Option<String> = None;

		for Key in Registry.Keys() {
			if let Some(Stored) = Registry.Get(&Key) {
				if let Some(Existing) = EditorFromStored::Fn(&Stored) {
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

			crate::MainThreadWrite!(
				Registry,
				UpdateEntry(&OtherKey, move |Record| {
					Record.insert("active".to_string(), json!(false));
				})
			);
		}

		if !Registry.Contains(&Key) {
			crate::MainThreadWrite!(
				Registry,
				Insert(
					Key.clone(),
					json!({
						"id": Key,

						"selections": [],

						"uri": URI,

						"visibleRanges": [],
					}),
				)
			);
		}

		let OptionsForRecord = Options.clone();

		let URIForRecord = URI.clone();

		crate::MainThreadWrite!(
			Registry,
			UpdateEntry(&Key, move |Record| {
				Record.insert("active".to_string(), json!(true));

				Record.insert("visible".to_string(), json!(true));

				Record.insert("viewColumn".to_string(), json!(ViewColumn));

				Record.insert("options".to_string(), OptionsForRecord);

				Record.insert("uri".to_string(), json!(URIForRecord));
			})
		);

		#[cfg(not(feature = "ReactorWorkspaceState"))]
		self.ApplicationState.Workspace.SetActiveDocumentURI(Some(URI.clone()));

		#[cfg(feature = "ReactorWorkspaceState")]
		self.ApplicationState
			.Workspace
			.SetActiveDocumentURI(Some(URI.clone()))
			.await;

		let _ = crate::IPC::SkyEmit::LogSkyEmit(
			&self.ApplicationHandle,
			SkyEvent::Enum::WindowShowTextDocument.AsStr(),
			json!({ "uri": URI, "viewColumn": ViewColumn }),
		);

		Ok(Window::DTO::Editor::TextEditor::EditorTextEditor {
			DocumentURI,

			ViewColumn,

			IsActive: true,

			IsVisible: true,

			Selections: Vec::new(),

			Options,

			VisibleRanges: Vec::new(),
		})
	}

	/// Returns the active tab, deriving one from the active document when no
	/// tab record exists.
	async fn GetActiveTab(
		&self,
	) -> Result<Option<Window::DTO::Tab::Tab::TabTab>, Error_Common::ErrorCommon>
	{
		let Editors = &self.ApplicationState.Feature.MainThread.Editors;

		for Key in Editors.Tabs.Keys() {
			if let Some(Stored) = Editors.Tabs.Get(&Key) {
				let Tab = TabFromStored::Fn(&Key, &Stored);

				if Tab.IsActive {
					return Ok(Some(Tab));
				}
			}
		}

		if let Some(Active) =
			self.ApplicationState.Workspace.GetActiveDocumentURI()
		{
			if let Ok(DocumentURI) = ParseURI::Fn(&Active) {
				return Ok(Some(TabFromEditor::Fn(
					&Window::DTO::Editor::TextEditor::EditorTextEditor {
						DocumentURI,

						ViewColumn: 1,

						IsActive: true,

						IsVisible: true,

						Selections: Vec::new(),

						Options: json!({}),

						VisibleRanges: Vec::new(),
					},
				)));
			}
		}

		Ok(None)
	}

	/// Returns every tab and tab group.
	async fn GetTabs(
		&self,
	) -> Result<
		Window::DTO::Tab::TabGroups::TabTabGroups,
		Error_Common::ErrorCommon,
	> {
		Ok(BuildTabGroups::Fn(self))
	}

	/// Returns every tab group.
	async fn GetTabGroups(
		&self,
	) -> Result<
		Window::DTO::Tab::TabGroups::TabTabGroups,
		Error_Common::ErrorCommon,
	> {
		Ok(BuildTabGroups::Fn(self))
	}

	/// Returns the workspace window state.
	async fn GetWindowState(
		&self,
	) -> Result<
		Window::DTO::State::WindowState::StateWindowState,
		Error_Common::ErrorCommon,
	> {
		let Stored = self.ApplicationState.Workspace.GetWindowState();

		Ok(Window::DTO::State::WindowState::StateWindowState {
			Focused: Stored.IsFocused,

			Active: Stored.IsActive,
		})
	}

	/// Reads the active colour theme from configuration and classifies its
	/// kind.
	async fn GetActiveColorTheme(
		&self,
	) -> Result<
		Window::DTO::State::ColorTheme::StateColorTheme,
		Error_Common::ErrorCommon,
	> {
		let Configured = self
			.GetConfigurationValue(
				Some("workbench.colorTheme".to_string()),
				Overrides::DTOOverrides::default(),
			)
			.await?;

		let ID =
			Configured.as_str().unwrap_or("Default Dark Modern").to_string();

		let Lower = ID.to_lowercase();

		Ok(Window::DTO::State::ColorTheme::StateColorTheme {
			Kind: if Lower.contains("high contrast light") {
				Window::DTO::State::ColorThemeKind::StateColorThemeKind::HighContrastLight
			} else if Lower.contains("high contrast") {
				Window::DTO::State::ColorThemeKind::StateColorThemeKind::HighContrast
			} else if Lower.contains("light") {
				Window::DTO::State::ColorThemeKind::StateColorThemeKind::Light
			} else {
				Window::DTO::State::ColorThemeKind::StateColorThemeKind::Dark
			},
			Label: ID.clone(),
			ID,
		})
	}

	/// Returns the most recently created live terminal, or `None`.
	async fn GetActiveTerminal(
		&self,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		let All = self.ApplicationState.Feature.Terminals.GetAll();

		match All.keys().copied().max() {
			Some(ID) => {
				match All.get(&ID) {
					Some(Terminal) => Ok(Some(TerminalToValue::Fn(Terminal))),

					None => Ok(None),
				}
			},

			None => Ok(None),
		}
	}

	/// Returns every live terminal.
	async fn GetTerminals(
		&self,
	) -> Result<Vec<Value>, Error_Common::ErrorCommon> {
		let All = self.ApplicationState.Feature.Terminals.GetAll();

		let mut IDs: Vec<u64> = All.keys().copied().collect();

		IDs.sort_unstable();

		Ok(IDs
			.into_iter()
			.filter_map(|ID| All.get(&ID).map(TerminalToValue::Fn))
			.collect())
	}

	/// Creates a live quick-pick session and returns its handle.
	async fn CreateQuickPick(
		&self,

		Options: Option<Value>,
	) -> Result<u32, Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let ID = crate::MainThreadNext!(State.NextQuickPickID) as u32;

		let Options = Options.unwrap_or_else(|| json!({}));

		let mut Stored = json!({
			"activeItems": Options.get("activeItems").cloned().unwrap_or_else(|| json!([])),

			"canSelectMany": Options
				.get("canSelectMany")
				.or_else(|| Options.get("canPickMany"))
				.and_then(Value::as_bool)
				.unwrap_or(false),

			"createdAt": NowMillis::Fn(),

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

			MergeSessionOptions::Fn(Target, Source);
		}

		crate::MainThreadWrite!(
			State.QuickPickSessions,
			Insert(ID.to_string(), Stored)
		);

		Ok(ID)
	}

	/// Creates a live input-box session and returns its handle.
	async fn CreateInputBox(
		&self,

		Options: Option<Value>,
	) -> Result<u32, Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let ID = crate::MainThreadNext!(State.NextInputBoxID) as u32;

		let Options = Options.unwrap_or_else(|| json!({}));

		let mut Stored = json!({
			"createdAt": NowMillis::Fn(),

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

			MergeSessionOptions::Fn(Target, Source);
		}

		crate::MainThreadWrite!(
			State.InputBoxSessions,
			Insert(ID.to_string(), Stored)
		);

		Ok(ID)
	}

	/// Merges `Options` into the quick-pick session and re-emits it when
	/// visible.
	async fn UpdateQuickPick(
		&self,

		SessionID: u32,

		Options: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Some(Current) = State.QuickPickSessions.Get(&SessionID.to_string())
		else {
			return Err(UnknownSession::Fn("quick-pick", SessionID));
		};

		let mut Updated = Current.clone();

		if let (Some(Target), Some(Source)) =
			(Updated.as_object_mut(), Options.as_object())
		{
			MergeSessionOptions::Fn(Target, Source);
		}

		crate::MainThreadWrite!(
			State.QuickPickSessions,
			Insert(SessionID.to_string(), Updated.clone())
		);

		if Updated.get("visible").and_then(Value::as_bool).unwrap_or(false) {
			EmitQuickPick::Fn(self, SessionID, &Updated, true);
		}

		Ok(())
	}

	/// Merges `Options` into the input-box session and re-emits it when
	/// visible.
	async fn UpdateInputBox(
		&self,

		SessionID: u32,

		Options: Value,
	) -> Result<(), Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Some(Current) = State.InputBoxSessions.Get(&SessionID.to_string())
		else {
			return Err(UnknownSession::Fn("input-box", SessionID));
		};

		let mut Updated = Current.clone();

		if let (Some(Target), Some(Source)) =
			(Updated.as_object_mut(), Options.as_object())
		{
			MergeSessionOptions::Fn(Target, Source);
		}

		crate::MainThreadWrite!(
			State.InputBoxSessions,
			Insert(SessionID.to_string(), Updated.clone())
		);

		if Updated.get("visible").and_then(Value::as_bool).unwrap_or(false) {
			EmitInputBox::Fn(self, SessionID, &Updated, true);
		}

		Ok(())
	}

	/// Replaces the quick-pick item list and re-emits the session when visible.
	async fn SetQuickPickItems(
		&self,

		SessionID: u32,

		Items: Vec<Value>,
	) -> Result<(), Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Some(Current) = State.QuickPickSessions.Get(&SessionID.to_string())
		else {
			return Err(UnknownSession::Fn("quick-pick", SessionID));
		};

		let mut Updated = Current.clone();

		if let Some(Object) = Updated.as_object_mut() {
			Object.insert("items".to_string(), json!(Items));
		}

		crate::MainThreadWrite!(
			State.QuickPickSessions,
			Insert(SessionID.to_string(), Updated.clone())
		);

		if Updated.get("visible").and_then(Value::as_bool).unwrap_or(false) {
			EmitQuickPick::Fn(self, SessionID, &Updated, true);
		}

		Ok(())
	}

	/// Replaces the quick-pick active items and re-emits the session when
	/// visible.
	async fn SetQuickPickActiveItems(
		&self,

		SessionID: u32,

		ActiveItems: Vec<Value>,
	) -> Result<(), Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Some(Current) = State.QuickPickSessions.Get(&SessionID.to_string())
		else {
			return Err(UnknownSession::Fn("quick-pick", SessionID));
		};

		let mut Updated = Current.clone();

		if let Some(Object) = Updated.as_object_mut() {
			Object.insert("activeItems".to_string(), json!(ActiveItems));
		}

		crate::MainThreadWrite!(
			State.QuickPickSessions,
			Insert(SessionID.to_string(), Updated.clone())
		);

		if Updated.get("visible").and_then(Value::as_bool).unwrap_or(false) {
			EmitQuickPick::Fn(self, SessionID, &Updated, true);
		}

		Ok(())
	}

	/// Sets or clears the quick-pick validation message and severity.
	async fn SetQuickPickValidationMessage(
		&self,

		SessionID: u32,

		Message: Option<String>,

		Severity: Option<u8>,
	) -> Result<(), Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Some(Current) = State.QuickPickSessions.Get(&SessionID.to_string())
		else {
			return Err(UnknownSession::Fn("quick-pick", SessionID));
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

		crate::MainThreadWrite!(
			State.QuickPickSessions,
			Insert(SessionID.to_string(), Updated.clone())
		);

		if Updated.get("visible").and_then(Value::as_bool).unwrap_or(false) {
			EmitQuickPick::Fn(self, SessionID, &Updated, true);
		}

		Ok(())
	}

	/// Validates `Input` against the input-box session's rule and stores the
	/// result.
	async fn ValidateInputBox(
		&self,

		SessionID: u32,

		Input: String,
	) -> Result<Option<Value>, Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Some(Current) = State.InputBoxSessions.Get(&SessionID.to_string())
		else {
			return Err(UnknownSession::Fn("input-box", SessionID));
		};

		let Validator =
			Current.get("validation").cloned().unwrap_or(Value::Null);

		let Outcome = ValidateAgainst::Fn(&Validator, &Input);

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

		crate::MainThreadWrite!(
			State.InputBoxSessions,
			Insert(SessionID.to_string(), Updated.clone())
		);

		if Updated.get("visible").and_then(Value::as_bool).unwrap_or(false) {
			EmitInputBox::Fn(self, SessionID, &Updated, true);
		}

		Ok(Outcome.map(
			|(Message, Severity)| json!({ "content": Message, "severity": Severity }),
		))
	}

	/// Shows the quick-pick or input-box session identified by `SessionID`.
	async fn ShowQuickInput(
		&self,

		SessionID: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if let Some(Current) =
			State.QuickPickSessions.Get(&SessionID.to_string())
		{
			let mut Updated = Current.clone();

			if let Some(Object) = Updated.as_object_mut() {
				Object.insert("visible".to_string(), json!(true));
			}

			crate::MainThreadWrite!(
				State.QuickPickSessions,
				Insert(SessionID.to_string(), Updated.clone())
			);

			EmitQuickPick::Fn(self, SessionID, &Updated, true);

			return Ok(());
		}

		if let Some(Current) =
			State.InputBoxSessions.Get(&SessionID.to_string())
		{
			let mut Updated = Current.clone();

			if let Some(Object) = Updated.as_object_mut() {
				Object.insert("visible".to_string(), json!(true));
			}

			crate::MainThreadWrite!(
				State.InputBoxSessions,
				Insert(SessionID.to_string(), Updated.clone())
			);

			EmitInputBox::Fn(self, SessionID, &Updated, true);

			return Ok(());
		}

		Err(UnknownSession::Fn("quick-input", SessionID))
	}

	/// Hides the quick-pick or input-box session identified by `SessionID`.
	async fn HideQuickInput(
		&self,

		SessionID: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if let Some(Current) =
			State.QuickPickSessions.Get(&SessionID.to_string())
		{
			let mut Updated = Current.clone();

			if let Some(Object) = Updated.as_object_mut() {
				Object.insert("visible".to_string(), json!(false));
			}

			crate::MainThreadWrite!(
				State.QuickPickSessions,
				Insert(SessionID.to_string(), Updated.clone())
			);

			EmitQuickPickHide::Fn(self, SessionID, &Updated, false);

			return Ok(());
		}

		if let Some(Current) =
			State.InputBoxSessions.Get(&SessionID.to_string())
		{
			let mut Updated = Current.clone();

			if let Some(Object) = Updated.as_object_mut() {
				Object.insert("visible".to_string(), json!(false));
			}

			crate::MainThreadWrite!(
				State.InputBoxSessions,
				Insert(SessionID.to_string(), Updated.clone())
			);

			EmitInputBoxHide::Fn(self, SessionID, &Updated, false);

			return Ok(());
		}

		Err(UnknownSession::Fn("quick-input", SessionID))
	}

	/// Disposes the quick-pick or input-box session; disposing an unknown
	/// session is an idempotent no-op.
	async fn DisposeQuickInput(
		&self,

		SessionID: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if let Some(Removed) = crate::MainThreadWrite!(
			State.QuickPickSessions,
			Remove(&SessionID.to_string())
		) {
			EmitQuickPickHide::Fn(self, SessionID, &Removed, true);

			return Ok(());
		}

		if let Some(Removed) = crate::MainThreadWrite!(
			State.InputBoxSessions,
			Remove(&SessionID.to_string())
		) {
			EmitInputBoxHide::Fn(self, SessionID, &Removed, true);
		}

		Ok(())
	}

	/// Returns the stored quick-pick session snapshot, or `None`.
	async fn GetQuickPickSession(
		&self,

		SessionID: u32,
	) -> Result<
		Option<Window::DTO::Session::QuickPickSession::SessionQuickPickSession>,
		Error_Common::ErrorCommon,
	> {
		Ok((&self.ApplicationState.Feature.MainThread.Services)
			.QuickPickSessions
			.Get(&SessionID.to_string())
			.map(|Stored| QuickPickFromStored::Fn(SessionID, &Stored)))
	}

	/// Returns the stored input-box session snapshot, or `None`.
	async fn GetInputBoxSession(
		&self,

		SessionID: u32,
	) -> Result<
		Option<Window::DTO::Session::InputBoxSession::SessionInputBoxSession>,
		Error_Common::ErrorCommon,
	> {
		Ok((&self.ApplicationState.Feature.MainThread.Services)
			.InputBoxSessions
			.Get(&SessionID.to_string())
			.map(|Stored| InputBoxFromStored::Fn(SessionID, &Stored)))
	}

	/// Returns the active browser tab, or the first open one when none is
	/// marked active.
	async fn GetActiveBrowserTab(
		&self,
	) -> Result<
		Option<Window::DTO::Session::BrowserTab::SessionBrowserTab>,
		Error_Common::ErrorCommon,
	> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Tabs: Vec<Window::DTO::Session::BrowserTab::SessionBrowserTab> =
			State
				.BrowserTabs
				.Keys()
				.into_iter()
				.filter_map(|Key| State.BrowserTabs.Get(&Key))
				.filter_map(|Stored| BrowserTabFromStored::Fn(&Stored))
				.collect();

		if let Some(Active) = Tabs.iter().find(|Tab| Tab.Active) {
			return Ok(Some(Active.clone()));
		}

		Ok(Tabs.into_iter().next())
	}

	/// Returns every open browser tab.
	async fn GetBrowserTabs(
		&self,
	) -> Result<
		Vec<Window::DTO::Session::BrowserTab::SessionBrowserTab>,
		Error_Common::ErrorCommon,
	> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		Ok(State
			.BrowserTabs
			.Keys()
			.into_iter()
			.filter_map(|Key| State.BrowserTabs.Get(&Key))
			.filter_map(|Stored| BrowserTabFromStored::Fn(&Stored))
			.collect())
	}

	/// Opens a browser tab, marks it active and returns its descriptor.
	async fn OpenBrowserTab(
		&self,

		URL: String,

		ViewColumn: Option<u32>,

		Options: Option<Value>,
	) -> Result<
		Window::DTO::Session::BrowserTab::SessionBrowserTab,
		Error_Common::ErrorCommon,
	> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if URL.is_empty() {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "URL".to_string(),

				Reason: "A browser tab requires a non-empty URL".to_string(),
			});
		}

		let ID = format!(
			"browser-tab-{}",
			crate::MainThreadNext!(State.NextBrowserTabID)
		);

		let Options = Options.unwrap_or(Value::Null);

		for Key in State.BrowserTabs.Keys() {
			crate::MainThreadWrite!(
				State.BrowserTabs,
				UpdateEntry(&Key, |Tab| {
					Tab.insert("active".to_string(), json!(false));
				})
			);
		}

		let Stored = json!({
			"active": true,

			"favicon": Value::Null,

			"id": ID,

			"openedAt": NowMillis::Fn(),

			"options": Options.clone(),

			"state": if Options.is_null() { Value::Null } else { Options.clone() },

			"title": URL.clone(),

			"url": URL.clone(),

			"viewColumn": ViewColumn.map(|Column| json!(Column)).unwrap_or(Value::Null),
		});

		crate::MainThreadWrite!(State.BrowserTabs, Insert(ID.clone(), Stored));

		M!(Vine::Client::Dispatch::SendNotification::Fn(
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
		.await |> Best_Effort(|Error| crate::dev_log!(
				"cocoon",

				"warn: [WindowProvider] onDidOpenBrowserTab failed: {:?}",

				Error
			)));

		M!(Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),

			"ExtHostBrowsers$onDidChangeActiveBrowserTab".to_string(),

			json!({ "browserId": ID.clone() }),
		)
		.await |> Best_Effort(|Error| crate::dev_log!(
				"cocoon",

				"warn: [WindowProvider] onDidChangeActiveBrowserTab failed: \
				 {:?}",
				Error
			)));

		Ok(Window::DTO::Session::BrowserTab::SessionBrowserTab {
			ID,

			URL: URL.clone(),

			Title: URL,

			ViewColumn,

			Active: true,

			State: if Options.is_null() { None } else { Some(Options) },
		})
	}

	/// Closes the browser tab identified by `BrowserID`.
	async fn CloseBrowserTab(
		&self,

		BrowserID: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let Some(Removed) =
			crate::MainThreadWrite!(State.BrowserTabs, Remove(&BrowserID))
		else {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "BrowserID".to_string(),

				Reason: format!("Unknown browser tab '{}'", BrowserID),
			});
		};

		if Removed.get("active").and_then(Value::as_bool).unwrap_or(false) {
			if let Some(Next) = State.BrowserTabs.Keys().into_iter().next() {
				crate::MainThreadWrite!(
					State.BrowserTabs,
					UpdateEntry(&Next, |Tab| {
						Tab.insert("active".to_string(), json!(true));
					})
				);

				M!(Vine::Client::Dispatch::SendNotification::Fn(
					"cocoon-main".to_string(),

					"ExtHostBrowsers$onDidChangeActiveBrowserTab"
						.to_string(),

					json!({ "browserId": Next.clone() }),
				)
				.await |> Best_Effort(|Error| crate::dev_log!(
					"cocoon",

					"warn: [WindowProvider] \
					 onDidChangeActiveBrowserTab failed: {:?}",
					Error
				)));
			}
		}

		M!(Vine::Client::Dispatch::SendNotification::Fn(
			"cocoon-main".to_string(),

			"ExtHostBrowsers$onDidCloseBrowserTab".to_string(),

			json!({ "browserId": BrowserID }),
		)
		.await |> Best_Effort(|Error| crate::dev_log!(
				"cocoon",

				"warn: [WindowProvider] onDidCloseBrowserTab failed: {:?}",

				Error
			)));

		Ok(())
	}

	/// Subscribes to active text editor changes.
	async fn OnDidChangeActiveTextEditor(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"window.onDidChangeActiveTextEditor",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to visible text editor changes.
	async fn OnDidChangeVisibleTextEditors(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"window.onDidChangeVisibleTextEditors",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to text editor selection changes.
	async fn OnDidChangeTextEditorSelection(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"window.onDidChangeTextEditorSelection",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to text editor visible-range changes.
	async fn OnDidChangeTextEditorVisibleRanges(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"window.onDidChangeTextEditorVisibleRanges",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to text editor option changes.
	async fn OnDidChangeTextEditorOptions(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"window.onDidChangeTextEditorOptions",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to text editor view-column changes.
	async fn OnDidChangeTextEditorViewColumn(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"window.onDidChangeTextEditorViewColumn",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to window state changes.
	async fn OnDidChangeWindowState(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"window.onDidChangeWindowState",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to active colour theme changes.
	async fn OnDidChangeActiveColorTheme(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"window.onDidChangeActiveColorTheme",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to tab changes.
	async fn OnDidChangeTabs(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"window.tabGroups.onDidChangeTabs",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to tab-group changes.
	async fn OnDidChangeTabGroups(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"window.tabGroups.onDidChangeTabGroups",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to active terminal changes.
	async fn OnDidChangeActiveTerminal(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"window.onDidChangeActiveTerminal",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to terminal-open events.
	async fn OnDidOpenTerminal(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"window.onDidOpenTerminal",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to terminal-close events.
	async fn OnDidCloseTerminal(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"window.onDidCloseTerminal",
			ListenerHandle,
		);

		Ok(())
	}

	/// Subscribes to terminal-state changes.
	async fn OnDidChangeTerminalState(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"window.onDidChangeTerminalState",
			ListenerHandle,
		);

		Ok(())
	}

	/// Returns the active chat panel session resource.
	async fn GetActiveChatPanelSessionResource(
		&self,
	) -> Result<Option<Url>, Error_Common::ErrorCommon> {
		let Chat = &self.ApplicationState.Feature.MainThread.Chat;

		if let Some(Active) = Chat.ActiveChatSession.Get("workspace") {
			if let Some(Resource) = Active
				.get("workspace")
				.or_else(|| Active.get("resource"))
				.or_else(|| Active.get("sessionResource"))
				.cloned()
			{
				if let Some(Text) = URIText::Fn(&Resource) {
					if let Ok(Parsed) = Url::parse(&Text) {
						return Ok(Some(Parsed));
					}
				}

				if let Some(Text) = Resource
					.get("sessionResource")
					.or_else(|| Resource.get("resource"))
					.and_then(URIText::Fn)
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

			if !Session
				.get("active")
				.or_else(|| Session.get("isActive"))
				.and_then(Value::as_bool)
				.unwrap_or(false)
			{
				continue;
			}

			if let Ok(Parsed) = Url::parse(
				&Session
					.get("resource")
					.or_else(|| Session.get("sessionResource"))
					.cloned()
					.and_then(|Value_| URIText::Fn(&Value_))
					.unwrap_or(Key),
			) {
				return Ok(Some(Parsed));
			}
		}

		Ok(None)
	}

	/// Subscribes to active chat panel session changes.
	async fn OnDidChangeActiveChatPanelSessionResource(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"window.onDidChangeActiveChatPanelSessionResource",
			ListenerHandle,
		);

		Ok(())
	}

	/// Returns the link-presentation rules derived from registered providers.
	async fn GetLinkPresentationRules(
		&self,
	) -> Result<
		Vec<Window::DTO::Link::LinkPresentationRule::LinkLinkPresentationRule>,
		Error_Common::ErrorCommon,
	> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		let mut Rules = Vec::new();

		for Key in State.LinkPresentationProviders.Keys() {
			let Some(Provider) = State.LinkPresentationProviders.Get(&Key)
			else {
				continue;
			};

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

			Rules.push(Window::DTO::Link::LinkPresentationRule::LinkLinkPresentationRule {
				ID:Provider
					.get("id")
					.and_then(Value::as_str)
					.map(str::to_string)
					.unwrap_or_else(|| Key.clone()),
				URIPattern,
				Kind,
			});
		}

		Ok(Rules)
	}

	/// Subscribes to link-presentation rule changes.
	async fn OnDidChangeLinkPresentationRules(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Error_Common::ErrorCommon> {
		SubscriptionProvider::Subscribe::Fn(
			"window.onDidChangeLinkPresentationRules",
			ListenerHandle,
		);

		Ok(())
	}

	/// Creates a link-presentation watcher for `Resource` and returns its id.
	async fn CreateLinkPresentationWatcher(
		&self,

		ProviderID: String,

		Resource: Url,
	) -> Result<u32, Error_Common::ErrorCommon> {
		let State = &self.ApplicationState.Feature.MainThread.Services;

		if !(State.LinkPresentationProviders.Contains(&ProviderID)
			|| State.LinkPresentationProviders.Values().iter().any(
				|Provider| {
					Provider.get("id").and_then(Value::as_str)
						== Some(ProviderID.as_str())
				},
			)) {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "ProviderID".to_string(),

				Reason: format!(
					"Unknown link-presentation provider '{}'",
					ProviderID
				),
			});
		}

		let WatcherID = crate::MainThreadNext!(State.NextWatcherID) as u32;

		crate::MainThreadWrite!(
			State.LinkPresentationWatchers,
			Insert(
				WatcherID.to_string(),
				json!({
					"createdAt": NowMillis::Fn(),

					"id": WatcherID,

					"presentation": Value::Null,

					"providerId": ProviderID,

					"resource": Resource.to_string(),
				}),
			)
		);

		Ok(WatcherID)
	}

	/// Registers a link-presentation provider.
	async fn RegisterLinkPresentationProvider(
		&self,

		ProviderID: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		if ProviderID.is_empty() {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "ProviderID".to_string(),

				Reason: "A link-presentation provider requires a non-empty id"
					.to_string(),
			});
		}

		crate::MainThreadWrite!(
			(&self.ApplicationState.Feature.MainThread.Services)
				.LinkPresentationProviders,
			Insert(
				ProviderID.clone(),
				json!({
					"handle": ProviderHandle,

					"id": ProviderID,

					"kind": "",

					"registeredAt": NowMillis::Fn(),

					"sidecar": SideCarIdentifier,

					"uriPattern": ".*",
				}),
			)
		);

		Ok(())
	}

	/// Returns the native window handle bytes of the `main` window when
	/// available.
	async fn GetNativeHandle(
		&self,
	) -> Result<Option<Vec<u8>>, Error_Common::ErrorCommon> {
		#[cfg(target_os = "windows")]
		{
			if let Some(Window_) =
				self.ApplicationHandle.get_webview_window("main")
			{
				if let Ok(Handle) = Window_.hwnd() {
					return Ok(Some(
						(Handle.0 as isize).to_ne_bytes().to_vec(),
					));
				}
			}

			return Ok(None);

			use tauri::Manager;
		}

		#[cfg(not(target_os = "windows"))]
		{
			Ok(None)
		}
	}

	/// Registers a profile-content handler.
	async fn RegisterProfileContentHandler(
		&self,

		HandlerID: String,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		if HandlerID.is_empty() {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "HandlerID".to_string(),

				Reason: "A profile-content handler requires a non-empty id"
					.to_string(),
			});
		}

		crate::MainThreadWrite!(
			(&self.ApplicationState.Feature.MainThread.Services)
				.ProfileContentHandlers,
			Insert(
				HandlerID.clone(),
				json!({
					"description": Value::Null,

					"handle": ProviderHandle,

					"id": HandlerID,

					"name": HandlerID,

					"registeredAt": NowMillis::Fn(),

					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}

	/// Registers a share provider for `SelectorDTO`.
	async fn RegisterShareProvider(
		&self,

		SelectorDTO: Value,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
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

		crate::MainThreadWrite!(
			(&self.ApplicationState.Feature.MainThread.Services).ShareProviders,
			Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,

					"id": ID,

					"label": Label,

					"priority": (SelectorDTO.get("priority").and_then(Value::as_i64).unwrap_or(0)
					as i32),

					"registeredAt": NowMillis::Fn(),

					"selector": SelectorDTO,

					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}

	/// Returns every registered share provider.
	async fn GetShareProviders(
		&self,
	) -> Result<
		Vec<Window::DTO::Share::ShareProvider::ShareShareProvider>,
		Error_Common::ErrorCommon,
	> {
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

			Providers.push(
				Window::DTO::Share::ShareProvider::ShareShareProvider {
					ID,
					Label,
					Priority: Stored
						.get("priority")
						.and_then(Value::as_i64)
						.unwrap_or(0) as i32,
				},
			);
		}

		Providers.sort_by(|Left, Right| {
			Right.Priority.cmp(&Left.Priority).then(Left.ID.cmp(&Right.ID))
		});

		Ok(Providers)
	}
}

pub mod Session;

pub mod Editor;

pub mod QuickPick;

pub mod Convert;

use Common::{
	Configuration::{DTO::Overrides, Provider::ConfigurationProvider as _},
	Error::Common as Error_Common,
	IPC::SkyEvent,
	Window,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use tauri::Emitter;
use url::Url;
pub use Session::*;
pub use Editor::*;
pub use QuickPick::*;
pub use Convert::*;

use super::super::MountainEnvironment::{
	MountainEnvironment,
	SubscriptionProvider,
};
