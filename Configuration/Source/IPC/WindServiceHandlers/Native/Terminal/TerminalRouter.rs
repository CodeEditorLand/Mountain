//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::TerminalRouter: terminal command dispatch
//!
//! ## Contract
//!
//! - `route(<RunTime>, <ApplicationHandle>, <Command>, <Arguments>) ->
//!   Option<Result<Value, String>>`: dispatches `terminal:*` and `localPty:*`
//!   commands to sibling handlers or inline handlers and returns `Some(result)`
//!   for a handled command.
//! - `MUST` return `None` for an unhandled command (mechanism: `Fallback: None`
//!   in `Compositional::Lookup!`).
//! - `MUST` keep `localPty:createProcess` as a bare integer id and
//!   `localPty:spawn` as the full `{id, name, pid}` shape.
//! - `localPty:updateProperty` forwards property 2/3 (title) as
//!   `$acceptTerminalTitleChange` and property 5 (shell type) as
//!   `$acceptTerminalShellType` to Cocoon in addition to storing the value and
//!   emitting `sky://terminal/property-changed`; the Cocoon notification is
//!   fallback-only and suppressed while
//!   `Cocoon::NativeExtensionHostRPC::IsActive()` (the stock renderer's
//!   `MainThreadTerminalService` owns title/shell-type/active/shell-integration
//!   forwarding on the native path).
//! - `localPty:installAutoReply` accepts the object payload (`{ match, answer |
//!   reply, useCustomAnswer }`) and the upstream positional `[match, reply,
//!   useCustomAnswer?]` shape, ignores an empty match or answer, and stores the
//!   rule in `Terminals.AutoReplies`. A `useCustomAnswer: true` rule replaces a
//!   default rule with the same `match`; a default rule never replaces an
//!   existing custom rule.
//! - `localPty:start` marks the terminal started and replays its buffered PTY
//!   output as `sky://terminal/data` after the re-emitted
//!   `sky://terminal/create`, so early output (for example PowerShell's
//!   `ESC[6n` cursor query) is not dropped before the workbench inserts the PTY
//!   into `_ptys`.
//! - Refuses unreadable layout storage by logging and returning `null`
//!   (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not validate payload shapes beyond the coercers it calls.
//! - Does not implement terminal host features Mountain lacks (detached
//!   pty-host, WSL path translation); those commands acknowledge with `null` or
//!   an empty array.
//! - `localPty:installAutoReply` does not model the workbench `ownerId`: a rule
//!   belongs to the session and `uninstallAllAutoReplies` clears every rule.
//! - `route` returns `Option`, so an unknown command is not an error here.
//! - Under `ReactorBestEffort` the fire-and-forget Cocoon notifications are
//!   submitted to the bounded best-effort proactor
//!   (`Shared::Utilities::ReactorNotify::Notify`) and a non-accepted outcome is
//!   logged with its bounded detail and kind; with the feature off the original
//!   awaited `SendNotification::Fn` calls are preserved.
//! - The emit goes through `IPC::SkyEmit::LogSkyEmit`, which logs the outcome
//!   and counts a failed emit as a bounded gap under `ReactorBestEffort`; the
//!   emit result is still not returned to the caller.

/// Notify a Cocoon sidecar without letting delivery block the caller.
///
/// With `ReactorBestEffort` enabled the notification is submitted to the
/// bounded best-effort proactor through `ReactorNotify::Notify`, which is
/// synchronous and non-blocking; accepted outcomes (`Queued`/`Delivered`) are
/// silent and any other outcome is logged with its bounded detail and kind.
/// With the feature off the original direct
/// `SendNotification::Fn(...).await` call is preserved and its result is
/// ignored, exactly like the `let _ =` sites it replaces.
///
/// Under the native extension-host RPC relay the stock renderer's
/// `MainThreadTerminalService` / `MainThreadTerminalShellIntegration` own these
/// flows, so the macro expands to a no-op; the non-native fallback keeps the
/// Cocoon notification.
macro_rules! NotifyCocoon {

	($Method:expr, $Payload:expr) => {{
		if !crate::IPC::WindServiceHandlers::ExtensionManagement::Cocoon::NativeExtensionHostRPC::IsActive() {
			#[cfg(feature = "ReactorBestEffort")]
			{
				crate::IPC::WindServiceHandlers::Shared::Utilities::ReactorNotify::Notify("cocoon-main", $Method, $Payload);
			}

			#[cfg(not(feature = "ReactorBestEffort"))]
			let _ = Vine::Client::Dispatch::SendNotification::Fn(
				"cocoon-main".to_string(),

				$Method.to_string(),

				$Payload,
			)
			.await;
		}
	}};
}

