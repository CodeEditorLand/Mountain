//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider: leaf

// Terminal profile resolution lives in `Environment::Terminal::Profiles` and
// environment-variable management in `TerminalEnvironmentCollection`; this
// provider consumes both at launch. Implemented below: PTY spawn with shell
// integration (OSC 633), env inheritance + collection application,
// per-terminal launch `env` overrides (set/remove), input/output/exit tasks,
// replay buffer, output gating until `localPty:start` for `createProcess`
// terminals, resize (PtySize), explicit child termination on dispose and exit
// notification. Renderer-owned concerns (colour schemes, bell / visual
// notifications, in-pane search, tab + split-view, font config) and OS-process
// concerns not modelled here (crash reconnect, process tree) stay outside this
// provider.
#[async_trait]
impl Terminal::Provider::TerminalProviderTrait for MountainEnvironment {
	/// Creates a new terminal instance, spawns a PTY, and manages its I/O.
	async fn CreateTerminal(
		&self,

		OptionsValue: Value,
	) -> Result<Value, Error_Common::ErrorCommon> {
		let (DefaultProfile, _) =
			super::super::super::super::MountainEnvironment::EnvironmentProvider::Identity::ResolveTerminalProfiles::Fn(
				self,
			)
			.await;

		let DefaultShell = DefaultProfile.Path.clone();

		// Apply the configured default profile's args when the launch options
		// do not pin their own shell or arguments.
		let mut StateOptions = OptionsValue.clone();

		// VS Code's `IShellLaunchConfig` (what the workbench's
		// `localPty:createProcess` forwards) names the shell `executable` and
		// its arguments `args`; Mountain's `TerminalStateDTO::Create` reads
		// `shellPath` / `shellArgs`. Accept both spellings so task terminals
		// (e.g. `powershell -File tests/run-all.ps1 -Only js`) launch their
		// command instead of the default interactive shell.
		let MissingShellPath = StateOptions
			.get("shellPath")
			.and_then(Value::as_str)
			.map(str::is_empty)
			.unwrap_or(true);

		if MissingShellPath {
			if let Some(Executable) = OptionsValue
				.get("executable")
				.and_then(Value::as_str)
				.filter(|Text| !Text.is_empty())
			{
				if let Some(Object) = StateOptions.as_object_mut() {
					Object.insert("shellPath".to_string(), json!(Executable));
				}
			}
		}

		if StateOptions.get("shellArgs").is_none() {
			let LaunchArgs = match OptionsValue.get("args") {
				Some(Value::Array(Items)) => {
					Items
						.iter()
						.filter_map(|Item| {
							match Item {
								Value::String(Text) => Some(Text.clone()),
								Value::Number(Number) => {
									Some(Number.to_string())
								},
								_ => None,
							}
						})
						.collect::<Vec<String>>()
				},

				Some(Value::String(Text)) => SplitShellCommandLine(Text),

				_ => Vec::new(),
			};

			if !LaunchArgs.is_empty() {
				if let Some(Object) = StateOptions.as_object_mut() {
					Object.insert("shellArgs".to_string(), json!(LaunchArgs));
				}
			}
		}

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

		let ExtHostTerminalID: Option<String> = M!(OptionsValue
			|> Key("extHostTerminalId")
			|> Texted
			|> Map(|Each| Each.to_string()));

		let IsExtensionCustomPTY = M!(OptionsValue |> Key("isExtensionCustomPtyTerminal") |> Flagged |> Or(false));

		let IPCProvider: Arc<dyn IPC::Provider::IPCProviderTrait> =
			self.Require();

		// A `localPty:createProcess` follow-up for a terminal the ext host
		// already created carries the same `extHostTerminalId`; reuse the host
		// id instead of spawning a second PTY or emitting a second open.
		if let Some(ExtHostID) = ExtHostTerminalID.as_deref() {
			if let Some(ExistingID) = HostIDForExtHostTerminal(ExtHostID) {
				let ExistingPID = self
					.ApplicationState
					.Feature
					.Terminals
					.ReadTerminal(ExistingID, |Terminal| {
						Terminal.OSProcessIdentifier
					})
					.flatten();

				dev_log!(
					"terminal",
					"[TerminalProvider] Reusing terminal ID {} for ext host terminal {}",
					ExistingID,
					ExtHostID
				);

				return Ok(json!({
					"id": ExistingID,
					"name": &Name,
					"pid": ExistingPID,
				}));
			}
		}

		// Extension-owned pseudoterminal: no native PTY is spawned. The ext
		// host owns the process; this provider only forwards input/resize/
		// shutdown to it and mirrors output through the existing Sky channels.
		if IsExtensionCustomPTY {
			#[cfg(not(feature = "ReactorTerminalState"))]
			let ExtensionID = self.ApplicationState.GetNextTerminalIdentifier();

			#[cfg(feature = "ReactorTerminalState")]
			let ExtensionID =
				self.ApplicationState.GetNextTerminalIdentifier().await;

			let _ = ExtensionTerminalMap().insert(
				ExtensionID,
				ExtensionTerminal {
					ExtHostTerminalID: ExtHostTerminalID.clone(),
				},
			);

			if let Some(ExtHostID) = ExtHostTerminalID.as_deref() {
				RememberExtHostTerminal(ExtHostID, ExtensionID);
			}

			SendEnvironmentVariableCollections(&IPCProvider).await;

			// `$acceptDefaultProfile` is owned by the init/config-change
			// announcements
			// (`SendDefaultProfileAtInit`/`SendDefaultProfileChanged`)
			// and, under native RPC, by the stock `MainThreadTerminalService`;
			// a per-create announcement would re-send the same profile.
			SendCocoonNotification(
				&IPCProvider,
				"$acceptTerminalOpened",
				OpenedPayloadOf(
					ExtensionID,
					&Name,
					Some(-1),
					ExtHostTerminalID.as_deref(),
					&OptionsValue,
				),
			)
			.await;

			StartExtensionTerminal(&IPCProvider, ExtensionID).await;

			let CreateAppHandle = self.ApplicationHandle.clone();

			let CreateTermID = ExtensionID;

			let CreateName = Name.clone();

			let CreateExtHostID = ExtHostTerminalID.clone();

			Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
					tokio::time::sleep(std::time::Duration::from_millis(20))
						.await;

					let CreatePayload = json!({
						"extHostTerminalId": CreateExtHostID,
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
				},
			)
			.expect("Hosted::Execution spawn requires a Tokio runtime");

			dev_log!(
				"terminal",
				"[TerminalProvider] extension terminal created ID: {}, Name: '{}'",
				ExtensionID,
				Name
			);

			return Ok(json!({ "id": ExtensionID, "name": &Name, "pid": 0 }));
		}

		#[cfg(not(feature = "ReactorTerminalState"))]
		let TerminalIdentifier =
			self.ApplicationState.GetNextTerminalIdentifier();

		#[cfg(feature = "ReactorTerminalState")]
		let TerminalIdentifier =
			self.ApplicationState.GetNextTerminalIdentifier().await;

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
			Error_Common::ErrorCommon::ConfigurationLoad {
				Description: format!("Failed to create terminal state: {}", e),
			}
		})?;

		// `localPty:createProcess` marks its options with `waitForStart`:
		// the workbench only inserts the PTY into `_ptys` after the create RPC
		// resolves, so output emitted before `localPty:start` would be dropped
		// by `_ptys.get(id)?.handleData(...)`. Buffer it and replay on start.
		// Direct `terminal:create` / `localPty:spawn` callers do not send that
		// marker and keep the historical live-stream behaviour.
		TerminalState.PTYStarted = !M!(OptionsValue
			|> Key("waitForStart")
			|> Flagged
			|> Or(false));

		let PtySystem = NativePtySystem::default();

		let PtyPair = PtySystem
			.openpty(PtySize {
				cols: TerminalState.Columns,
				pixel_height: 0,
				pixel_width: 0,
				rows: TerminalState.Rows,
			})
			.map_err(|Error| {
				Error_Common::ErrorCommon::IPCError {
					Description: format!("Failed to open PTY: {}", Error),
				}
			})?;

		let mut Command = CommandBuilder::new(&TerminalState.ShellPath);

		// Apply shell integration injection (OSC 633 command tracking).
		// Computed before the environment merge so its environment entries are
		// one merge layer; no-op when the shell is unsupported or
		// LAND_SHELL_INTEGRATION=0 is set.
		//
		// The workbench's `localPty:createProcess` options carry
		// `shellIntegration.enabled`; `NormalizeCreateArguments` folds it into
		// `shellIntegrationEnabled`. Respect a disabled setting the same way
		// the stock pty host does (no script injection).
		let ShellIntegrationEnabled = OptionsValue
			.get("shellIntegrationEnabled")
			.and_then(Value::as_bool)
			.unwrap_or(true);

		// A launch that already carries a non-interactive command switch
		// (`-File`, `-Command`, `-c`, `/c`, ...) must not have the
		// integration's `-NoExit -Command . script` appended: PowerShell and
		// bash treat those trailing switches as script arguments (or the
		// later `-Command` overrides `-File`), so a task command would never
		// run. Skip injection for command-bearing launches; interactive
		// profiles keep OSC 633 integration.
		let ShellIntegration = if !ShellIntegrationEnabled
			|| HasCommandArguments(&TerminalState.ShellArguments)
		{
			None
		} else {
			super::super::super::super::Terminal::Computation::Compute::Fn(
				&self.ApplicationHandle,
				&TerminalState.ShellPath,
			)
		};

		let IntegrationEnvironment: Vec<(String, String)> =
			match &ShellIntegration {
				Some(Injection) => Injection.EnvironmentVariables.clone(),

				None => Vec::new(),
			};

		// Per-terminal shell-integration nonce. The injected scripts read
		// `VSCODE_NONCE` and include it on OSC 633 env sequences. The stock
		// renderer's `ShellIntegrationAddon` compares those sequences against
		// the nonce the workbench generated for its `TerminalProcessManager`
		// and passed in `localPty:createProcess` options
		// (`shellIntegration.nonce`, folded to `shellIntegrationNonce` by
		// `NormalizeCreateArguments`). Reuse that nonce when supplied so the
		// stock owner marks env/cwd/command reports trusted; generate one only
		// for launches that do not carry a workbench nonce (direct
		// `terminal:create` callers and the non-native fallback).
		let ProvidedNonce = OptionsValue
			.get("shellIntegrationNonce")
			.and_then(Value::as_str)
			.filter(|Text| !Text.is_empty())
			.map(str::to_string);

		let ShellIntegrationNonce = ProvidedNonce.unwrap_or_else(|| {
			format!(
				"{:016x}{:016x}",
				rand::random::<u64>(),
				rand::random::<u64>()
			)
		});

		TerminalState.ShellIntegrationNonce = ShellIntegrationNonce.clone();

		// One environment-merge owner: `Common::Terminal::Environment::Merge`
		// owns the inherited filter (`VSCODE_*`/`ELECTRON_*`), terminal
		// identity keys, extension collection application, Windows case-fold
		// normalization, `TERM`, shell-integration env, `VSCODE_NONCE` and
		// launch overrides, in that order.
		let Merged = Common::Terminal::Environment::Merge(
			Common::Terminal::Platform::Current(),
			Hosted::Environment::Read::Vars().into_iter(),
			|Environment| {
				super::super::super::super::TerminalEnvironmentCollection::Apply::ApplyToEnvironment::Fn(
					Environment,
				);
			},
			&IntegrationEnvironment,
			&ShellIntegrationNonce,
			TerminalState.EnvironmentVariables.as_ref(),
		);

		let MergedEnvironment = Merged.Environment;

		for Key in &Merged.Removed {
			Command.env_remove(Key.as_str());
		}

		match ShellIntegration {
			Some(Injection) => {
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
		// CommandBuilder doesn't have `envs(IntoIterator)`, so iterate in a
		// deterministic (sorted) order; names are already unique
		// case-insensitively on Windows via the Common merge owner.
		let mut EnvironmentNames: Vec<&str> =
			MergedEnvironment.keys().map(String::as_str).collect();

		EnvironmentNames.sort_unstable();

		for Key in EnvironmentNames {
			if let Some(Val) = MergedEnvironment.get(Key) {
				Command.env(Key, Val);
			}
		}

		match &TerminalState.CurrentWorkingDirectory {
			Some(CWD) => {
				Command.cwd(CWD);
			},

			None => {},
		}

		let mut ChildProcess =
			PtyPair.slave.spawn_command(Command).map_err(|Error| {
				Error_Common::ErrorCommon::IPCError {
					Description: format!(
						"Failed to spawn shell process: {}",
						Error
					),
				}
			})?;

		// Poll for the OS process identifier. On Windows with ConPTY the PID
		// is not immediately available after spawn; wait until it is reported.
		let mut CapturedPID: Option<u32> = None;

		for _ in 0..100 {
			if let Some(PID) = ChildProcess.process_id() {
				CapturedPID = Some(PID);

				break;
			}

			tokio::time::sleep(std::time::Duration::from_millis(1)).await;
		}

		TerminalState.OSProcessIdentifier = CapturedPID;

		// Keep a duplicated killer handle in state so `DisposeTerminal` can
		// terminate the shell while the exit-watcher task still owns (and is
		// blocked in `wait()` on) the original `Child`.
		TerminalState.ProcessKiller =
			Some(Arc::new(Mutex::new(ChildProcess.clone_killer())));

		let mut PTYWriter = PtyPair.master.take_writer().map_err(|Error| {
			Error_Common::ErrorCommon::FileSystemIO {
				Description: format!("Failed to take PTY writer: {}", Error),

				Path: "pty master".into(),
			}
		})?;

		let (InputTransmitter, mut InputReceiver) =
			TokioMPSC::channel::<String>(32);

		// Clone the sender before moving it into TerminalState so the PTY
		// output reader task can auto-reply to matching output chunks.
		let AutoReplySender = InputTransmitter.clone();

		TerminalState.PTYInputTransmitter = Some(InputTransmitter);

		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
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
			},
		)
		.expect("Hosted::Execution spawn requires a Tokio runtime");

		let mut PTYReader =
			PtyPair.master.try_clone_reader().map_err(|Error| {
				Error_Common::ErrorCommon::FileSystemIO {
					Description: format!(
						"Failed to clone PTY reader: {}",
						Error
					),

					Path: "pty master".into(),
				}
			})?;

		// Keep the master PTY alive past `CreateTerminal` so `ResizeTerminal`
		// can call `resize()` on it and so dropping it during `DisposeTerminal`
		// tears the shell down cleanly.

		TerminalState.PTYMaster = Some({
			let Eliminated: crate::ApplicationState::DTO::Surface::TerminalStateDTO::PTYMasterHandle::TerminalStateDTOPTYMasterHandle = Arc::new(Mutex::new(PtyPair.master));

			Eliminated
		});

		// Register the state before announcing the open so an immediate
		// `$sendText` from the ext host resolves the input channel.
		#[cfg(not(feature = "ReactorTerminalState"))]
		let _ =
			self.ApplicationState.Feature.Terminals.with_active_mut(|Map| {
				Map.insert(
					TerminalIdentifier,
					Arc::new(Mutex::new(TerminalState.clone())),
				)
			});

		#[cfg(feature = "ReactorTerminalState")]
		self.ApplicationState
			.Feature
			.Terminals
			.AddOrUpdate(TerminalIdentifier, TerminalState.clone())
			.await;

		// `ReactorTerminal`: seed the replay shard's started flag from the
		// initial terminal state before the PTY reader task is spawned. The
		// shard owns the append/start handoff from here on.
		#[cfg(feature = "ReactorTerminal")]
		crate::Environment::Runtime::TerminalProvider::Output::ReplayRouter::Register(
			TerminalIdentifier,

			TerminalState.PTYStarted,
		)
		.await;

		if let Some(ExtHostID) = ExtHostTerminalID.as_deref() {
			RememberExtHostTerminal(ExtHostID, TerminalIdentifier);
		}

		SendEnvironmentVariableCollections(&IPCProvider).await;

		// `$acceptDefaultProfile` is owned by the init/config-change
		// announcements
		// (`SendDefaultProfileAtInit`/`SendDefaultProfileChanged`) and, under
		// native RPC, by the stock `MainThreadTerminalService`; a per-create
		// announcement would re-send the same profile.
		SendCocoonNotification(
			&IPCProvider,
			"$acceptTerminalOpened",
			OpenedPayloadOf(
				TerminalIdentifier,
				&Name,
				TerminalState.OSProcessIdentifier.map(|PID| i64::from(PID)),
				ExtHostTerminalID.as_deref(),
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

		Hosted::Execution::Spawn::Blocking(
			Hosted::Execution::Lane::ExecutionLane::Background,
			move || {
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
			},
		)
		.await;

		Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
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
						// Default mode: buffer the bytes and read whether the
						// workbench has announced `localPty:start` under the
						// same state lock, so a chunk cannot be both replayed
						// by `Local_PTY_Start` and emitted live.
						#[cfg(all(
							not(feature = "ReactorTerminal"),
							not(feature = "ReactorTerminalState")
						))]
						let ShouldEmit = TerminalsForOutput
							.with_active(|Map| {
								Map.read(&TermIDForOutput, |_, Entry| {
									let mut Guard = Entry.lock();

									AppendTerminalOutput(
										TermIDForOutput,

										&Chunk,
									);

									if Guard.PTYStarted { true } else { Guard.PendingOutput.extend_from_slice(&Chunk); if Guard.PendingOutput.len() > crate::Environment::Runtime::TerminalProvider::Output::MaxBufferedBytes::Const { let DropCount = Guard.PendingOutput.len() - crate::Environment::Runtime::TerminalProvider::Output::MaxBufferedBytes::Const; Guard.PendingOutput.drain(..DropCount); } false }
								})
							})
							.unwrap_or(true);

						// `ReactorTerminalState` without `ReactorTerminal`: the
						// registry actor owns the started bit and pending
						// buffer. `AppendOutput` returns `None` for an absent
						// terminal (emit live, matching `unwrap_or(true)`),
						// `Some(false)` when the chunk was buffered, and
						// `Some(true)` when the terminal was already started.
						#[cfg(all(
							not(feature = "ReactorTerminal"),
							feature = "ReactorTerminalState"
						))]
						let ShouldEmit = match TerminalsForOutput
							.AppendOutput(TermIDForOutput, &Chunk)
							.await
						{
							Some(Started) => {
								AppendTerminalOutput(TermIDForOutput, &Chunk);

								Started
							},

							None => true,
						};

						// `ReactorTerminal`: the replay shard owns the handoff.
						// `Append` stores the chunk and returns the shard's
						// started bit in the same command; `true` emits live,
						// `false` leaves the chunk for `Start` to replay. No
						// state lock is held across the await.
						#[cfg(feature = "ReactorTerminal")]
						let ShouldEmit =
							AppendTerminalOutput(TermIDForOutput, &Chunk).await;

						#[cfg(not(feature = "ReactorTerminalFanout"))]
						let DataString =
							String::from_utf8_lossy(&Chunk).to_string();

						// `ReactorTerminalFanout`: keep the lossy conversion as
						// a `Cow` so valid UTF-8 borrows the chunk directly and
						// invalid UTF-8 keeps the same replacement characters;
						// only the extension-host payload needs an owned copy.
						#[cfg(feature = "ReactorTerminalFanout")]
						let DataString = String::from_utf8_lossy(&Chunk);

						// Auto-reply: scan the output chunk for any registered
						// match strings and write the answer back
						// synchronously. The check is
						// intentionally cheap (snapshot + linear
						// scan): auto-reply lists are tiny (<10 entries) and
						// the hot path is the empty-list case (one
						// `is_empty()` check, ~10 ns on an M-series core).
						TerminalsForOutput.ReadAutoReplies(|Rules| {
							if !Rules.is_empty() {
								let Matching:Vec<&crate::ApplicationState::State::FeatureState::Surface::Terminals::AutoReplyRule::TerminalsAutoReplyRule> = Rules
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
						//
						// `ReactorTerminalFanout`: emit to Sky first, with a
						// borrowed payload, so renderer latency is independent
						// of extension-host transport and no intermediate
						// `serde_json::Value` is built for the webview. The
						// Cocoon notification is still awaited right after the
						// emit; its `Value` owns the only string copy. The
						// default (feature-off) branch keeps the original
						// Cocoon-first order unchanged.
						#[cfg(feature = "ReactorTerminalFanout")]
						{
							// Do not emit to Sky until `localPty:start` has
							// replayed the buffered output: before that the
							// workbench has no `_ptys` entry and silently drops
							// every chunk.
							if ShouldEmit {
								match AppHandleForOutput.emit(
									SkyEvent::Enum::TerminalData.AsStr(),
									TerminalDataEvent::ImplTerminalProviderTerminalDataEvent {
										data:DataString.as_ref(),
										id:TermIDForOutput,
									},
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

							if !IsStockTerminalOwner() {
								let Payload = TerminalProcessDataPayload(
									TermIDForOutput,
									DataString,
								);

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
							}
						}

						#[cfg(not(feature = "ReactorTerminalFanout"))]
						{
							let Payload =
								json!([TermIDForOutput, DataString.clone()]);

							if !IsStockTerminalOwner() {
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
							}

							// Do not emit to Sky until `localPty:start` has
							// replayed the buffered output: before that the
							// workbench has no `_ptys` entry and silently drops
							// every chunk.
							if ShouldEmit {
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
				}
			}
		}).expect("Hosted::Execution spawn requires a Tokio runtime");

		let TermIDForExit = TerminalIdentifier;

		let ExitExtHostID = ExtHostTerminalID.clone();

		// Capture the PID before `ChildProcess` is moved into the
		// exit-watcher task so the exit log line can correlate with the
		// spawn log (`[TerminalProvider] localPty:spawn OK id=N pid=M`). Also
		// surface the actual exit status code - it was previously discarded,
		// which meant the log could only say "has exited" without
		// distinguishing a clean `exit 0`, `echo hi; exit` flow from a crash.
		let PIDForExit = ChildProcess.process_id();

		let EnvironmentClone = self.clone();

		Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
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

			if !IsStockTerminalOwner() {
				match {
					let Eliminated:Arc<dyn IPC::Provider::IPCProviderTrait> =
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
			}

			// Clean up the terminal from the state. The guard is scoped so
			// it is released before the awaits below: a `parking_lot`
			// guard is not `Send`, and holding one across an await makes
			// the whole spawned future non-`Send`.
			#[cfg(not(feature = "ReactorTerminalState"))]
			EnvironmentClone
				.ApplicationState
				.Feature
				.Terminals
				.with_active_mut(|Map| {
					Map.remove(&TermIDForExit);
				});

			#[cfg(feature = "ReactorTerminalState")]
			let _ = EnvironmentClone
				.ApplicationState
				.Feature
				.Terminals
				.Remove(TermIDForExit)
				.await;

			ForgetExtHostTerminal(ExitExtHostID.as_deref());

			// Drop the recent-output replay buffer; nothing left to replay
			// after the shell has exited.
			#[cfg(not(feature = "ReactorTerminal"))]
			RemoveTerminalOutputBuffer(TermIDForExit);

			#[cfg(feature = "ReactorTerminal")]
			ForgetTerminalOutputBuffer(TermIDForExit).await;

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
			//
			// `$acceptTerminalClosed` is a bare manifest Notification (no
			// `<protocol>$` prefix and no reply). With `ReactorProviders` and
			// `ReactorBestEffort` compiled it is submitted verbatim to the
			// bounded best-effort notification proactor and a non-accepted
			// outcome is logged through `Notify_Detail`; otherwise it stays on
			// the direct `SendNotification` route and a transport failure is
			// logged instead of silently discarded. The wire name and the
			// `{ "id": <u64> }` payload are unchanged in both branches.
			if !IsStockTerminalOwner() {
				let ClosedPayload = serde_json::json!({ "id": TermIDForExit });

				#[cfg(all(
					feature = "ReactorProviders",
					feature = "ReactorBestEffort"
				))]
				{
					if let Some(Detail) =
						crate::Environment::Language::ReactorProviders::Protocols::Notify_Detail(
							&crate::Environment::Language::ReactorProviders::Protocols::Notify_Best_Effort(
							"$acceptTerminalClosed",
							ClosedPayload,
						),
						)
					{
						dev_log!(
							"terminal",
							"warn: [TerminalProvider] $acceptTerminalClosed notify \
							 not accepted for ID {}: {}",
							TermIDForExit,
							Detail
						);
					}
				}

				#[cfg(not(all(
					feature = "ReactorProviders",
					feature = "ReactorBestEffort"
				)))]
				{
					M!(Vine::Client::Dispatch::SendNotification::Fn(
						"cocoon-main".to_string(),
						"$acceptTerminalClosed".to_string(),
						ClosedPayload,
					)
					.await |> Best_Effort(|Error| dev_log!(
						"terminal",
						"warn: [TerminalProvider] $acceptTerminalClosed notify \
						 failed for ID {}: {:?}",
						TermIDForExit,
						Error
					)));
				}
			}
		}).expect("Hosted::Execution spawn requires a Tokio runtime");

		// Let Sky render the new terminal panel without waiting for Cocoon
		// to round-trip a notification. The `sky://` event channel is already
		// how ShowTerminal / HideTerminal talk to the UI.
		//
		// RACE FIX: emit on a deferred tokio task (~20 ms) instead of
		// synchronously. The workbench's `LocalTerminalBackend.createProcess`
		// flow is:
		//   1. await this._proxy.createProcess(...)   // RPC IN-FLIGHT
		//   2. const pty = new LocalPTY(id, ...)        // POST-await
		//   3. this._ptys.set(id, pty)                // POST-await
		// The patched `_connectToDirectProxy` listener for
		// `_localPTYService.onProcessReady` does
		// `this._ptys.get(e.id)?.handleReady(e.event)`. If we emit
		// synchronously while CreateTerminal is still inside step (1),
		// the Tauri event fires before step (3) - `_ptys.get(id)` returns
		// `undefined`, `handleReady` is skipped, `BasePTY._onProcessReady`
		// never fires, `processManager._onProcessReady` never fires,
		// `ptyProcessReady` never resolves - and every `processManager.
		// write(data)` call (which `terminalInstance._handleOnData`
		// `await`s) hangs forever. The user sees the panel render but
		// every keystroke is silently dropped because `LocalPTY.input`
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

		let CreateExtHostID = ExtHostTerminalID.clone();

		let CreateNonce = ShellIntegrationNonce.clone();

		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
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

				if let Some(ExtHostID) = &CreateExtHostID {
					if let Value::Object(Map) = &mut CreatePayload {
						Map.insert(
							"extHostTerminalId".to_string(),
							json!(ExtHostID),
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
			},
		)
		.expect("Hosted::Execution spawn requires a Tokio runtime");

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

		TerminalID: u64,

		Text: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		dev_log!(
			"terminal",
			"[TerminalProvider] Sending text to terminal ID: {}",
			TerminalID
		);

		if IsExtensionTerminal(TerminalID) {
			SendCocoonNotification(
				&{
					let Eliminated: Arc<dyn IPC::Provider::IPCProviderTrait> =
						self.Require();

					Eliminated
				},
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
			.ReadTerminal(TerminalID, |Terminal| {
				Terminal.PTYInputTransmitter.clone()
			})
			.flatten()
		{
			Some(Sender) => {
				Sender.send(Text).await.map_err(|Error| {
					Error_Common::ErrorCommon::IPCError {
						Description: Error.to_string(),
					}
				})
			},

			None => {
				Err(Error_Common::ErrorCommon::IPCError {
					Description: format!(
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

		TerminalID: u64,
	) -> Result<(), Error_Common::ErrorCommon> {
		dev_log!(
			"terminal",
			"[TerminalProvider] Disposing terminal ID: {}",
			TerminalID
		);

		if RemoveExtensionTerminal(TerminalID) {
			let IPCProvider: Arc<dyn IPC::Provider::IPCProviderTrait> =
				self.Require();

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

		#[cfg(not(feature = "ReactorTerminalState"))]
		let TerminalArc = self
			.ApplicationState
			.Feature
			.Terminals
			.with_active_mut(|Map| Map.remove(&TerminalID));

		#[cfg(feature = "ReactorTerminalState")]
		let TerminalArc =
			self.ApplicationState.Feature.Terminals.Remove(TerminalID).await;

		match TerminalArc {
			Some(TerminalArc) => {
				#[cfg(not(feature = "ReactorTerminalState"))]
				let (ProcessKiller, ProcessID) = {
					let Guard = TerminalArc.lock();

					(Guard.ProcessKiller.clone(), Guard.OSProcessIdentifier)
				};

				#[cfg(feature = "ReactorTerminalState")]
				let (ProcessKiller, ProcessID) = (
					TerminalArc.ProcessKiller.clone(),
					TerminalArc.OSProcessIdentifier,
				);

				// On Windows dropping the ConPTY master does not reliably
				// terminate the shell process; terminate the process tree
				// through the shared Hosted::Platform::Process owner (no
				// taskkill child, no console window), then use portable-pty's
				// killer handle as the fallback for every platform.
				#[cfg(target_os = "windows")]
				if let Some(PID) = ProcessID {
					let Grace =
						Hosted::Process::Specification::New("").KillGrace;

					let _ =
						Hosted::Platform::Process::Native::Terminate_Tree::Fn(
							PID, Grace,
						);
				}

				if let Some(Killer) = ProcessKiller {
					let _ = Killer.lock().kill();
				}

				// Dropping the PTY master's writer and reader handles closes
				// the pty after the shell has been terminated.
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

		TerminalID: u64,

		PreserveFocus: bool,
	) -> Result<(), Error_Common::ErrorCommon> {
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
				Error_Common::ErrorCommon::UserInterfaceInteraction {
					Reason: Error.to_string(),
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

		TerminalID: u64,
	) -> Result<(), Error_Common::ErrorCommon> {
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
			Error_Common::ErrorCommon::UserInterfaceInteraction {
				Reason: Error.to_string(),
			}
		})
	}

	/// Returns the OS process id of the terminal's shell, or `None` when the
	/// terminal is unknown or has no recorded pid.
	async fn GetTerminalProcessID(
		&self,

		TerminalID: u64,
	) -> Result<Option<u32>, Error_Common::ErrorCommon> {
		Ok(self
			.ApplicationState
			.Feature
			.Terminals
			.ReadTerminal(TerminalID, |Terminal| Terminal.OSProcessIdentifier)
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

		TerminalID: u64,

		Columns: u16,

		Rows: u16,
	) -> Result<(), Error_Common::ErrorCommon> {
		if Columns == 0 || Rows == 0 {
			return Err(Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "Columns/Rows".to_string(),
				Reason: format!(
					"Columns and Rows must be ≥ 1 (got {}×{})",
					Columns, Rows
				),
			});
		}

		if IsExtensionTerminal(TerminalID) {
			let IPCProvider: Arc<dyn IPC::Provider::IPCProviderTrait> =
				self.Require();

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
			.ReadTerminal(TerminalID, |Terminal| Terminal.PTYMaster.clone())
			.flatten();

		let Master = MasterOption.ok_or_else(|| {
			Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"Terminal with ID {} not found or has no PTY master \
					 handle.",
					TerminalID
				),
			}
		})?;

		let Size = PtySize {
			cols: Columns,
			pixel_height: 0,
			pixel_width: 0,
			rows: Rows,
		};

		// Method resolution walks through MutexGuard → Box → dyn MasterPty,
		// so `Guard.resize(...)` dispatches straight to the trait impl. Keep
		// the call inside `spawn_blocking` even though portable-pty's resize
		// is nominally fast - SIGWINCH delivery can stall briefly when the
		// child shell is ptrace-frozen or mid-syscall.
		Hosted::Execution::Spawn::Blocking(
			Hosted::Execution::Lane::ExecutionLane::Background,
			move || {
				Master.lock().resize(Size).map_err(|Error| Error.to_string())
			},
		)
		.await
		.await
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
				Description: format!("resize join error: {}", Error),
			}
		})?
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
				Description: format!("PTY resize failed: {}", Error),
			}
		})?;

		dev_log!(
			"terminal",
			"[TerminalProvider] Resized terminal ID {} to {}×{}",
			TerminalID,
			Columns,
			Rows
		);

		// Keep the last dimensions on the terminal state so reattach replay
		// and cross-session revival restore output at the live size.
		if let Some(mut Updated) = self
			.ApplicationState
			.Feature
			.Terminals
			.ReadTerminal(TerminalID, Clone::clone)
		{
			Updated.Columns = Columns;

			Updated.Rows = Rows;

			#[cfg(not(feature = "ReactorTerminalState"))]
			self.ApplicationState
				.Feature
				.Terminals
				.AddOrUpdate(TerminalID, Updated);

			#[cfg(feature = "ReactorTerminalState")]
			self.ApplicationState
				.Feature
				.Terminals
				.AddOrUpdate(TerminalID, Updated)
				.await;
		}

		Ok(())
	}

	/// Registers a terminal profile provider under `ProviderHandle` in the
	/// shared provider registry (`ProviderType::TerminalProfile`).
	async fn RegisterTerminalProfileProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		RequireProviderHandle(ProviderHandle)?;

		let Registration = ProviderRegistrationDTO {
			ExtensionIdentifier: json!({}),

			Handle: ProviderHandle,

			Options: None,

			ProviderType: ProviderType::DTOProviderType::TerminalProfile,

			Selector: json!({ "handle": ProviderHandle }),

			SideCarIdentifier,
		};

		#[cfg(not(feature = "ReactorExtensionState"))]
		self.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(ProviderHandle, Registration);

		#[cfg(feature = "ReactorExtensionState")]
		self.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(ProviderHandle, Registration)
			.await;

		Ok(())
	}

	/// Registers a terminal link provider under `ProviderHandle` in the
	/// shared provider registry (`ProviderType::TerminalLink`).
	async fn RegisterTerminalLinkProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		RequireProviderHandle(ProviderHandle)?;

		let Registration = ProviderRegistrationDTO {
			ExtensionIdentifier: json!({}),

			Handle: ProviderHandle,

			Options: None,

			ProviderType: ProviderType::DTOProviderType::TerminalLink,

			Selector: json!({ "handle": ProviderHandle }),

			SideCarIdentifier,
		};

		#[cfg(not(feature = "ReactorExtensionState"))]
		self.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(ProviderHandle, Registration);

		#[cfg(feature = "ReactorExtensionState")]
		self.ApplicationState
			.Extension
			.ProviderRegistration
			.RegisterProvider(ProviderHandle, Registration)
			.await;

		Ok(())
	}

	/// Registers a terminal quick-fix provider in the service registry.
	async fn RegisterTerminalQuickFixProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		RequireProviderHandle(ProviderHandle)?;
		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.TerminalQuickFixProviders,
			Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}

	/// Registers a terminal completion provider in the service registry.
	async fn RegisterTerminalCompletionProvider(
		&self,

		ProviderHandle: u32,

		SideCarIdentifier: String,
	) -> Result<(), Error_Common::ErrorCommon> {
		RequireProviderHandle(ProviderHandle)?;
		crate::MainThreadWrite!(
			self.ApplicationState
				.Feature
				.MainThread
				.Services
				.TerminalCompletionProviders,
			Insert(
				ProviderHandle.to_string(),
				json!({
					"handle": ProviderHandle,
					"sidecar": SideCarIdentifier,
				}),
			)
		);

		Ok(())
	}
}

