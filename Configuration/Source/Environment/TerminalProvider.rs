//! # TerminalProvider (Environment)
//!
//! Implements the `Terminal::Provider::Trait` trait for the
//! `MountainEnvironment`. Contains the core logic for managing integrated
//! terminal instances, including creating native pseudo-terminals (PTYs) and
//! handling their I/O.
//!
//! ## Terminal architecture
//!
//! 1. **PTY creation** - `portable-pty` opens a native PTY pair.
//! 2. **Process spawning** - shell spawned as child of PTY slave.
//! 3. **I/O streaming** - dedicated `tokio::spawn` tasks for input, output, and
//!    process exit; each terminal gets its own tasks.
//! 4. **IPC fan-out** - PTY output is sent in two directions:
//!    - Cocoon extension host via `$acceptTerminalProcessData` (gRPC)
//!    - Sky webview via `SkyEvent::TerminalData` (Tauri emit)
//! 5. **State management** -
//!    `ApplicationState.Feature.Terminals.ActiveTerminals` keyed by `u64`
//!    terminal ID.
//!
//! ## Terminal lifecycle
//!
//! 1. `CreateTerminal` - create PTY, spawn shell, start I/O tasks, emit
//!    `TerminalCreate` (deferred 120 ms to avoid a race with `_ptys.set`).
//! 2. `SendTextToTerminal` - write user input to PTY via mpsc channel.
//! 3. `ResizeTerminal` - call `MasterPty::resize` via `spawn_blocking`.
//! 4. `ShowTerminal` / `HideTerminal` - emit UI events to Sky.
//! 5. `GetTerminalProcessID` - read OS PID from `TerminalStateDTO`.
//! 6. `DisposeTerminal` - drop `Arc<TerminalStateDTO>`; PTY close kills shell.
//!
//! ## Shell detection
//!
//! - **Windows**: `powershell.exe`
//! - **macOS / Linux**: `$SHELL`, fallback to `sh`
//!
//! Custom shell paths can be provided via terminal options.
//!
//! ## Output replay buffer
//!
//! Each terminal keeps a ring buffer of up to 64 KB of recent PTY output
//! (`TERMINAL_OUTPUT_BUFFER`). On `sky:replay-events` the buffered bytes are
//! replayed to Sky, covering the ~1 500 ms gap between shell spawn and
//! SkyBridge listener install during workbench boot.
//!
//! ## VS Code reference
//!
//! Patterns from VS Code's integrated terminal:
//! - `vs/workbench/contrib/terminal/node/terminalProcess.ts`
//! - `vs/platform/terminal/node/ptyService.ts`

use std::{
	env,
	io::Write,
	sync::{Arc, OnceLock},
};

use CommonLibrary::{
	Environment::Requires::Trait as _,
	Error::Common,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
	Terminal,
	Terminal::Provider::Trait as _,
};
use async_trait::async_trait;
use parking_lot::Mutex;
use portable_pty::{
	CommandBuilder,
	MasterPty,
	NativePtySystem,
	PtySize,
	PtySystem,
};
use serde_json::{Value, json};
use tauri::Emitter;
use tokio::sync::mpsc as TokioMPSC;

use super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::{
	ApplicationState::DTO::TerminalStateDTO::TerminalStateDTO,
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};

// Per-terminal recent-output buffer. The PTY reader task races SkyBridge's
// `listen("sky://terminal/data", ...)` install: in the bundled-electron
// profile, the shell's first prompt + any startup chatter (zsh's MOTD,
// `direnv` exports, fish's greeting, ...) fires within ~50 ms of
// `localPty:createProcess` while Sky's bundle is still parsing for ~1500 ms.
// Without buffering, those bytes vanish and the user sees an empty pane
// until they type something to coax fresh output. We buffer up to
// `MAX_BUFFERED_BYTES` per terminal and replay on `sky:replay-events`.
// The buffer is bounded; on overflow we drop oldest bytes (keep the most
// recent suffix). 64 KB is enough for ~600 lines of typical zsh/bash
// startup; tail-cropping preserves the prompt the user actually needs to
// see.
const MAX_BUFFERED_BYTES:usize = 64 * 1024;

static TERMINAL_OUTPUT_BUFFER:OnceLock<
	parking_lot::Mutex<std::collections::HashMap<u64, Vec<u8>>>,
