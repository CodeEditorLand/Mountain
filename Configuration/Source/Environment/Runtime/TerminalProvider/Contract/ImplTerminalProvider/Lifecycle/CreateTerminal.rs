//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Lifecycle::CreateTerminal: creates a new terminal instance, spawns a PTY, and manages its I/O

/// Creates a new terminal instance, spawns a PTY, and manages its I/O.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	OptionsValue: Value,
) -> Result<Value, Error_Common::ErrorCommon> {
	let (DefaultProfile, _) =
		crate::Environment::MountainEnvironment::EnvironmentProvider::Identity::ResolveTerminalProfiles::Fn(
			Environment,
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

			Some(Value::String(Text)) => SplitShellCommandLine::Fn(Text),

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
		Environment.Require();

	// A `localPty:createProcess` follow-up for a terminal the ext host
	// already created carries the same `extHostTerminalId`; reuse the host
	// id instead of spawning a second PTY or emitting a second open.
	if let Some(ExtHostID) = ExtHostTerminalID.as_deref() {
		if let Some(ExistingID) = HostIDForExtHostTerminal(ExtHostID) {
			let ExistingPID = Environment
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
		let ExtensionID = Environment.ApplicationState.GetNextTerminalIdentifier();

		#[cfg(feature = "ReactorTerminalState")]
		let ExtensionID =
			Environment.ApplicationState.GetNextTerminalIdentifier().await;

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

		let CreateAppHandle = Environment.ApplicationHandle.clone();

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
		Environment.ApplicationState.GetNextTerminalIdentifier();

	#[cfg(feature = "ReactorTerminalState")]
	let TerminalIdentifier =
		Environment.ApplicationState.GetNextTerminalIdentifier().await;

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
		|| HasCommandArguments::Fn(&TerminalState.ShellArguments)
	{
		None
	} else {
		crate::Environment::Terminal::Computation::Compute::Fn(
			&Environment.ApplicationHandle,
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
			crate::Environment::TerminalEnvironmentCollection::Apply::ApplyToEnvironment::Fn(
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
		Environment.ApplicationState.Feature.Terminals.with_active_mut(|Map| {
			Map.insert(
				TerminalIdentifier,
				Arc::new(Mutex::new(TerminalState.clone())),
			)
		});

	#[cfg(feature = "ReactorTerminalState")]
	Environment.ApplicationState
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

	let AppHandleForOutput = Environment.ApplicationHandle.clone();

	// Clone the shared handle so the reader task can consult
	// auto-reply rules without holding any locks across await points.
	let TerminalsForOutput =
		Environment.ApplicationState.Feature.Terminals.clone();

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

						if !IsStockTerminalOwner::Fn() {
							let Payload = TerminalProcessDataPayload::Fn(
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

						if !IsStockTerminalOwner::Fn() {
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

	let EnvironmentClone = Environment.clone();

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

		if !IsStockTerminalOwner::Fn() {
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
		if !IsStockTerminalOwner::Fn() {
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
	let CreateAppHandle = Environment.ApplicationHandle.clone();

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

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::IPCProviderTrait as _, SkyEvent},
};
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

use crate::ApplicationState::DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO;
use crate::Environment::MountainEnvironment::MountainEnvironment;
use crate::Environment::Runtime::TerminalProvider::Extensions::{
	ExtensionTerminal::ExtensionsExtensionTerminal as ExtensionTerminal,
	ExtensionTerminalMap::Fn as ExtensionTerminalMap,
	ForgetExtHostTerminal::Fn as ForgetExtHostTerminal,
	HostIDForExtHostTerminal::Fn as HostIDForExtHostTerminal,
	RememberExtHostTerminal::Fn as RememberExtHostTerminal,
};
use crate::Environment::Runtime::TerminalProvider::Output::AppendTerminalOutput::Fn as AppendTerminalOutput;
#[cfg(feature = "ReactorTerminal")]
use crate::Environment::Runtime::TerminalProvider::Output::ForgetTerminalOutputBuffer::Fn as ForgetTerminalOutputBuffer;
#[cfg(not(feature = "ReactorTerminal"))]
use crate::Environment::Runtime::TerminalProvider::Output::RemoveTerminalOutputBuffer::Fn as RemoveTerminalOutputBuffer;
use crate::Environment::Runtime::TerminalProvider::Profiles::{
	Default::{
		OpenedPayloadOf::Fn as OpenedPayloadOf,
		SendCocoonNotification::Fn as SendCocoonNotification,
	},
	Launch::{
		SendEnvironmentVariableCollections::Fn as SendEnvironmentVariableCollections,
		StartExtensionTerminal::Fn as StartExtensionTerminal,
	},
};
use crate::IPC::SkyEmit::LogSkyEmit;
use crate::dev_log;

use super::super::CommandLine::{HasCommandArguments, SplitShellCommandLine};
use super::super::IsStockTerminalOwner;
#[cfg(feature = "ReactorTerminalFanout")]
use super::super::TerminalDataEvent;
#[cfg(feature = "ReactorTerminalFanout")]
use super::super::TerminalProcessDataPayload;
