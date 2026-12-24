//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider: leaf

// Still pending: terminal profile resolution + env var management beyond the
// EnvironmentVariableCollection pass, colour schemes, bell / visual
// notifications, in-pane search, reconnect for crashed processes, tab +
// split-view, process tree, font config. Implemented below: PTY spawn with
// shell integration (OSC 633), env inheritance + collection application,
// input/output/exit tasks, replay buffer, resize (PtySize) and exit
// notification.
#[async_trait]
impl Terminal::Provider::Trait for MountainEnvironment {
	/// Creates a new terminal instance, spawns a PTY, and manages its I/O.
	async fn CreateTerminal(
		&self,

		OptionsValue:Value,
	) -> Result<Value, Error_Common::Enum> {
		let (DefaultProfile, AutomationProfile) =
			super::super::super::super::MountainEnvironment::EnvironmentProvider::Identity::ResolveTerminalProfiles::Fn(
				self,
			)
			.await;

		let DefaultShell = DefaultProfile.Path.clone();

		// Apply the configured default profile's args when the launch options
		// do not pin their own shell or arguments.
		let mut StateOptions = OptionsValue.clone();

		if StateOptions.get("shellPath").is_none()
			&& StateOptions.get("shellArgs").is_none()
			&& !DefaultProfile.Args.is_empty()
		{
			if let Some(Object) = StateOptions.as_object_mut() {
				Object.insert(
					"shellArgs".to_string(),
					json!(DefaultProfile.Args),
				);
			}
		}

		let Name = M!(OptionsValue |> Key("name") |> Texted |> Or("terminal") |> Genic);

		let ExtHostTerminalId:Option<String> = M!(OptionsValue
			|> Key("extHostTerminalId")
			|> Texted
			|> Map(|Each| Each.to_string()));

		let IsExtensionCustomPty = M!(OptionsValue |> Key("isExtensionCustomPtyTerminal") |> Flagged |> Or(false));

		let IPCProvider:Arc<dyn IPC::Provider::Trait> = self.Require();

		// A `localPty:createProcess` follow-up for a terminal the ext host
		// already created carries the same `extHostTerminalId`; reuse the host
		// id instead of spawning a second PTY or emitting a second open.
		if let Some(ExtHostId) = ExtHostTerminalId.as_deref() {
			if let Some(ExistingID) = HostIdForExtHostTerminal(ExtHostId) {
				let ExistingPid = self
					.ApplicationState
					.Feature
					.Terminals
					.with_active(|Map| {
						Map.read(&ExistingID, |_, Entry| {
							Entry.lock().OSProcessIdentifier
						})
					})
					.flatten();

				dev_log!(
					"terminal",
					"[TerminalProvider] Reusing terminal ID {} for ext host terminal {}",
					ExistingID,
					ExtHostId
				);

				return Ok(json!({
					"id": ExistingID,
					"name": &Name,
					"pid": ExistingPid,
				}));
			}
		}

		// Extension-owned pseudoterminal: no native PTY is spawned. The ext
		// host owns the process; this provider only forwards input/resize/
		// shutdown to it and mirrors output through the existing Sky channels.
		if IsExtensionCustomPty {
			let ExtensionID = self.ApplicationState.GetNextTerminalIdentifier();

			let _ = ExtensionTerminalMap().insert(
				ExtensionID,
				ExtensionTerminal {
					ExtHostTerminalId:ExtHostTerminalId.clone(),
				},
			);

			if let Some(ExtHostId) = ExtHostTerminalId.as_deref() {
				RememberExtHostTerminal(ExtHostId, ExtensionID);
			}

			SendEnvironmentVariableCollections(&IPCProvider).await;

			AnnounceDefaultProfile(
				self,
				&DefaultProfile,
				&AutomationProfile,
				false,
			)
			.await;

			SendCocoonNotification(
				&IPCProvider,
				"$acceptTerminalOpened",
				OpenedPayloadOf(
					ExtensionID,
					&Name,
					Some(-1),
					ExtHostTerminalId.as_deref(),
					&OptionsValue,
				),
			)
			.await;

			StartExtensionTerminal(&IPCProvider, ExtensionID).await;

			let CreateAppHandle = self.ApplicationHandle.clone();

			let CreateTermID = ExtensionID;

			let CreateName = Name.clone();

			let CreateExtHostId = ExtHostTerminalId.clone();

			tokio::spawn(async move {
				tokio::time::sleep(std::time::Duration::from_millis(20)).await;

				let CreatePayload = json!({
					"extHostTerminalId": CreateExtHostId,
					"id": CreateTermID,
					"isExtensionTerminal": true,
					"name": CreateName,
					"pid": 0,
				});

				match LogSkyEmit(
					&CreateAppHandle,
					SkyEvent::Enum::TerminalCreate.AsStr(),
					CreatePayload,
				) {
					Err(Error) => {
						dev_log!(
							"terminal",
							"warn: [TerminalProvider] sky://terminal/create emit \
							 failed for extension terminal ID {}: {}",
							CreateTermID,
							Error
						);
					},

					Ok(_) => {},
				}
			});

			dev_log!(
				"terminal",
				"[TerminalProvider] extension terminal created ID: {}, Name: '{}'",
				ExtensionID,
				Name
			);

			return Ok(json!({ "id": ExtensionID, "name": &Name, "pid": 0 }));
		}

		let TerminalIdentifier =
			self.ApplicationState.GetNextTerminalIdentifier();

		dev_log!(
			"terminal",
			"[TerminalProvider] Creating terminal ID: {}, Name: '{}'",
			TerminalIdentifier,
			Name
		);

		let mut TerminalState = TerminalStateDTO::Create(
			TerminalIdentifier,
			Name.clone(),
			&StateOptions,
			DefaultShell.clone(),
		)
		.map_err(|e| {
			Error_Common::Enum::ConfigurationLoad {
				Description:format!("Failed to create terminal state: {}", e),
			}
		})?;

		let PtySystem = NativePtySystem::default();

		let PtyPair =
			PtySystem.openpty(PtySize::default()).map_err(|Error| {
				Error_Common::Enum::IPCError {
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

		// Terminal identity keys upstream's workbench adds before the pty
		// host spawns the shell (`addTerminalEnvironmentKeys`). A
		// GUI-launched Mountain inherits neither from its launcher.
		MergedEnvironment.insert("TERM_PROGRAM".into(), "vscode".into());

		MergedEnvironment.insert("COLORTERM".into(), "truecolor".into());

		// Apply every extension's registered EnvironmentVariableCollection
		// mutations BEFORE shell integration so the integration's env
		// (which extensions never see) takes precedence on conflicts -
		// no extension should be able to break the OSC 633 inputs.
		super::super::super::super::TerminalEnvironmentCollection::Apply::ApplyToEnvironment::Fn(
			&mut MergedEnvironment,
		);

		// Match upstream's pty host (`node-pty` `name: 'xterm-256color'`):
		// TERM in Mountain's own environment is whatever launched the app
		// (often `dumb` from a supervisor or agent shell). A `dumb`
		// terminal makes zsh's async prompt redraw (`zle .reset-prompt`)
		// reprint the prompt on a new line instead of in place, which the
		// user sees as two prompts on terminal startup. Give the shell a
		// capable terminal type on Unix.
		if !cfg!(windows) {
			MergedEnvironment.insert("TERM".into(), "xterm-256color".into());
		}

		// Apply shell integration injection (OSC 633 command tracking).
		// Mutates args and env vars before the PTY is spawned; no-op when
		// the shell is unsupported or LAND_SHELL_INTEGRATION=0 is set.
		match super::super::super::super::Terminal::Computation::Compute::Fn(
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

		// Per-terminal shell-integration nonce. The injected scripts read
		// `VSCODE_NONCE` and include it on OSC 633 env sequences; Sky stores
		// the same value from the create payload and trusts only matching
		// reports.
		let ShellIntegrationNonce = format!(
			"{:016x}{:016x}",
			rand::random::<u64>(),
			rand::random::<u64>()
		);

		MergedEnvironment
			.insert("VSCODE_NONCE".into(), ShellIntegrationNonce.clone());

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
				Error_Common::Enum::IPCError {
					Description:format!(
						"Failed to spawn shell process: {}",
						Error
					),
				}
			})?;

		TerminalState.OSProcessIdentifier = ChildProcess.process_id();

		let mut PTYWriter = PtyPair.master.take_writer().map_err(|Error| {
			Error_Common::Enum::FileSystemIO {
				Description:format!("Failed to take PTY writer: {}", Error),

				Path:"pty master".into(),
			}
		})?;

		let (InputTransmitter, mut InputReceiver) =
			TokioMPSC::channel::<String>(32);

		// Clone the sender before moving it into TerminalState so the PTY
		// output reader task can auto-reply to matching output chunks.
		let AutoReplySender = InputTransmitter.clone();

		TerminalState.PTYInputTransmitter = Some(InputTransmitter);

		tokio::spawn(async move {
			while let Some(Data) = InputReceiver.recv().await {
				match PTYWriter.write_all(Data.as_bytes()) {
					Err(Error) => {
						dev_log!(
							"terminal",
							"error: [TerminalProvider] PTY write failed for \
							 ID {}: {}",
							TerminalIdentifier,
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
				Error_Common::Enum::FileSystemIO {
					Description:format!(
						"Failed to clone PTY reader: {}",
						Error
					),

					Path:"pty master".into(),
				}
			})?;

		// Keep the master PTY alive past `CreateTerminal` so `ResizeTerminal`
		// can call `resize()` on it and so dropping it during `DisposeTerminal`
		// tears the shell down cleanly.

		TerminalState.PTYMaster = Some({
			let Eliminated: crate::ApplicationState::DTO::Surface::TerminalStateDTO::PtyMasterHandle::Type = Arc::new(Mutex::new(PtyPair.master));

			Eliminated
		});

		// Register the state before announcing the open so an immediate
		// `$sendText` from the ext host resolves the input channel.
		let _ =
			self.ApplicationState.Feature.Terminals.with_active_mut(|Map| {
				Map.insert(
					TerminalIdentifier,
					Arc::new(Mutex::new(TerminalState.clone())),
				)
			});

		if let Some(ExtHostId) = ExtHostTerminalId.as_deref() {
			RememberExtHostTerminal(ExtHostId, TerminalIdentifier);
		}

		SendEnvironmentVariableCollections(&IPCProvider).await;

		AnnounceDefaultProfile(
			self,
			&DefaultProfile,
			&AutomationProfile,
			false,
		)
		.await;

		SendCocoonNotification(
			&IPCProvider,
			"$acceptTerminalOpened",
			OpenedPayloadOf(
				TerminalIdentifier,
				&Name,
				TerminalState.OSProcessIdentifier.map(|Pid| i64::from(Pid)),
				ExtHostTerminalId.as_deref(),
				&OptionsValue,
			),
		)
		.await;

		let TermIDForOutput = TerminalIdentifier;

		let AppHandleForOutput = self.ApplicationHandle.clone();

		// Clone the shared handle so the reader task can consult
		// auto-reply rules without holding any locks across await points.
		let TerminalsForOutput =
			self.ApplicationState.Feature.Terminals.clone();

		// portable-pty's reader is a blocking `std::io::Read`. Reading it on a
		// tokio task pinned one runtime worker per terminal; read on the
		// blocking pool and forward chunks over a channel instead.
		let (ChunkSender, mut ChunkReceiver) =
			TokioMPSC::channel::<Vec<u8>>(64);

		tokio::task::spawn_blocking(move || {
			let mut Buffer = [0u8; 8192];

			loop {
				match PTYReader.read(&mut Buffer) {
					Ok(count) if count > 0 => {
						if ChunkSender
							.blocking_send(Buffer[..count].to_vec())
							.is_err()
						{
							break;
						}
					},

					// Break on Ok(0) or Err
					_ => break,
				}
			}
		});

		tokio::spawn(async move {
			while let Some(First) = ChunkReceiver.recv().await {
				// Coalesce chunks already queued: a burst (build output,
				// `yes`) arrives as several reads, and one fan-out per burst
				// beats one per read without adding latency when the queue
				// is empty.
				let mut Chunk = First;

				while let Ok(Next) = ChunkReceiver.try_recv() {
					Chunk.extend_from_slice(&Next);
				}

				{
					{
						// Buffer the bytes for replay-on-late-listener. The
						// SkyBridge install completes ~1500 ms after Cocoon
						// activates, and the shell's first prompt fires
						// immediately after `spawn_command`. Without a
						// buffer the prompt is silently lost and the user
						// sees an empty terminal pane until they type.
						AppendTerminalOutput(TermIDForOutput, &Chunk);

						let DataString =
							String::from_utf8_lossy(&Chunk).to_string();

						// Auto-reply: scan the output chunk for any registered
						// match strings and write the answer back
						// synchronously. The check is
						// intentionally cheap (snapshot + linear
						// scan): auto-reply lists are tiny (<10 entries) and
						// the hot path is the empty-list case (one
						// `is_empty()` check, ~10 ns on an M-series core).
						TerminalsForOutput.with_auto_replies(|Rules| {
							if !Rules.is_empty() {
								let Matching:Vec<&crate::ApplicationState::State::FeatureState::Surface::Terminals::AutoReplyRule::Struct> = Rules
									.iter()
									.filter(|Rule| DataString.contains(&Rule.Match))
									.collect();

								// A user-custom answer wins over default
								// answers for the same chunk; only when no
								// custom rule matches are default rules sent.
								let HasCustom = Matching
									.iter()
									.any(|Rule| Rule.UseCustomAnswer);

								for Rule in Matching {
									if HasCustom && !Rule.UseCustomAnswer {
										continue;
									}

									let _ = AutoReplySender
										.try_send(Rule.Answer.clone());
								}
							}
						});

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
						// delivery bypasses the webview entirely.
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
								"data": DataString,
								"id": TermIDForOutput,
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
					}
				}
			}
		});

		let TermIDForExit = TerminalIdentifier;

		let ExitExtHostId = ExtHostTerminalId.clone();

		// Capture the PID before `ChildProcess` is moved into the
		// exit-watcher task so the exit log line can correlate with the
		// spawn log (`[TerminalProvider] localPty:spawn OK id=N pid=M`). Also
		// surface the actual exit status code - it was previously discarded,
		// which meant the log could only say "has exited" without
		// distinguishing a clean `exit 0`, `echo hi; exit` flow from a crash.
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

			let (ExitCode, ExitSignal) = match &ExitStatus {
				Ok(Code) => {
					(
						Code.exit_code() as i64,
						Code.signal().map(|Each| Each.to_string()),
					)
				},

				Err(_) => (-1, None),
			};

			dev_log!(
				"terminal",
				"[TerminalProvider] Process for terminal ID {} pid={:?} {}",
				TermIDForExit,
				PIDForExit,
				StatusSummary
			);

			match {
				let Eliminated:Arc<dyn IPC::Provider::Trait> =
					EnvironmentClone.Require();

				Eliminated
			}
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
			EnvironmentClone
				.ApplicationState
				.Feature
				.Terminals
				.with_active_mut(|Map| {
					Map.remove(&TermIDForExit);
				});

			ForgetExtHostTerminal(ExitExtHostId.as_deref());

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
				json!({
					"code": ExitCode,
					"id": TermIDForExit,
					"signal": ExitSignal,
				}),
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

			// Notify Cocoon so vscode.window.terminals removes the entry.
			// Cocoon's NotificationHandler maps `$acceptTerminalClosed` →
			// filters `__terminals` by id.
			let _ = crate::Vine::Client::Dispatch::SendNotification::Fn(
				"cocoon-main".to_string(),
				"$acceptTerminalClosed".to_string(),
				serde_json::json!({ "id": TermIDForExit }),
			)
			.await;
		});

		// Let Sky render the new terminal panel without waiting for Cocoon
		// to round-trip a notification. The `sky://` event channel is already
		// how ShowTerminal / HideTerminal talk to the UI.
		//
		// RACE FIX: emit on a deferred tokio task (~20 ms) instead of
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
		// is never reached. A 20 ms delay gives the RPC response roundtrip
		// + `_ptys.set` plenty of headroom on real hardware.
		// Same race applies to `sky://terminal/data` for the shell's
		// first prompt - the existing `AppendTerminalOutput` replay
		// buffer covers data, but the create event needs explicit
		// deferral because there's no replay path for ready.
		let CreateAppHandle = self.ApplicationHandle.clone();

		let CreateTermID = TerminalIdentifier;

		let CreateName = Name.clone();

		let CreatePID = TerminalState.OSProcessIdentifier;

		let CreateExtHostId = ExtHostTerminalId.clone();

		let CreateNonce = ShellIntegrationNonce.clone();

		tokio::spawn(async move {
			// 20 ms: enough for the Tauri invoke round-trip +
			// `_ptys.set(id,pty)` to complete before
			// `onProcessReady` fires. The original 120 ms was
			// measured on a slow test machine; modern M-series hardware
			// completes the full cycle in <5 ms. 20 ms gives 4×
			// headroom.
			tokio::time::sleep(std::time::Duration::from_millis(20)).await;

			let mut CreatePayload = json!({
				"id": CreateTermID,
				"name": &CreateName,
				"pid": CreatePID,
			});

			if let Some(ExtHostId) = &CreateExtHostId {
				if let Value::Object(Map) = &mut CreatePayload {
					Map.insert(
						"extHostTerminalId".to_string(),
						json!(ExtHostId),
					);
				}
			}

			if let Value::Object(Map) = &mut CreatePayload {
				Map.insert(
					"shellIntegrationNonce".to_string(),
					json!(CreateNonce),
				);
			}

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

	/// Sends `Text` to the terminal's input channel.
	///
	/// # Errors
	///
	/// Returns `IPCError` when the terminal is unknown or has no input channel,
	/// or when the channel send fails.
	async fn SendTextToTerminal(
		&self,

		TerminalID:u64,

		Text:String,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"terminal",
			"[TerminalProvider] Sending text to terminal ID: {}",
			TerminalID
		);

		if IsExtensionTerminal(TerminalID) {
			let IPCProvider:Arc<dyn IPC::Provider::Trait> = self.Require();

			SendCocoonNotification(
				&IPCProvider,
				"$acceptProcessInput",
				json!([TerminalID, Text]),
			)
			.await;

			return Ok(());
		}

		match self
			.ApplicationState
			.Feature
			.Terminals
			.with_active(|Map| {
				Map.read(&TerminalID, |_, TerminalArc| {
					TerminalArc.lock().PTYInputTransmitter.clone()
				})
			})
			.flatten()
		{
			Some(Sender) => {
				Sender.send(Text).await.map_err(|Error| {
					Error_Common::Enum::IPCError {
						Description:Error.to_string(),
					}
				})
			},

			None => {
				Err(Error_Common::Enum::IPCError {
					Description:format!(
						"Terminal with ID {} not found or has no input \
						 channel.",
						TerminalID
					),
				})
			},
		}
	}

	/// Removes the terminal from state and drops its PTY handle.
	///
	/// Unknown ids return `Ok(())`.
	async fn DisposeTerminal(
		&self,

		TerminalID:u64,
	) -> Result<(), Error_Common::Enum> {
		dev_log!(
			"terminal",
			"[TerminalProvider] Disposing terminal ID: {}",
			TerminalID
		);

		if RemoveExtensionTerminal(TerminalID) {
			let IPCProvider:Arc<dyn IPC::Provider::Trait> = self.Require();

			SendCocoonNotification(
				&IPCProvider,
				"$acceptProcessShutdown",
				json!([TerminalID, true]),
			)
			.await;

			SendCocoonNotification(
				&IPCProvider,
				"$acceptTerminalClosed",
				json!({ "id": TerminalID }),
			)
			.await;

			SendCocoonNotification(
				&IPCProvider,
				"$closeTerminal",
				json!([TerminalID]),
			)
			.await;

			return Ok(());
		}

		let TerminalArc = self
			.ApplicationState
			.Feature
			.Terminals
			.with_active_mut(|Map| Map.remove(&TerminalID));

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

	/// Emits `TerminalShow` for the terminal.
	///
	/// # Errors
	///
	/// Returns `UserInterfaceInteraction` when the event cannot be emitted.
	async fn ShowTerminal(
		&self,

		TerminalID:u64,

		PreserveFocus:bool,
	) -> Result<(), Error_Common::Enum> {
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
				Error_Common::Enum::UserInterfaceInteraction {
					Reason:Error.to_string(),
				}
			})
	}

	/// Emits `TerminalHide` for the terminal.
	///
	/// # Errors
	///
	/// Returns `UserInterfaceInteraction` when the event cannot be emitted.
	async fn HideTerminal(
		&self,

		TerminalID:u64,
	) -> Result<(), Error_Common::Enum> {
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
			Error_Common::Enum::UserInterfaceInteraction {
				Reason:Error.to_string(),
			}
		})
	}

	/// Returns the OS process id of the terminal's shell, or `None` when the
	/// terminal is unknown or has no recorded pid.
	async fn GetTerminalProcessID(
		&self,

		TerminalID:u64,
	) -> Result<Option<u32>, Error_Common::Enum> {
		Ok(self
			.ApplicationState
			.Feature
			.Terminals
			.with_active(|Map| {
				Map.read(&TerminalID, |_, t| {
					let g = t.lock();

					g.OSProcessIdentifier
				})
			})
			.flatten())
	}

	/// Resizes the terminal's PTY to `Columns` x `Rows`.
	///
	/// # Errors
	///
	/// Returns `InvalidArgument` when `Columns` or `Rows` is zero, and
	/// `IPCError` when the terminal or its PTY master is missing or the resize
	/// fails.
	async fn ResizeTerminal(
		&self,

		TerminalID:u64,

		Columns:u16,

		Rows:u16,
	) -> Result<(), Error_Common::Enum> {
		if Columns == 0 || Rows == 0 {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Columns/Rows".to_string(),
				Reason:format!(
					"Columns and Rows must be ≥ 1 (got {}×{})",
					Columns, Rows
				),
			});
		}

		if IsExtensionTerminal(TerminalID) {
			let IPCProvider:Arc<dyn IPC::Provider::Trait> = self.Require();

			SendCocoonNotification(
				&IPCProvider,
				"$acceptProcessResize",
				json!([TerminalID, Columns, Rows]),
			)
			.await;

			SendCocoonNotification(
				&IPCProvider,
				"$acceptTerminalDimensions",
				json!([TerminalID, Columns, Rows]),
			)
			.await;

			return Ok(());
		}

		// Pull the shared master-PTY handle out of the state lock before
		// touching it so we never hold the outer terminals map while
		// performing IO.
		let MasterOption = self
			.ApplicationState
			.Feature
			.Terminals
			.with_active(|Map| {
				Map.read(&TerminalID, |_, TerminalArc| {
					TerminalArc.lock().PTYMaster.clone()
				})
			})
			.flatten();

		let Master = MasterOption.ok_or_else(|| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"Terminal with ID {} not found or has no PTY master \
					 handle.",
					TerminalID
				),
			}
		})?;

		let Size =
			PtySize { cols:Columns, pixel_height:0, pixel_width:0, rows:Rows };

		// Method resolution walks through MutexGuard → Box → dyn MasterPty,
		// so `Guard.resize(...)` dispatches straight to the trait impl. Keep
		// the call inside `spawn_blocking` even though portable-pty's resize
		// is nominally fast - SIGWINCH delivery can stall briefly when the
		// child shell is ptrace-frozen or mid-syscall.
		tokio::task::spawn_blocking(move || {
			Master.lock().resize(Size).map_err(|Error| Error.to_string())
		})
		.await
		.map_err(|Error| {
			Error_Common::Enum::IPCError {
				Description:format!("resize join error: {}", Error),
			}
		})?
		.map_err(|Error| {
			Error_Common::Enum::IPCError {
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

	/// Registers a terminal profile provider under `ProviderHandle` in the
	/// shared provider registry (`ProviderType::TerminalProfile`).
	async fn RegisterTerminalProfileProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RequireProviderHandle(ProviderHandle)?;

		let Registration = ProviderRegistrationDTO {
			ExtensionIdentifier:json!({}),

			Handle:ProviderHandle,

			Options:None,

			ProviderType:ProviderType::Enum::TerminalProfile,

			Selector:json!({ "handle": ProviderHandle }),

			SideCarIdentifier,
		};

		self.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(ProviderHandle, Registration);

		Ok(())
	}

	/// Registers a terminal link provider under `ProviderHandle` in the
	/// shared provider registry (`ProviderType::TerminalLink`).
	async fn RegisterTerminalLinkProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RequireProviderHandle(ProviderHandle)?;

		let Registration = ProviderRegistrationDTO {
			ExtensionIdentifier:json!({}),

			Handle:ProviderHandle,

			Options:None,

			ProviderType:ProviderType::Enum::TerminalLink,

			Selector:json!({ "handle": ProviderHandle }),

			SideCarIdentifier,
		};

		self.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(ProviderHandle, Registration);

		Ok(())
	}

	/// Registers a terminal quick-fix provider in the service registry.
	async fn RegisterTerminalQuickFixProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RequireProviderHandle(ProviderHandle)?;

		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.TerminalQuickFixProviders
			.Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"sidecar": SideCarIdentifier,
				}),
			);

		Ok(())
	}

	/// Registers a terminal completion provider in the service registry.
	async fn RegisterTerminalCompletionProvider(
		&self,

		ProviderHandle:u32,

		SideCarIdentifier:String,
	) -> Result<(), Error_Common::Enum> {
		RequireProviderHandle(ProviderHandle)?;

		self.ApplicationState
			.Feature
			.MainThread
			.Services
			.TerminalCompletionProviders
			.Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"sidecar": SideCarIdentifier,
				}),
			);

		Ok(())
	}
}