> = OnceLock::new();

fn TerminalOutputBuffer()
-> &'static parking_lot::Mutex<std::collections::HashMap<u64, Vec<u8>>> {
	TERMINAL_OUTPUT_BUFFER.get_or_init(|| {
		parking_lot::Mutex::new(std::collections::HashMap::new())
	})
}

pub(crate) fn AppendTerminalOutput(TerminalID:u64, Bytes:&[u8]) {
	let mut Map = TerminalOutputBuffer().lock();

	let Entry = Map.entry(TerminalID).or_insert_with(Vec::new);

	Entry.extend_from_slice(Bytes);

	// Drop oldest if over cap. Keep the trailing MAX_BUFFERED_BYTES so
	// the prompt + most-recent context survive.
	if Entry.len() > MAX_BUFFERED_BYTES {
		let DropCount = Entry.len() - MAX_BUFFERED_BYTES;

		Entry.drain(..DropCount);
	}
}

/// Returns all buffered terminal output for replay — each entry is a
/// `(terminal_id, bytes)` pair. Called on `sky:replay-events` to
/// recover output that arrived before SkyBridge's listener was installed.
pub fn Fn() -> Vec<(u64, Vec<u8>)> {
	let Map = TerminalOutputBuffer().lock();

	Map.iter().map(|(K, V)| (*K, V.clone())).collect()
}

pub(crate) fn RemoveTerminalOutputBuffer(TerminalID:u64) {
	let mut Map = TerminalOutputBuffer().lock();

	Map.remove(&TerminalID);
}