/// Whether shell arguments already select a one-shot command (so appending
/// shell-integration switches such as PowerShell's `-NoExit -Command ...` or
/// bash's `--init-file` would corrupt the command line).
fn HasCommandArguments(Arguments: &[String]) -> bool {
	Arguments.iter().any(|Argument| {
		let Lower = Argument.to_ascii_lowercase();

		matches!(
			Lower.as_str(),
			"-file"
				| "-command"
				| "-encodedcommand"
				| "-c"
				| "-e"
				| "/c"
				| "/k"
				| "--command"
				| "-cmd"
		) || Lower.starts_with("-command:")
			|| Lower.starts_with("-file:")
	})
}

/// Splits a Windows-style command line string into argv tokens, honouring
/// single/double quotes and backslash escapes. Used when a launch config's
/// `args` is a string instead of an array.
fn SplitShellCommandLine(Text: &str) -> Vec<String> {
	let mut Args = Vec::new();

	let mut Current = String::new();

	let mut Quote: Option<char> = None;

	let mut HasToken = false;

	let mut Characters = Text.chars().peekable();

	while let Some(Character) = Characters.next() {
		if Character == '\\' {
			match Characters.peek().copied() {
				Some('"') | Some('\\') => {
					if let Some(Next) = Characters.next() {
						Current.push(Next);
					}

					HasToken = true;
				},

				_ => {
					Current.push('\\');

					HasToken = true;
				},
			}

			continue;
		}

		if Character == '"' || Character == '\'' {
			match Quote {
				Some(Open) if Open == Character => {
					Quote = None;

					HasToken = true;
				},

				None => {
					Quote = Some(Character);

					HasToken = true;
				},

				_ => {
					Current.push(Character);

					HasToken = true;
				},
			}

			continue;
		}

		if Character.is_whitespace() && Quote.is_none() {
			if HasToken || !Current.is_empty() {
				Args.push(std::mem::take(&mut Current));

				HasToken = false;
			}

			continue;
		}

		Current.push(Character);

		HasToken = true;
	}

	if HasToken || !Current.is_empty() {
		Args.push(Current);
	}

	Args
}