/// Routes terminal and localPty commands. Returns Some(result) for handled
/// commands, None otherwise.
pub(crate) async fn route(
	RunTime: Arc<ApplicationRunTime>,

	ApplicationHandle: tauri::AppHandle,

	command: &str,

	Arguments: Vec<Value>,
) -> Option<Result<Value, String>> {
	Compositional::Lookup! {
		Match: command,

		Rows: {
			// Terminal commands
			Store::Foundation::Vocabulary::IPC::Terminal::Create::Const => {
				dev_log!("terminal", "{}", Store::Foundation::Vocabulary::IPC::Terminal::Create::Const);

				Some(TerminalCreate(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Terminal::Send_Text::Const => {
				dev_log!("terminal", "{}", Store::Foundation::Vocabulary::IPC::Terminal::Send_Text::Const);

				Some(TerminalSendText(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Terminal::Dispose::Const => {
				dev_log!("terminal", "{}", Store::Foundation::Vocabulary::IPC::Terminal::Dispose::Const);

				Some(TerminalDispose(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Terminal::Show::Const => {
				dev_log!("terminal", "{}", Store::Foundation::Vocabulary::IPC::Terminal::Show::Const);

				Some(TerminalShow(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Terminal::Hide::Const => {
				dev_log!("terminal", "{}", Store::Foundation::Vocabulary::IPC::Terminal::Hide::Const);

				Some(TerminalHide(RunTime.clone(), Arguments).await)
			},

			// Local PTY (terminal) commands
			Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Profiles::Const => {
				dev_log!("terminal", "{}", Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Profiles::Const);

				Some(LocalPTYGetProfiles().await)
			},

			Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Default_System_Shell::Const => {
				dev_log!("terminal", "localPty:getDefaultSystemShell");

				Some(LocalPTYGetDefaultShell().await)
			},

			// `ILocalPTYService.getTerminalLayoutInfo` - return the persisted
			// layout snapshot so the workbench restores the terminal panel
			// (active tab, split dimensions) across window reloads.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Terminal_Layout_Info::Const => {
				dev_log!("terminal", "localPty:getTerminalLayoutInfo");

				let Store:Arc<dyn Storage::Provider::StorageProviderTrait> =
					RunTime.Environment.Require();

				let result = match Store
					.GetStorageValue(false, Store::Foundation::Vocabulary::IPC::Terminal::Layout_Info::Const)
					.await
				{
					Ok(Some(Stored)) => {
						let WorkspaceID = RunTime
							.Environment
							.ApplicationState
							.GetWorkSpaceIdentifier()
							.unwrap_or_default();

						let WorkspaceName = RunTime
							.Environment
							.ApplicationState
							.Workspace
							.GetWorkSpaceFolders()
							.first()
							.map(|Folder| Folder.Name.clone())
							.unwrap_or_default();

						let Terminals = RunTime
							.Environment
							.ApplicationState
							.Feature
							.Terminals
							.GetAll();

						Ok(ExpandTerminalLayout(
							&Stored,

							&Terminals,

							&WorkspaceID,

							&WorkspaceName,
						))
					},

					Ok(None) => Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")),

					Err(Error) => {
						dev_log!(
							"terminal",

							"warn: [getTerminalLayoutInfo] storage read failed: {}",

							Error
						);

						Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter"))
					},
				};

				Some(result)
			},

			// `ILocalPTYService.setTerminalLayoutInfo` - persist the layout
			// snapshot so `getTerminalLayoutInfo` can replay it on next boot.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Set_Terminal_Layout_Info::Const => {
				dev_log!("terminal", "localPty:setTerminalLayoutInfo");

				let Store:Arc<dyn Storage::Provider::StorageProviderTrait> =
					RunTime.Environment.Require();

				let Payload = ArgVal(&Arguments, 0);

				let _ = Store
					.UpdateStorageValue(
						false,

						Store::Foundation::Vocabulary::IPC::Terminal::Layout_Info::Const.to_string(),

						Some(Payload),
					)
					.await;

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")))
			},

			Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Performance_Marks::Const => {
				dev_log!("terminal", "localPty:getPerformanceMarks");

				Some(Ok(json!([])))
			},

			Store::Foundation::Vocabulary::IPC::Local_PTY::Reduce_Connection_Grace_Time::Const => {
				dev_log!("terminal", "localPty:reduceConnectionGraceTime");

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")))
			},

			Store::Foundation::Vocabulary::IPC::Local_PTY::List_Processes::Const => {
				dev_log!("terminal", "{}", Store::Foundation::Vocabulary::IPC::Local_PTY::List_Processes::Const);

				// `IPTYService.listProcesses` returns `IProcessDetails[]`
				// (`vs/platform/terminal/common/terminal.ts`). The
				// workbench uses it for terminal-tab tooltips and the
				// reconnect-on-reload flow. Build entries from the live
				// PTY registry; `isOrphan:false` because Mountain spawns
				// PTYs in-process (they die with us, so there is never a
				// detached pty-host process to revive from).
				let Terminals =
					RunTime.Environment.ApplicationState.Feature.Terminals.GetAll();

				let mut Entries:Vec<_> = Terminals.values().collect();

				Entries.sort_by_key(|T| T.Identifier);

				let WorkspaceID = RunTime
					.Environment
					.ApplicationState
					.GetWorkSpaceIdentifier()
					.unwrap_or_default();

				let WorkspaceName = RunTime
					.Environment
					.ApplicationState
					.Workspace
					.GetWorkSpaceFolders()
					.first()
					.map(|Folder| Folder.Name.clone())
					.unwrap_or_default();

				let Processes:Vec<Value> = Entries
					.into_iter()
					.map(|T| {
						TerminalProcessDetails(
							T,

							false,

							&WorkspaceID,

							&WorkspaceName,
						)
					})
					.collect();

				Some(Ok(json!(Processes)))
			},

			Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Environment::Const => {
				dev_log!("terminal", "{}", Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Environment::Const);

				Some(LocalPTYGetEnvironment().await)
			},

			// `IPTYService.getLatency` (per
			// `vs/platform/terminal/common/terminal.ts:341`) returns
			// `IPTYHostLatencyMeasurement[]`. The workbench polls this
			// to drive its "renderer-pty host" health UI. We have
			// no separate pty host (Mountain spawns PTYs in-process),
			// so latency is effectively zero - return an empty array
			// matching the "no measurements available" branch the
			// workbench already handles. Without this route the call
			// surfaced as `Unknown IPC command: localPty:getLatency`
			// every poll cycle, and the renderer logged a
			// `TauriInvoke ok=false` line per attempt.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Latency::Const => {
				dev_log!("terminal", "{}", Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Latency::Const);

				Some(Ok(json!([])))
			},

			// VS Code's `LocalPTYService` talks to Mountain via the
			// `localPty:*` channel. The internal implementations reuse the
			// Tauri-side `terminal:*` handlers so PTY lifecycle stays identical
			// regardless of whether the request came from Sky (Wind) or from an
			// extension (Cocoon -> Wind channel bridge).
			//
			// CONTRACT NOTE: `IPTYService.createProcess` is typed
			// `Promise<number>` (see `vs/platform/terminal/common/terminal.ts:
			// 316`). The workbench then does `new LocalPTY(id, ...)` and
			// `this._ptys.set(id, pty)`. If we return the full
			// `{id,name,pid}` object the renderer keys `_ptys` by that
			// object, every `_ptys.get(<integer>)` lookup from
			// `onProcessData`/`onProcessReady` returns `undefined`, and
			// xterm receives zero bytes - the terminal panel renders
			// blank even though Mountain's PTY reader emits data
			// continuously. Strip down to the integer id here.
			// `localPty:spawn` is Cocoon's Sky bridge path; preserve
			// the full `{id, name, pid}` shape. New `localPty:createProcess`
			// follows VS Code's typed contract.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Spawn::Const => {
				dev_log!("terminal", "{}", Store::Foundation::Vocabulary::IPC::Local_PTY::Spawn::Const);

				Some(TerminalCreate(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Local_PTY::Create_Process::Const => {
				dev_log!("terminal", "{}", Store::Foundation::Vocabulary::IPC::Local_PTY::Create_Process::Const);

				Some(LocalPTYCreateProcess(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Local_PTY::Start::Const => {
				// Eager-spawn pattern: `TerminalProvider::CreateTerminal`
				// already started the shell and reader task during
				// `localPty:createProcess`. `start` is a no-op that just
				// completes the workbench's launch promise. Returning
				// `Value::Null` matches `IPTYService.start`'s
				// `Promise<ITerminalLaunchError | ITerminalLaunchResult |
				// undefined>` (`undefined` branch). Routing this back
				// through `TerminalCreate` would spawn a SECOND
				// PTY for the same workbench terminal - the user-visible
				// pane is bound to id=1 from `createProcess`, but a
				// shadow PTY (id=2) starts and streams data nobody
				// renders.
				dev_log!("terminal", "{} no-op (eager-spawn)", command);

				// Re-emit `sky://terminal/create` here: the workbench calls
				// `start` only after the LocalPTY is in `_ptys` and the
				// process-ready listener is attached (TerminalProcessManager
				// registers `onProcessReady` before `await newProcess.start()`).
				// The 20 ms deferred create emit in `CreateTerminal` can fire
				// while the renderer is still busy booting - the first,
				// layout-restored terminal then never sees `onProcessReady`,
				// `ptyProcessReady` never resolves, and `localPty:resize` /
				// `localPty:input` are never sent (blank pane, dropped keys).
				// Emitting from `start` makes readiness delivery deterministic;
				// a second `onProcessReady` for terminals whose create emit
				// already landed is harmless (`Event.once` in
				// `_createPtyProcessReadyPromise`).
				let StartID = ArgU64(&Arguments, 0);

				if StartID > 0 {
					// Read the pre-start flags before any cfg branch mutates
					// them. `WasStarted` distinguishes a live reattach (window
					// reload or detach/attach) from a first launch; `Seed` is
					// history restored from a previous application session.
					let WasStarted = RunTime
						.Environment
						.ApplicationState
						.Feature
						.Terminals
						.ReadTerminal(StartID, |Terminal| Terminal.PTYStarted)
						.unwrap_or(false);

					let Seed = RunTime
						.Environment
						.ApplicationState
						.Feature
						.Terminals
						.ReadTerminal(StartID, |Terminal| {
							Terminal.ReplaySeed.clone()
						})
						.flatten()
						.unwrap_or_default();

					// Mark the terminal started and snapshot its buffered output
					// under the same state lock the reader task uses to append
					// output and read this flag. In default mode that makes the
					// handoff atomic: every chunk is either in this replay
					// snapshot or emitted live afterwards. `ReactorTerminal`
					// hands that decision to the replay shard; its branch is
					// below.
					#[cfg(all(
						not(feature = "ReactorTerminalState"),
						not(feature = "ReactorTerminal")
					))]
					let (StartName, StartPID, Replay) = RunTime
						.Environment
						.ApplicationState
						.Feature
						.Terminals
						.with_active_mut(|Map| {
							Map.read(&StartID, |_, State| {
								let mut Guard = State.lock();

								let WasStarted = Guard.PTYStarted;

								Guard.PTYStarted = true;

								let Replay = if WasStarted {
									Vec::new()
								} else {
									{ let Pending = std::mem::take(&mut Guard.PendingOutput); if Pending.is_empty() { crate::Environment::Runtime::TerminalProvider::Output::Fn::ForTerminal(StartID) } else { Pending } }
								};

								(
									Guard.Name.clone(),

									Guard.OSProcessIdentifier.unwrap_or(0),

									Replay,
								)
							})
						})
						.unwrap_or_else(|| (String::from("terminal"), 0, Vec::new()));

					// `ReactorTerminal`: the replay shard is the single owner
					// of the append/start handoff. Copy the owned fields under
					// the state lock, drop the guard, then await `Start`, which
					// atomically marks the terminal started and returns replay
					// bytes only if this call performed the transition. Every
					// concurrent append is either in that replay or was/will be
					// emitted live by `Append`'s started bit, never both.
					#[cfg(all(
						not(feature = "ReactorTerminalState"),
						feature = "ReactorTerminal"
					))]
					let (StartName, StartPID, Replay) = {
						let (StartName, StartPID) = RunTime
							.Environment
							.ApplicationState
							.Feature
							.Terminals
							.with_active_mut(|Map| {
								Map.read(&StartID, |_, State| {
									let mut Guard = State.lock();

									// Mirror the flag for debug/inspection only;
									// the shard owns the replay decision.
									Guard.PTYStarted = true;

									(
										Guard.Name.clone(),

										Guard.OSProcessIdentifier.unwrap_or(0),
									)
								})
							})
							.unwrap_or_else(|| (String::from("terminal"), 0));

						let Replay = crate::Environment::Runtime::TerminalProvider::Output::ReplayRouter::Start(StartID).await;

						(StartName, StartPID, Replay)
					};

					// `ReactorTerminalState`: the registry actor owns the
					// started bit, pending buffer and replay handoff. Under
					// `ReactorTerminal` the replay shard still owns the replay
					// decision; the registry mirrors the started flag and the
					// shard's `Start` supplies the bytes.
					#[cfg(feature = "ReactorTerminalState")]
					let (StartName, StartPID, Replay) = {
						let Outcome = RunTime
							.Environment
							.ApplicationState
							.Feature
							.Terminals
							.Start(StartID)
							.await;

						let (StartName, StartPID) = match &Outcome {
							Some(Started) => {
								(Started.Name.clone(), Started.PID)
							},

							None => (String::from("terminal"), 0),
						};

						#[cfg(feature = "ReactorTerminal")]
						let Replay = crate::Environment::Runtime::TerminalProvider::Output::ReplayRouter::Start(StartID).await;

						#[cfg(not(feature = "ReactorTerminal"))]
						let Replay = Outcome
							.map(|Started| Started.Replay)
							.unwrap_or_default();

						(StartName, StartPID, Replay)
					};

					let _ = crate::IPC::SkyEmit::LogSkyEmit(
						&ApplicationHandle,

						Common::IPC::SkyEvent::Enum::TerminalCreate.AsStr(),

						json!({ "id": StartID, "name": StartName, "pid": StartPID }),
					);

					// A live attachment (`WasStarted`) and a revived terminal
					// both restore history through VS Code's replay channel:
					// `BasePty.handleReplay` writes the entries to xterm and
					// fires `onProcessReplayComplete`, which TerminalService
					// awaits before marking the pty host ready. For a live
					// attachment the shard's `Start` intentionally returns no
					// bytes, so snapshot the bounded output buffer here.
					if WasStarted || !Seed.is_empty() {
						#[cfg(not(feature = "ReactorTerminal"))]
						let LiveReplay = if WasStarted {
							crate::Environment::Runtime::TerminalProvider::Output::Fn::ForTerminal(StartID)
						} else {
							Replay
						};

						#[cfg(feature = "ReactorTerminal")]
						let LiveReplay = if WasStarted {
							crate::Environment::Runtime::TerminalProvider::Output::Fn::ForTerminal(StartID).await
						} else {
							Replay
						};

						if let Some(Terminal) = RunTime
							.Environment
							.ApplicationState
							.Feature
							.Terminals
							.ReadTerminal(StartID, Clone::clone)
						{
							let mut Combined = Seed;

							Combined.extend_from_slice(&LiveReplay);

							let ReplayEvent = TerminalReplayEvent(
								&Terminal,
								&Combined,
							);

							let _ = crate::IPC::SkyEmit::LogSkyEmit(
								&ApplicationHandle,

								Common::IPC::SkyEvent::Enum::TerminalReplay.AsStr(),

								json!({
									"id": StartID,
									"event": ReplayEvent,
								}),
							);
						}
					} else if !Replay.is_empty() {
						// First-start replay (and any reattach that reaches
						// this branch with `WasStarted == false`) must use the
						// same repaint-stripped copy as TerminalReplay:
						// ConPTY repaint blocks in raw PTY output corrupt a
						// restored xterm. Live chunks stay unsanitized.
						let ReplayData = StripRepaintBlocks(&Replay);

						let DataString =
							String::from_utf8_lossy(&ReplayData).to_string();

						let _ = crate::IPC::SkyEmit::LogSkyEmit(
							&ApplicationHandle,

							Common::IPC::SkyEvent::Enum::TerminalData.AsStr(),

							json!({ "data": DataString, "id": StartID }),
						);
					}
				}

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")))
			},

			Store::Foundation::Vocabulary::IPC::Local_PTY::Input::Const | Store::Foundation::Vocabulary::IPC::Local_PTY::Write::Const => {
				dev_log!("terminal", "{}", command);

				Some(TerminalSendText(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Local_PTY::Shutdown::Const | Store::Foundation::Vocabulary::IPC::Local_PTY::Dispose::Const => {
				dev_log!("terminal", "{}", command);

				Some(TerminalDispose(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Local_PTY::Resize::Const => {
				dev_log!("terminal", "{}", Store::Foundation::Vocabulary::IPC::Local_PTY::Resize::Const);

				Some(LocalPTYResize(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Local_PTY::Acknowledge_Data_Event::Const => {
				// xterm flow-control heartbeat; no-op on Mountain side.
				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")))
			},

			// `ILocalPTYService.getBackendOS` - VS Code uses this to decide
			// which profile list to show (Windows/Linux/macOS). Returns the
			// `OperatingSystem` enum value from
			// `vs/base/common/platform.ts`: 1 = Macintosh, 2 = Linux, 3 = Windows.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Backend_OS::Const => {
				#[cfg(target_os = "macos")]
				{
					Some(Ok(json!(1)))
				}

				#[cfg(target_os = "linux")]
				{
					Some(Ok(json!(2)))
				}

				#[cfg(target_os = "windows")]
				{
					Some(Ok(json!(3)))
				}

				#[cfg(not(any(
					target_os = "macos",
					target_os = "linux",
					target_os = "windows"
				)))]
				{
					Some(Ok(json!(2)))
				}
			},

			// `ILocalPTYService.refreshProperty` - returns the current value
			// of a PTY property. VS Code calls this for `ProcessID` (to show
			// PID in the terminal tab tooltip) and `CWD` (for smart basename).
			// Property enum: 0=CWD, 1=ProcessID, 2=Title, 3=OverrideName,
			// 4=ResolvedShellLaunchConfig, 5=ShellType
			Store::Foundation::Vocabulary::IPC::Local_PTY::Refresh_Property::Const => {
				use Common::{
					Environment::Requires::EnvironmentRequires as _,
					Services::Surface::Terminal,
					Services::Surface::Terminal::Provider::TerminalProviderTrait as _,
				};

				let TerminalID = ArgU64(&Arguments, 0);

				let PropID = ArgU64(&Arguments, 1);

				if TerminalID == 0 {
					Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")))
				} else if PropID == 0 {
					// TerminalProperty::CWD - return last OSC 633 P;cwd= value
					let CWD = RunTime
						.Environment
						.ApplicationState
						.Feature
						.Terminals
						.ReadTerminal(TerminalID, |Terminal| {
							Terminal.CurrentWorkingDirectory.clone()
						})
						.flatten()
						.map(|P| P.to_string_lossy().into_owned());

					Some(Ok(CWD.map(|C| json!(C)).unwrap_or(Value::Null)))
				} else if PropID == 1 {
					// TerminalProperty::ProcessID
					let Provider:Arc<dyn Terminal::Provider::Trait> =
						RunTime.Environment.Require();

					let result =
						match Provider.GetTerminalProcessID(TerminalID).await {
							Ok(Some(PID)) => Ok(json!(PID)),

							_ => Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")),
						};

					Some(result)
				} else {
					Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")))
				}
			},

			// `ILocalPTYService.updateProperty` - workbench notifies Mountain
			// of a property change on a running PTY. Property enum:
			//   2 = Title (dynamic title from shell escape)
			//   3 = OverrideName (user-renamed tab)
			//   5 = ShellType (detected shell identifier)
			// Title / OverrideName are stored on the active terminal entry and
			// emitted to Sky so the xterm tab label updates live.
			// ShellType is stored on the active terminal entry.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Update_Property::Const => {
				use Common::IPC::SkyEvent;

				let TermID = ArgU64(&Arguments, 0);

				let PropID = ArgU64(&Arguments, 1);

				let PropValue =
					M!(Arguments |> Key(2) |> Texted |> Default).to_string();

				if TermID == 0 || PropValue.is_empty() {
					Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")))
				} else {
					match PropID {
						// Title (2) or OverrideName (3): persist + emit to Sky.
						2 | 3 => {
							#[cfg(not(feature = "ReactorTerminalState"))]
							let _ = RunTime
								.Environment
								.ApplicationState
								.Feature
								.Terminals
								.with_active_mut(|Map| {
									Map.update(&TermID, |_, Entry| {
										Entry.lock().Title = PropValue.clone();
									});
								});

							#[cfg(feature = "ReactorTerminalState")]
							let _ = RunTime
								.Environment
								.ApplicationState
								.Feature
								.Terminals
								.UpdateTitle(TermID, PropValue.clone())
								.await;

							dev_log!(
								"terminal",
								"localPty:updateProperty id={} prop={} title='{}'",
								TermID,
								PropID,
								PropValue
							);

							let _ = crate::IPC::SkyEmit::LogSkyEmit(&ApplicationHandle,
								SkyEvent::Enum::TerminalPropertyChanged.AsStr(),
								json!({
									"id": TermID,
									"property": PropID,
									"value": PropValue,
								}),
							);

							NotifyCocoon!(
								"$acceptTerminalTitleChange",
								json!({ "id": TermID, "name": &PropValue })
							);
						},

						// ShellType (5): store and forward to Cocoon so the
						// ext host terminal state carries the shell type.
						5 => {
							#[cfg(not(feature = "ReactorTerminalState"))]
							let _ = RunTime
								.Environment
								.ApplicationState
								.Feature
								.Terminals
								.with_active_mut(|Map| {
									Map.update(&TermID, |_, Entry| {
										Entry.lock().ShellType =
											Some(PropValue.clone());
									});
								});

							#[cfg(feature = "ReactorTerminalState")]
							let _ = RunTime
								.Environment
								.ApplicationState
								.Feature
								.Terminals
								.UpdateShellType(TermID, PropValue.clone())
								.await;

							dev_log!(
								"terminal",
								"localPty:updateProperty id={} shell_type='{}'",
								TermID,
								PropValue
							);

							NotifyCocoon!(
								"$acceptTerminalShellType",
								json!({ "id": TermID, "shellType": &PropValue })
							);
						},

						Other => {
							dev_log!(
								"terminal",
								"localPty:updateProperty id={} unknown_prop={} \
								 (no-op)",
								TermID,
								Other
							);
						},
					}

					Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")))
				}
			},

			// `ILocalPTYService.freePortKillProcess` - kill whatever process
			// is listening on a port so a new terminal can bind it.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Free_Port_Kill_Process::Const => {
				dev_log!("terminal", "localPty:freePortKillProcess");

				Some(LocalPTYFreePortKillProcess(Arguments).await)
			},

			// `ILocalPTYService.serializeTerminalProcesses` - snapshot all
			// active terminals so the workbench can persist them to storage
			// and restore them across a window reload. Returns
			// `ISerializedTerminalState[]`.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Serialize_Terminal_State::Const => {
				dev_log!("terminal", "localPty:serializeTerminalState");

				Some(SerializeTerminalState(RunTime.clone(), Arguments).await)
			},

			// `ILocalPTYService.reviveTerminalProcesses` - respawn shells from
			// a snapshot produced by `serializeTerminalState`. Accepts
			// `(ISerializedTerminalState[], dateTimeFormatLocale)`.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Revive_Terminal_Processes::Const => {
				dev_log!(
					"terminal",
					"localPty:reviveTerminalProcesses count={}",
					M!(Arguments |> First |> Listed |> Map(|A| A.len()) |> Default)
				);

				Some(ReviveTerminalProcesses(RunTime.clone(), Arguments).await)
			},

			// `ILocalPTYService.getRevivedPtyNewID` - return the new terminal
			// ID assigned to an old (pre-reload) ID during
			// `reviveTerminalProcesses`. Arguments: `[workspaceID, oldID]`.
			// The mapping is populated by `ReviveTerminalProcesses` and
			// consumed here on first lookup. Falls back to a fresh ID so a
			// missing entry never hangs the workbench.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Get_Revived_PTY_New_ID::Const => {
				let OldID = ArgU64(&Arguments, 1);

				#[cfg(not(feature = "ReactorTerminalState"))]
				let MaybeNewID = if OldID != 0 {
					RunTime
						.Environment
						.ApplicationState
						.Feature
						.Terminals
						.with_revived(|Map| Map.remove(&OldID))
				} else {
					None
				};

				#[cfg(feature = "ReactorTerminalState")]
				let MaybeNewID = if OldID != 0 {
					RunTime
						.Environment
						.ApplicationState
						.Feature
						.Terminals
						.PopRevivedID(OldID)
						.await
				} else {
					None
				};

				#[cfg(not(feature = "ReactorTerminalState"))]
				let NewID = MaybeNewID.unwrap_or_else(|| {
					RunTime.Environment.ApplicationState.GetNextTerminalIdentifier()
				});

				#[cfg(feature = "ReactorTerminalState")]
				let NewID = match MaybeNewID {
					Some(NewID) => NewID,

					None => RunTime
						.Environment
						.ApplicationState
						.GetNextTerminalIdentifier()
						.await,
				};

				dev_log!(
					"terminal",
					"localPty:getRevivedPtyNewId old_id={} new_id={}",
					OldID,
					NewID
				);

				Some(Ok(json!(NewID)))
			},

			// Session reconnect: reattach the workbench to a live Mountain
			// PTY after a window reload. The provider looks up the terminal
			// by id and returns its PID. DetachFromProcess is the inverse -
			// Mountain keeps the PTY running; output buffer accumulates for
			// the next attach or sky:replay-events drain.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Attach_To_Process::Const => {
				dev_log!("terminal", "{}", Store::Foundation::Vocabulary::IPC::Local_PTY::Attach_To_Process::Const);

				Some(AttachToProcess(RunTime.clone(), Arguments).await)
			},

			Store::Foundation::Vocabulary::IPC::Local_PTY::Detach_From_Process::Const => {
				dev_log!("terminal", "{}", Store::Foundation::Vocabulary::IPC::Local_PTY::Detach_From_Process::Const);

				Some(DetachFromProcess(RunTime.clone(), Arguments).await)
			},

			// `localPty:setActive` - fired by Sky Bridge when the user
			// switches terminal tabs. Notifies Cocoon so that
			// `vscode.window.activeTerminal` reflects the focused terminal.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Set_Active::Const => {
				let TermID = M!(Arguments |> First |> Signed);

				let Payload = match TermID {
					Some(ID) => serde_json::json!({ "id": ID }),

					None => serde_json::json!({ "id": null }),
				};

				NotifyCocoon!("$acceptActiveTerminalChanged", Payload);

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")))
			},

			// `localPty:setShellIntegrationActive` - Sky fires once per
			// terminal when OSC 633 ; A (prompt start) is first detected.
			// Notifies Cocoon so `terminal.shellIntegration !== undefined`
			// and `onDidChangeTerminalShellIntegration` fires.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Set_Shell_Integration_Active::Const => {
				let TermID = M!(Arguments |> First |> Signed |> Default) as u64;

				NotifyCocoon!(
					"$acceptTerminalShellIntegrationActivated",
					serde_json::json!({ "id": TermID })
				);

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")))
			},

			// `localPty:setInteracted` - Sky fires once per terminal when
			// it detects OSC 633 ; B (command-input-begins). Forwards to
			// Cocoon as `$acceptTerminalStateChanged` so subscribers of
			// `vscode.window.onDidChangeTerminalState` see
			// `state.isInteractedWith` flip true. Payload from Sky:
			// `[{ id, interactedWith }]`.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Set_Interacted::Const => {
				let Payload = ArgVal(&Arguments, 0);

				NotifyCocoon!("$acceptTerminalStateChanged", Payload);

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")))
			},

			// `localPty:setCwd` - Sky Bridge fires this when it parses an
			// OSC 633 P;cwd=<path> sequence from terminal output. Mountain
			// forwards to Cocoon so `vscode.window.activeTerminal.
			// shellIntegration.cwd` reflects the shell's current directory.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Set_CWD::Const => {
				let TermID = M!(Arguments |> First |> Signed |> Default) as u64;

				let CWD = M!(Arguments |> Key(1) |> Texted |> Default).to_string();

				if !CWD.is_empty() {
					// Persist CWD in ApplicationState. Lock, update, drop
					// immediately.
					#[cfg(not(feature = "ReactorTerminalState"))]
					let _CWDPersisted = RunTime
						.Environment
						.ApplicationState
						.Feature
						.Terminals
						.with_active_mut(|Map| {
							Map.update(&TermID, |_, E| {
								E.lock().CurrentWorkingDirectory =
									Some(std::path::PathBuf::from(&CWD));
							})
						})
						.is_some();

					#[cfg(feature = "ReactorTerminalState")]
					let _CWDPersisted = RunTime
						.Environment
						.ApplicationState
						.Feature
						.Terminals
						.UpdateCWD(
							TermID,
							std::path::PathBuf::from(&CWD),
						)
						.await;

					NotifyCocoon!(
						"$acceptTerminalCwdChange",
						serde_json::json!({ "id": TermID, "cwd": CWD })
					);
				}

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")))
			},

			// `localPty:processBinary` - the workbench forwards raw binary
			// input (paste of UTF-16, Ctrl+sequences from xterm.js) here
			// instead of through `input`. Route through the same
			// TerminalSendText path the input channel uses so the bytes reach
			// the PTY.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Process_Binary::Const => {
				dev_log!("terminal", "{}", Store::Foundation::Vocabulary::IPC::Local_PTY::Process_Binary::Const);

				Some(TerminalSendText(RunTime.clone(), Arguments).await)
			},

			// Remaining `localPty:*` - no Mountain-side state needed.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Orphan_Question_Reply::Const
			| Store::Foundation::Vocabulary::IPC::Local_PTY::Update_Icon::Const => Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter"))),

			// `ILocalPTYService.updateTitle(id, title, titleSource)` - the
			// workbench's rendered tab title (for example the `${process}`
			// template resolving to `powershell`). Persist it on the terminal
			// so `listProcesses` reports the same title the tab shows; the
			// Attach to Session picker matches its label against that name.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Update_Title::Const => {
				let TermID = ArgU64(&Arguments, 0);

				let TitleValue = ArgString(&Arguments, 1);

				if TermID > 0 && !TitleValue.is_empty() {
					if let Some(mut Updated) = RunTime
						.Environment
						.ApplicationState
						.Feature
						.Terminals
						.ReadTerminal(TermID, Clone::clone)
					{
						Updated.Title = TitleValue;

						#[cfg(not(feature = "ReactorTerminalState"))]
						RunTime
							.Environment
							.ApplicationState
							.Feature
							.Terminals
							.AddOrUpdate(TermID, Updated);

						#[cfg(feature = "ReactorTerminalState")]
						RunTime
							.Environment
							.ApplicationState
							.Feature
							.Terminals
							.AddOrUpdate(TermID, Updated)
							.await;
					}
				}

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")))
			},

			// `ILocalPTYService.installAutoReply` - store an auto-reply rule
			// so the PTY reader can respond automatically to matching output
			// (e.g. password prompts, Y/N confirmations).
			// Payload: `{ answer, match, useCustomAnswer }` or the upstream
			// positional `[match, reply, useCustomAnswer?]`.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Install_Auto_Reply::Const => {
	use crate::ApplicationState::State::FeatureState::Surface::Terminals::AutoReplyRule::TerminalsAutoReplyRule as AutoReplyRule;

				let First = ArgVal(&Arguments, 0);

				let (MatchStr, Answer, UseCustom) = if First.is_object() {
					let Match =
						M!(First |> Key("match") |> Texted |> Or("") |> Genic);

					let Answer = {
						let Named = M!(First
							|> Key("answer")
							|> Texted
							|> Or("")
							|> Genic);

						match Named.is_empty() {
							true => M!(First
								|> Key("reply")
								|> Texted
								|> Or("")
								|> Genic),

							false => Named,
						}
					};

					let UseCustom = M!(First
						|> Key("useCustomAnswer")
						|> Flagged
						|> Or(false));

					(Match, Answer, UseCustom)
				} else {
					let Match = ArgString(&Arguments, 0);

					let Answer = ArgString(&Arguments, 1);

					let UseCustom = Arguments
						.get(2)
						.and_then(Value::as_bool)
						.unwrap_or(false);

					(Match, Answer, UseCustom)
				};

				if !Answer.is_empty() && !MatchStr.is_empty() {
					#[cfg(not(feature = "ReactorTerminalState"))]
					RunTime
						.Environment
						.ApplicationState
						.Feature
						.Terminals
						.with_auto_replies(|Rules| {
							let Existing = Rules
								.iter()
								.position(|Rule| Rule.Match == MatchStr);

							match Existing {
								// A default answer never replaces a custom one.
								Some(Index)
									if Rules[Index].UseCustomAnswer
										&& !UseCustom => {},

								Some(Index) => {
									Rules[Index] = AutoReplyRule {
										Match:MatchStr.clone(),
										Answer:Answer.clone(),
										UseCustomAnswer:UseCustom,
									};
								},

								None => {
									Rules.push(AutoReplyRule {
										Match:MatchStr.clone(),
										Answer:Answer.clone(),
										UseCustomAnswer:UseCustom,
									});
								},
							}
						});

					#[cfg(feature = "ReactorTerminalState")]
					RunTime
						.Environment
						.ApplicationState
						.Feature
						.Terminals
						.InstallAutoReply(AutoReplyRule {
							Match:MatchStr.clone(),
							Answer:Answer.clone(),
							UseCustomAnswer:UseCustom,
						})
						.await;

					dev_log!(
						"terminal",
						"localPty:installAutoReply match='{}' answer='{}' \
						 useCustomAnswer={}",
						MatchStr,
						Answer,
						UseCustom
					);
				}

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")))
			},

			// `ILocalPTYService.uninstallAllAutoReplies` - clear every
			// installed auto-reply rule for the current session.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Uninstall_All_Auto_Replies::Const => {
				#[cfg(not(feature = "ReactorTerminalState"))]
				RunTime
					.Environment
					.ApplicationState
					.Feature
					.Terminals
					.with_auto_replies(|Rules| Rules.clear());

				#[cfg(feature = "ReactorTerminalState")]
				RunTime
					.Environment
					.ApplicationState
					.Feature
					.Terminals
					.ClearAutoReplies()
					.await;

				dev_log!("terminal", "localPty:uninstallAllAutoReplies cleared");

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")))
			},

			// `localPty:shellExecutionStart` - Sky fires this when it
			// detects OSC 633 ; C (command-output-begins) in terminal
			// data. Payload: `{ id, commandLine, cwd }`. Forward to
			// Cocoon so `vscode.window.onDidStartTerminalShellExecution`
			// subscribers see the execution event. The subscriber lives
			// at `Window/Namespace.ts` on the
			// `window.didStartTerminalShellExecution` Emitter channel.
			Store::Foundation::Vocabulary::IPC::Local_PTY::Shell_Execution_Start::Const => {
				let Payload = ArgVal(&Arguments, 0);

				NotifyCocoon!("$acceptTerminalShellExecutionStart", Payload);

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")))
			},

			// `localPty:shellExecutionEnd` - Sky fires this when it
			// detects OSC 633 ; D (command-finished) in terminal data.
			// Payload: `{ id, commandLine, cwd, exitCode }`. Fans to
			// Cocoon as both `$acceptTerminalShellExecutionEnd` (for
			// `onDidEndTerminalShellExecution`) AND a derived
			// `$acceptExecutedTerminalCommand` so
			// `vscode.window.onDidExecuteTerminalCommand` subscribers
			// see the executed command without a separate Sky-side
			// detection pass (the shape is a subset of the end
			// event - same data, different consumer audience).
			Store::Foundation::Vocabulary::IPC::Local_PTY::Shell_Execution_End::Const => {
				let Payload = ArgVal(&Arguments, 0);

				NotifyCocoon!("$acceptTerminalShellExecutionEnd", Payload.clone());

				NotifyCocoon!("$acceptExecutedTerminalCommand", Payload);

				Some(Store::Foundation::Discard::Ack::Fn(Store::Foundation::Discard::Reason::DiscardReasonRow::New("Terminal:TerminalRouter")))
			},

			// Remaining localPty atoms.
			"localPty:getCwd" => {
				Some(Terminal::Session::PTYMisc::Get_CWD::Fn(RunTime.clone(), &Arguments))
			},

			"localPty:getInitialCwd" => {
				Some(Terminal::Session::PTYMisc::Get_Initial_CWD::Fn(RunTime.clone(), &Arguments))
			},

			"localPty:clearBuffer" => {
				#[cfg(not(feature = "ReactorTerminal"))]
				{
					Some(Terminal::Session::PTYMisc::Clear_Buffer::Fn(&Arguments))
				}

				#[cfg(feature = "ReactorTerminal")]
				{
					Some(Terminal::Session::PTYMisc::Clear_Buffer::Fn(&Arguments).await)
				}
			},

			"localPty:sendSignal" => {
				Some(Terminal::Session::PTYMisc::Send_Signal::Fn(RunTime.clone(), &Arguments))
			},

			"localPty:shutdownAll" => {
				Some(Terminal::Session::PTYMisc::Shutdown_All::Fn(RunTime.clone()).await)
			},

			"localPty:setParentWindow"
			| "localPty:setNextCommandId"
			| "localPty:setUnicodeVersion"
			| "localPty:requestDetachInstance"
			| "localPty:acceptDetachInstanceReply"
			| "localPty:getWslPath" => Some(Terminal::Session::PTYMisc::Acknowledge::Fn()),
		},
		Fallback: None,
	}
}