// TODO: terminal profiles + env var management, resize handling (PtySize),
// colour schemes, bell / visual notifications, buffer scroll + history,
// in-pane search, reconnect for crashed processes, tab + split-view,
// decoration (cwd indicator), shell integration (fish/zsh/bash), ANSI escape
// handling, clipboard ops, link detection + navigation, process tree, font
// config, UTF-8 / Unicode, timeout + idle detection, multi-instance mgmt.
#[async_trait]
impl Terminal::Provider::Trait for MountainEnvironment {
	/// Creates a new terminal instance, spawns a PTY, and manages its I/O.
	async fn CreateTerminal(
		&self,

		OptionsValue:Value,
	) -> Result<Value, Common::Enum> {
		let TerminalIdentifier =
			self.ApplicationState.GetNextTerminalIdentifier();

		let DefaultShell = if cfg!(windows) {
			"powershell.exe".to_string()
		} else {
			env::var("SHELL").unwrap_or_else(|_| "sh".to_string())
		};

		let Name = OptionsValue
			.get("name")
			.and_then(Value::as_str)
			.unwrap_or("terminal")
			.to_string();

		dev_log!(
			"terminal",
			"[TerminalProvider] Creating terminal ID: {}, Name: '{}'",
			TerminalIdentifier,
			Name
		);

		let mut TerminalState = TerminalStateDTO::Create(
			TerminalIdentifier,
			Name.clone(),
			&OptionsValue,
			DefaultShell,
		)
		.map_err(|e| {
			Common::Enum::ConfigurationLoad {
				Description:format!("Failed to create terminal state: {}", e),
			}
		})?;

		let PtySystem = NativePtySystem::default();

		let PtyPair =
			PtySystem.openpty(PtySize::default()).map_err(|Error| {
				Common::Enum::IPCError {
					Description:format!("Failed to open PTY: {}", Error),
				}
			})?;

		let mut Command = CommandBuilder::new(&TerminalState.ShellPath);

		// Inherit the parent process environment so the spawned shell
		// sees `PATH`, `HOME`, etc. unchanged from Mountain's view. The
		// EnvironmentVariableCollection pass below then mutates on top
		// of this snapshot, matching upstream's `mergedCollection.apply`
		// behaviour where extension-supplied env stacks on the
		// inherited base.
		//
		// Filter out internal VS Code / Electron host variables that are
		// meaningful only inside the extension-host process and would
		// confuse or break child programs that inherit them:
		//   VSCODE_*        - extension-host IPC sockets, auth tokens, PID
		//   ELECTRON_*      - Chromium/Electron renderer flags, node paths
		//   ELECTRON_RUN_AS_NODE - makes Electron behave as plain Node.js
		// These are stripped here so a user-facing terminal shell starts
		// clean, the same way VS Code's upstream ptyService filters them
		// before spawning shells (ptyService.ts § `getEnvironment`).
		let mut MergedEnvironment:std::collections::HashMap<String, String> =
			std::env::vars()
				.filter(|(Key, _)| {
					!Key.starts_with("VSCODE_") && !Key.starts_with("ELECTRON_")
				})
				.collect();

		// Apply every extension's registered EnvironmentVariableCollection
		// mutations BEFORE shell integration so the integration's env
		// (which extensions never see) takes precedence on conflicts -
		// no extension should be able to break the OSC 633 inputs.
		super::TerminalEnvironmentCollection::ApplyToEnvironment(
			&mut MergedEnvironment,
		);

		// Apply shell integration injection (OSC 633 command tracking).
		// Mutates args and env vars before the PTY is spawned; no-op when
		// the shell is unsupported or LAND_SHELL_INTEGRATION=0 is set.
		match super::Terminal::ShellIntegration::Compute(
			&self.ApplicationHandle,
			&TerminalState.ShellPath,
		) {
			Some(Injection) => {
				for (Key, Val) in Injection.EnvironmentVariables {
					MergedEnvironment.insert(Key, Val);
				}

				// Prepend-args come before any user-supplied args (rare but
				// important for interpreters that parse flags positionally).
				let mut AllArgs = Injection.PrependArgs;

				AllArgs.extend(TerminalState.ShellArguments.iter().cloned());

				AllArgs.extend(Injection.AppendArgs);

				Command.args(&AllArgs);
			},

			None => {
				Command.args(&TerminalState.ShellArguments);
			},
		}

		// Apply the merged env to the child process. `portable-pty`'s
		// CommandBuilder doesn't have `envs(IntoIterator)`, so iterate.
		for (Key, Val) in &MergedEnvironment {
			Command.env(Key, Val);
		}

		match &TerminalState.CurrentWorkingDirectory {
			Some(CWD) => {
				Command.cwd(CWD);
			},

			None => {},
		}

		let mut ChildProcess =
			PtyPair.slave.spawn_command(Command).map_err(|Error| {
				Common::Enum::IPCError {
					Description:format!(
						"Failed to spawn shell process: {}",
						Error
					),
				}
			})?;

		TerminalState.OSProcessIdentifier = ChildProcess.process_id();

		let mut PTYWriter = PtyPair.master.take_writer().map_err(|Error| {
			Common::Enum::FileSystemIO {
				Path:"pty master".into(),

				Description:format!("Failed to take PTY writer: {}", Error),
			}
		})?;

		let (InputTransmitter, mut InputReceiver) =
			TokioMPSC::channel::<String>(32);

		// Clone the sender before moving it into TerminalState so the PTY
		// output reader task can auto-reply to matching output chunks.
		let AutoReplySender = InputTransmitter.clone();

		TerminalState.PTYInputTransmitter = Some(InputTransmitter);

		let TermIDForInput = TerminalIdentifier;

		tokio::spawn(async move {
			while let Some(Data) = InputReceiver.recv().await {
				match PTYWriter.write_all(Data.as_bytes()) {
					Err(Error) => {
						dev_log!(
							"terminal",
							"error: [TerminalProvider] PTY write failed for \
							 ID {}: {}",
							TermIDForInput,
							Error
						);

						break;
					},

					Ok(_) => {},
				}
			}
		});

		let mut PTYReader =
			PtyPair.master.try_clone_reader().map_err(|Error| {
				Common::Enum::FileSystemIO {
					Path:"pty master".into(),

					Description:format!(
						"Failed to clone PTY reader: {}",
						Error
					),
				}
			})?;

		// Keep the master PTY alive past `CreateTerminal` so `ResizeTerminal`
		// can call `resize()` on it and so dropping it during `DisposeTerminal`
		// tears the shell down cleanly.
		let PTYMasterHandle:crate::ApplicationState::DTO::TerminalStateDTO::PtyMasterHandle =
			Arc::new(Mutex::new(PtyPair.master));

		TerminalState.PTYMaster = Some(PTYMasterHandle);

		let IPCProvider:Arc<dyn IPC::Provider::Trait> = self.Require();

		let TermIDForOutput = TerminalIdentifier;

		let AppHandleForOutput = self.ApplicationHandle.clone();

		// Arc clone so the reader task can read auto-reply rules without
		// holding any locks across await points.
		let AutoRepliesForOutput =
			Arc::clone(&self.ApplicationState.Feature.Terminals.AutoReplies);

		tokio::spawn(async move {
			let mut Buffer = [0u8; 8192];

			loop {
				match PTYReader.read(&mut Buffer) {
					Ok(count) if count > 0 => {
						// Buffer the bytes for replay-on-late-listener. The
						// SkyBridge install completes ~1500 ms after Cocoon
						// activates, and the shell's first prompt fires
						// immediately after `spawn_command`. Without a
						// buffer the prompt is silently lost and the user
						// sees an empty terminal pane until they type.
						AppendTerminalOutput(TermIDForOutput, &Buffer[..count]);

						let DataString =
							String::from_utf8_lossy(&Buffer[..count])
								.to_string();

						// Auto-reply: scan the output chunk for any registered
						// match strings and write the answer back
						// synchronously. The check is
						// intentionally cheap (snapshot + linear
						// scan): auto-reply lists are tiny (<10 entries) and
						// the hot path is the empty-list case (single  +
						//  check = ~10 ns on an M-series core).
						{
							let Rules = AutoRepliesForOutput.lock();

							if !Rules.is_empty() {
								for Rule in Rules.iter() {
									if DataString.contains(&Rule.Match) {
										let _ = AutoReplySender
											.try_send(Rule.Answer.clone());
									}
								}
							}
						}

						// Fan out in two directions so both consumers see
						// the bytes:
						//   1. Cocoon's extension host (via gRPC) - lets
						//      `vscode.window.onDidWriteTerminalData` and the
						//      SCM `$acceptTerminalProcessData` chain continue
						//      to function.
						//   2. Sky's webview (via Tauri event) - the UI xterm
						//      renderer subscribes to `sky://terminal/data` and
						//      draws the bytes into the user-visible terminal
						//      panel.
						// Without the Tauri emit the user sees a terminal
						// panel open but no shell output because gRPC-only
						// delivery bypasses the webview entirely (BATCH-19
						// Part B).
						let Payload =
							json!([TermIDForOutput, DataString.clone()]);

						match IPCProvider
							.SendNotificationToSideCar(
								"cocoon-main".into(),
								"$acceptTerminalProcessData".into(),
								Payload,
							)
							.await
						{
							Err(Error) => {
								dev_log!(
									"terminal",
									"warn: [TerminalProvider] Failed to send \
									 process data for ID {}: {}",
									TermIDForOutput,
									Error
								);
							},

							Ok(_) => {},
						}

						match AppHandleForOutput.emit(
							SkyEvent::Enum::TerminalData.AsStr(),
							json!({
								"id": TermIDForOutput,
								"data": DataString,
							}),
						) {
							Err(Error) => {
								dev_log!(
									"terminal",
									"warn: [TerminalProvider] \
									 sky://terminal/data emit failed for ID \
									 {}: {}",
									TermIDForOutput,
									Error
								);
							},

							Ok(_) => {},
						}
					},

					// Break on Ok(0) or Err
					_ => break,
				}
			}
		});

		let TermIDForExit = TerminalIdentifier;

		// BATCH-19 Part B: capture the PID before `ChildProcess` is moved into
		// the exit-watcher task so the exit log line can correlate with the
		// spawn log (`[TerminalProvider] localPty:spawn OK id=N pid=M`). Also
		// surface the actual exit status code - previously discarded via
		// `let _exit_status = ...`, which meant the log could only say "has
		// exited" without distinguishing a clean `exit 0`, `echo hi; exit`
		// flow from a crash. That distinction is what the BATCH-19 smoke test
		// needs to confirm the shell really ran and returned.
		let PIDForExit = ChildProcess.process_id();

		let EnvironmentClone = self.clone();

		tokio::spawn(async move {
			let ExitStatus = ChildProcess.wait();

			// portable-pty's `Child::wait()` returns `io::Result<ExitStatus>`.
			// `{:?}` on ExitStatus shows `success` and any captured code
			// without needing to commit to a specific accessor name (the
			// crate's exit-status API has varied across versions).
			let StatusSummary = match &ExitStatus {
				Ok(Code) => format!("exited {:?}", Code),
				Err(Error) => format!("wait failed: {}", Error),
			};

			dev_log!(
				"terminal",
				"[TerminalProvider] Process for terminal ID {} pid={:?} {}",
				TermIDForExit,
				PIDForExit,
				StatusSummary
			);

			let IPCProvider:Arc<dyn IPC::Provider::Trait> =
				EnvironmentClone.Require();

			match IPCProvider
				.SendNotificationToSideCar(
					"cocoon-main".into(),
					"$acceptTerminalProcessExit".into(),
					json!([TermIDForExit]),
				)
				.await
			{
				Err(Error) => {
					dev_log!(
						"terminal",
						"warn: [TerminalProvider] Failed to send process exit \
						 notification for ID {}: {}",
						TermIDForExit,
						Error
					);
				},

				Ok(_) => {},
			}

			// Clean up the terminal from the state. The guard is scoped so
			// it is released before the awaits below: a `parking_lot`
			// guard is not `Send`, and holding one across an await makes
			// the whole spawned future non-`Send`.
			{
				let mut Guard = EnvironmentClone
					.ApplicationState
					.Feature
					.Terminals
					.ActiveTerminals
					.lock();

				Guard.remove(&TermIDForExit);
			}

			// Drop the recent-output replay buffer; nothing left to replay
			// after the shell has exited.
			RemoveTerminalOutputBuffer(TermIDForExit);

			// Tell Sky the xterm panel should drop - mirrors the `sky://`
			// create emit above. Without this, the UI keeps a ghost panel
			// after the shell exits (user types `exit` and the pane still
			// lingers until the next render cycle).
			match LogSkyEmit(
				&EnvironmentClone.ApplicationHandle,
				SkyEvent::Enum::TerminalExit.AsStr(),
				json!({ "id": TermIDForExit }),
			) {
				Err(Error) => {
					dev_log!(
						"terminal",
						"warn: [TerminalProvider] sky://terminal/exit emit \
						 failed for ID {}: {}",
						TermIDForExit,
						Error
					);
				},

				Ok(_) => {},
			}

			// B6: Notify Cocoon so vscode.window.terminals removes the entry.
			// Cocoon's NotificationHandler maps `$acceptTerminalClosed` →
			// filters `__terminals` by id.
			let _ = crate::Vine::Client::SendNotification::Fn(
				"cocoon-main".to_string(),
				"$acceptTerminalClosed".to_string(),
				serde_json::json!({ "id": TermIDForExit }),
			)
			.await;
		});

		self.ApplicationState.Feature.Terminals.ActiveTerminals.lock().insert(
			TerminalIdentifier,
			Arc::new(Mutex::new(TerminalState.clone())),
		);

		// BATCH-19 Part B: let Sky render the new terminal panel without
		// waiting for Cocoon to round-trip a notification. The `sky://` event
		// channel is already how ShowTerminal / HideTerminal talk to the UI.
		//
		// RACE FIX: emit on a deferred tokio task (~120 ms) instead of
		// synchronously. The workbench's `LocalTerminalBackend.createProcess`
		// flow is:
		//   1. await this._proxy.createProcess(...)   // RPC IN-FLIGHT
		//   2. const pty = new LocalPty(id, ...)        // POST-await
		//   3. this._ptys.set(id, pty)                // POST-await
		// The patched `_connectToDirectProxy` listener for
		// `_localPtyService.onProcessReady` does
		// `this._ptys.get(e.id)?.handleReady(e.event)`. If we emit
		// synchronously while CreateTerminal is still inside step (1),
		// the Tauri event fires before step (3) - `_ptys.get(id)` returns
		// `undefined`, `handleReady` is skipped, `BasePty._onProcessReady`
		// never fires, `processManager._onProcessReady` never fires,
		// `ptyProcessReady` never resolves - and every `processManager.
		// write(data)` call (which `terminalInstance._handleOnData`
		// `await`s) hangs forever. The user sees the panel render but
		// every keystroke is silently dropped because `LocalPty.input`
		// is never reached. A 120 ms delay gives the RPC response
		// roundtrip + `_ptys.set` plenty of headroom on real hardware.
		// Same race applies to `sky://terminal/data` for the shell's
		// first prompt - the existing `AppendTerminalOutput` replay
		// buffer covers data, but the create event needs explicit
		// deferral because there's no replay path for ready.
		let CreateAppHandle = self.ApplicationHandle.clone();

		let CreateTermID = TerminalIdentifier;

		let CreateName = Name.clone();

		let CreatePID = TerminalState.OSProcessIdentifier;

		tokio::spawn(async move {
			// 20 ms: enough for the Tauri invoke round-trip +
			// `_ptys.set(id,pty)` to complete before
			// `onProcessReady` fires. The original 120 ms was
			// measured on a slow test machine; modern M-series hardware
			// completes the full cycle in <5 ms. 20 ms gives 4×
			// headroom.
			tokio::time::sleep(std::time::Duration::from_millis(20)).await;

			let CreatePayload = json!({
				"id": CreateTermID,
				"name": CreateName.clone(),
				"pid": CreatePID,
			});

			// `LogSkyEmit` makes the deferred emit visible under
			// `[DEV:SKY-EMIT]` so the next log dissection can confirm
			// the deferral landed (and how many `localPty:input` calls
			// arrived afterwards). The bare `.emit()` we replaced was
			// invisible to the histogram.
			match LogSkyEmit(
				&CreateAppHandle,
				SkyEvent::Enum::TerminalCreate.AsStr(),
				CreatePayload.clone(),
			) {
				Err(Error) => {
					dev_log!(
						"terminal",
						"warn: [TerminalProvider] sky://terminal/create emit \
						 failed for ID {}: {}",
						CreateTermID,
						Error
					);
				},

				Ok(_) => {},
			}

			// B6: Also notify Cocoon so vscode.window.terminals stays current
			// when terminals are created from the UI rather than via the
			// extension API (createTerminal()). Cocoon's NotificationHandler
			// maps `$acceptTerminalOpened` → pushes a stub to `__terminals`.
			match crate::Vine::Client::SendNotification::Fn(
				"cocoon-main".to_string(),

				"$acceptTerminalOpened".to_string(),

				serde_json::json!({ "id": CreateTermID, "name": CreateName, "pid": CreatePID }),
			)
			.await {
	Err(E) => {
					dev_log!(
						"terminal",

						"warn: [TerminalProvider] $acceptTerminalOpened notify failed ID={}: {}",

						CreateTermID,

						E
					);

	},

	Ok(_) => {}}
		});

		dev_log!(
			"terminal",
			"[TerminalProvider] localPty:spawn OK id={} pid={:?}",
			TerminalIdentifier,
			TerminalState.OSProcessIdentifier
		);

		Ok(
			json!({ "id": TerminalIdentifier, "name": Name, "pid": TerminalState.OSProcessIdentifier }),
		)
	}