/// TerminalDataEvent: borrowed `sky://terminal/data` payload for the Reactor
/// fan-out path.
#[cfg(feature = "ReactorTerminalFanout")]
mod TerminalDataEvent;

/// Builds Cocoon's `$acceptTerminalProcessData` parameters (`[id, data]`).
///
/// `IPC::Provider::Trait::SendNotificationToSideCar` requires an owned
/// `serde_json::Value`, so this is the single owned copy of the chunk: the
/// `Cow` moves its buffer when it is already owned (lossy UTF-8) and allocates
/// once when it borrowed the chunk (valid UTF-8).
#[cfg(feature = "ReactorTerminalFanout")]
fn TerminalProcessDataPayload(
	ID: u64,
	Data: std::borrow::Cow<'_, str>,
) -> Value {
	Value::Array(vec![Value::from(ID), Value::String(Data.into_owned())])
}
/// Whether the stock renderer's `MainThreadTerminalService` owns terminal
/// lifecycle and shell-integration notifications.
///
/// The runtime gate input is `NativeExtensionHostRPC::IsActive()` (set by the
/// existing `cocoon:extensionHostMessage` relay when Wind installed the
/// native extension-host port); the generated `SurfaceDescriptor` owner gate
/// (`Admit_Owner`) confirms the stock `MainThreadTerminalService` row is the
/// admitted owner. Mountain's direct Cocoon sends are fallback-only and
/// suppressed while the stock renderer owns the flow, so the ext host receives
/// exactly one `$acceptTerminalOpened`/`$acceptTerminalClosed` sender and the
/// workbench instance id is never overwritten by Mountain's PTY id.
fn IsStockTerminalOwner() -> bool {
	crate::IPC::WindServiceHandlers::ExtensionManagement::Cocoon::NativeExtensionHostRPC::IsActive()
		&& crate::Generated_Transport_SurfaceDescriptor::Admit_Owner(
			"MainThreadProtocol:MainThreadTerminalServiceShape.$createTerminal",
			"StockRenderer",
		)
		.is_ok()
}
use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::IPCProviderTrait as _, SkyEvent},
	LanguageFeature::DTO::ProviderType,
	Services::Surface::{
		Terminal,
		Terminal::Provider::TerminalProviderTrait as _,
	},
};
use async_trait::async_trait;
use parking_lot::Mutex;
use portable_pty::{
	Child,
	ChildKiller,
	CommandBuilder,
	MasterPty,
	NativePtySystem,
	PtySize,
	PtySystem,
};
use serde_json::{Value, json};
use tauri::Emitter;
use tokio::sync::mpsc as TokioMPSC;