use std::sync::Arc;

use serde_json::{Value, json};
use tauri::Manager;
use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
};

use super::*;
use crate::{
	IPC::WindServiceHandlers::{
		Native::{
			Terminal,
			Terminal::{
				LocalPTY::{
					AttachToProcess::Fn as AttachToProcess,
					DetachFromProcess::Fn as DetachFromProcess,
					LocalPTYCreateProcess::Fn as LocalPTYCreateProcess,
					LocalPTYFreePortKillProcess::Fn as LocalPTYFreePortKillProcess,
					LocalPTYGetDefaultShell::Fn as LocalPTYGetDefaultShell,
					LocalPTYGetEnvironment::Fn as LocalPTYGetEnvironment,
					LocalPTYGetProfiles::Fn as LocalPTYGetProfiles,
					LocalPTYResize::Fn as LocalPTYResize,
				},
				Session::{
					ExpandTerminalLayout::Fn as ExpandTerminalLayout,
					ReviveTerminalProcesses::Fn as ReviveTerminalProcesses,
					SerializeTerminalState::Fn as SerializeTerminalState,
					StripRepaintBlocks::Fn as StripRepaintBlocks,
					TerminalCreate::Fn as TerminalCreate,
					TerminalDispose::Fn as TerminalDispose,
					TerminalHide::Fn as TerminalHide,
					TerminalProcessDetails::Fn as TerminalProcessDetails,
					TerminalReplayEvent::Fn as TerminalReplayEvent,
					TerminalSendText::Fn as TerminalSendText,
					TerminalShow::Fn as TerminalShow,
				},
			},
		},
		Shared::Utilities::Wire::JSONValueHelpers::{
			ArgString::Fn as ArgString,
			ArgU64::Fn as ArgU64,
			ArgVal::Fn as ArgVal,
		},
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