	async fn SendTextToTerminal(
		&self,

		TerminalID:u64,

		Text:String,
	) -> Result<(), Common::Enum> {
		dev_log!(
			"terminal",
			"[TerminalProvider] Sending text to terminal ID: {}",
			TerminalID
		);

		let SenderOption = {
			let TerminalsGuard =
				self.ApplicationState.Feature.Terminals.ActiveTerminals.lock();

			match TerminalsGuard.get(&TerminalID) {
				Some(TerminalArc) => {
					let TerminalStateGuard = TerminalArc.lock();

					TerminalStateGuard.PTYInputTransmitter.clone()
				},

				None => None,
			}
		};

		match SenderOption {
			Some(Sender) => {
				Sender.send(Text).await.map_err(|Error| {
					Common::Enum::IPCError { Description:Error.to_string() }
				})
			},

			None => {
				Err(Common::Enum::IPCError {
					Description:format!(
						"Terminal with ID {} not found or has no input \
						 channel.",
						TerminalID
					),
				})
			},
		}
	}

	async fn DisposeTerminal(
		&self,

		TerminalID:u64,
	) -> Result<(), Common::Enum> {
		dev_log!(
			"terminal",
			"[TerminalProvider] Disposing terminal ID: {}",
			TerminalID
		);

		let TerminalArc = self
			.ApplicationState
			.Feature
			.Terminals
			.ActiveTerminals
			.lock()
			.remove(&TerminalID);

		match TerminalArc {
			Some(TerminalArc) => {
				// Dropping the PTY master's writer and reader handles will
				// signal the underlying process to terminate.
				drop(TerminalArc);
			},

			None => {},
		}

		Ok(())
	}