use super::super::{
	super::super::{MountainEnvironment::MountainEnvironment, Utility},
	Extensions::{
		ExtensionTerminal::ExtensionsExtensionTerminal as ExtensionTerminal,
		ExtensionTerminalMap::Fn as ExtensionTerminalMap,
		ForgetExtHostTerminal::Fn as ForgetExtHostTerminal,
		HostIDForExtHostTerminal::Fn as HostIDForExtHostTerminal,
		IsExtensionTerminal::Fn as IsExtensionTerminal,
		RememberExtHostTerminal::Fn as RememberExtHostTerminal,
		RemoveExtensionTerminal::Fn as RemoveExtensionTerminal,
	},
	Output::{AppendTerminalOutput::Fn as AppendTerminalOutput, Fn::Fn},
	Profiles::{
		Default::{
			OpenedPayloadOf::Fn as OpenedPayloadOf,
			SendCocoonNotification::Fn as SendCocoonNotification,
		},
		Launch::{
			RequireProviderHandle::Fn as RequireProviderHandle,
			SendEnvironmentVariableCollections::Fn as SendEnvironmentVariableCollections,
			StartExtensionTerminal::Fn as StartExtensionTerminal,
		},
	},
};
#[cfg(feature = "ReactorTerminal")]
use super::super::Output::ForgetTerminalOutputBuffer::Fn as ForgetTerminalOutputBuffer;
#[cfg(not(feature = "ReactorTerminal"))]
use super::super::Output::RemoveTerminalOutputBuffer::Fn as RemoveTerminalOutputBuffer;
use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};