use std::{
	io::Write,
	sync::{Arc, OnceLock},
};
use bbtree::BBTreeMap;
use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
	LanguageFeature::DTO::ProviderType,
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
use super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO,
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};

use super::super::Output::AppendTerminalOutput::Fn as AppendTerminalOutput;
use super::super::Output::Fn::Fn as Fn;
use super::super::Output::RemoveTerminalOutputBuffer::Fn as RemoveTerminalOutputBuffer;
use super::super::Extensions::ExtensionTerminal::Struct as ExtensionTerminal;
use super::super::Extensions::ExtensionTerminalMap::Fn as ExtensionTerminalMap;
use super::super::Extensions::IsExtensionTerminal::Fn as IsExtensionTerminal;
use super::super::Extensions::HostIdForExtHostTerminal::Fn as HostIdForExtHostTerminal;
use super::super::Extensions::RememberExtHostTerminal::Fn as RememberExtHostTerminal;
use super::super::Extensions::ForgetExtHostTerminal::Fn as ForgetExtHostTerminal;
use super::super::Extensions::RemoveExtensionTerminal::Fn as RemoveExtensionTerminal;
use super::super::Profiles::Default::OpenedPayloadOf::Fn as OpenedPayloadOf;
use super::super::Profiles::Default::SendCocoonNotification::Fn as SendCocoonNotification;
use super::super::Profiles::Launch::AnnounceDefaultProfile::Fn as AnnounceDefaultProfile;
use super::super::Profiles::Launch::SendEnvironmentVariableCollections::Fn as SendEnvironmentVariableCollections;
use super::super::Profiles::Launch::StartExtensionTerminal::Fn as StartExtensionTerminal;
use super::super::Profiles::Launch::RequireProviderHandle::Fn as RequireProviderHandle;