	async fn ShowTerminal(
		&self,

		TerminalID:u64,

		PreserveFocus:bool,
	) -> Result<(), Common::Enum> {
		dev_log!(
			"terminal",
			"[TerminalProvider] Showing terminal ID: {}",
			TerminalID
		);

		self.ApplicationHandle
			.emit(
				SkyEvent::Enum::TerminalShow.AsStr(),
				json!({ "id": TerminalID, "preserveFocus": PreserveFocus }),
			)
			.map_err(|Error| {
				Common::Enum::UserInterfaceInteraction {
					Reason:Error.to_string(),
				}
			})
	}

	async fn HideTerminal(&self, TerminalID:u64) -> Result<(), Common::Enum> {
		dev_log!(
			"terminal",
			"[TerminalProvider] Hiding terminal ID: {}",
			TerminalID
		);

		// Low-frequency lifecycle event - safe to route through
		// `LogSkyEmit` for histogram visibility.
		LogSkyEmit(
			&self.ApplicationHandle,
			SkyEvent::Enum::TerminalHide.AsStr(),
			json!({ "id": TerminalID }),
		)
		.map_err(|Error| {
			Common::Enum::UserInterfaceInteraction { Reason:Error.to_string() }
		})
	}

	async fn GetTerminalProcessID(
		&self,

		TerminalID:u64,
	) -> Result<Option<u32>, Common::Enum> {
		let TerminalsGuard =
			self.ApplicationState.Feature.Terminals.ActiveTerminals.lock();

		Ok(match TerminalsGuard.get(&TerminalID) {
			Some(t) => {
				let g = t.lock();

				g.OSProcessIdentifier
			},

			None => None,
		})
	}