#[cfg(all(test, feature = "ReactorTerminalFanout"))]
mod TerminalFanoutPayloadTests {
	use serde_json::json;

	use super::{TerminalDataEvent, TerminalProcessDataPayload};

	#[test]
	fn FanoutPayloadShapesAreUnchanged() {
		// Invalid UTF-8 goes through the same lossy replacement as before.
		let Chunk = [b'a', 0xFF, b'b'];

		let DataString = String::from_utf8_lossy(&Chunk);

		assert_eq!(DataString, "a\u{fffd}b");

		assert_eq!(
			serde_json::to_value(
				TerminalDataEvent::ImplTerminalProviderTerminalDataEvent {
					data: DataString.as_ref(),
					id: 7
				}
			)
			.unwrap(),
			json!({ "data": "a\u{fffd}b", "id": 7 })
		);

		assert_eq!(
			TerminalProcessDataPayload(7, DataString),
			json!([7, "a\u{fffd}b"])
		);
	}

	#[test]
	fn ValidUTF8BorrowsTheChunk() {
		let DataString = String::from_utf8_lossy(b"hello");

		assert!(matches!(DataString, std::borrow::Cow::Borrowed(_)));

		assert_eq!(
			serde_json::to_value(
				TerminalDataEvent::ImplTerminalProviderTerminalDataEvent {
					data: DataString.as_ref(),
					id: 42
				}
			)
			.unwrap(),
			json!({ "data": "hello", "id": 42 })
		);

		assert_eq!(
			TerminalProcessDataPayload(42, DataString),
			json!([42, "hello"])
		);
	}
}