	async fn ResizeTerminal(
		&self,

		TerminalID:u64,

		Columns:u16,

		Rows:u16,
	) -> Result<(), Common::Enum> {
		if Columns == 0 || Rows == 0 {
			return Err(Common::Enum::InvalidArgument {
				ArgumentName:"Columns/Rows".to_string(),
				Reason:format!(
					"Columns and Rows must be ≥ 1 (got {}×{})",
					Columns, Rows
				),
			});
		}

		// Pull the shared master-PTY handle out of the state lock before
		// touching it so we never hold the outer terminals map while
		// performing IO.
		let MasterOption = {
			let TerminalsGuard =
				self.ApplicationState.Feature.Terminals.ActiveTerminals.lock();

			match TerminalsGuard.get(&TerminalID) {
				Some(TerminalArc) => {
					let TerminalStateGuard = TerminalArc.lock();

					TerminalStateGuard.PTYMaster.clone()
				},

				None => None,
			}
		};

		let Master = MasterOption.ok_or_else(|| {
			Common::Enum::IPCError {
				Description:format!(
					"Terminal with ID {} not found or has no PTY master \
					 handle.",
					TerminalID
				),
			}
		})?;

		let Size =
			PtySize { rows:Rows, cols:Columns, pixel_width:0, pixel_height:0 };

		// Method resolution walks through MutexGuard → Box → dyn MasterPty,
		// so `Guard.resize(...)` dispatches straight to the trait impl. Keep
		// the call inside `spawn_blocking` even though portable-pty's resize
		// is nominally fast - SIGWINCH delivery can stall briefly when the
		// child shell is ptrace-frozen or mid-syscall.
		tokio::task::spawn_blocking(move || {
			let Guard = Master.lock();

			Guard.resize(Size).map_err(|Error| Error.to_string())
		})
		.await
		.map_err(|Error| {
			Common::Enum::IPCError {
				Description:format!("resize join error: {}", Error),
			}
		})?
		.map_err(|Error| {
			Common::Enum::IPCError {
				Description:format!("PTY resize failed: {}", Error),
			}
		})?;

		dev_log!(
			"terminal",
			"[TerminalProvider] Resized terminal ID {} to {}×{}",
			TerminalID,
			Columns,
			Rows
		);

		Ok(())
	}
}