#[cfg(test)]
mod EnvironmentMergeTests {
	use Common::Terminal::Environment::{
		Remove as RemoveEnvironmentVariable,
		Set as SetEnvironmentVariable,
	};

	#[test]
	fn SetEnvironmentVariableCollapsesCaseVariantsOnWindows() {
		let mut Environment = bbtree::unsync::BBTreeMap::new();

		SetEnvironmentVariable(
			Common::Terminal::Platform::Current(),
			&mut Environment,
			"Path",
			"full",
		);

		SetEnvironmentVariable(
			Common::Terminal::Platform::Current(),
			&mut Environment,
			"PATH",
			"reduced",
		);

		if Hosted::Platform::Is_Windows::Const {
			assert_eq!(Environment.len(), 1);

			assert_eq!(
				Environment.get("PATH").map(String::as_str),
				Some("reduced")
			);

			assert_eq!(Environment.get("Path"), None);
		} else {
			assert_eq!(Environment.len(), 2);
		}
	}

	#[test]
	fn RemoveEnvironmentVariableMatchesEveryCaseVariantOnWindows() {
		let mut Environment = bbtree::unsync::BBTreeMap::new();

		Environment.insert("Path".to_string(), "full".to_string());

		Environment.insert("PATH".to_string(), "reduced".to_string());

		RemoveEnvironmentVariable(
			Common::Terminal::Platform::Current(),
			&mut Environment,
			"path",
		);

		if Hosted::Platform::Is_Windows::Const {
			assert!(Environment.is_empty());
		} else {
			assert_eq!(Environment.len(), 2);
		}
	}
}
