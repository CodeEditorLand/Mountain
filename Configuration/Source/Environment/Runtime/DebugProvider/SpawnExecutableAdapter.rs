//! # LibraryMountain::Environment::Runtime::DebugProvider::SpawnExecutableAdapter: spawn
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <Descriptor>, <SessionID>, <TargetSideCar>) ->
//!   Result<(UnboundedSender<Vec<u8>>, Option<u32>), Error_Common::Enum>`:
//!   spawns an `executable` adapter (command, args, optional cwd/env), wires
//!   stdin through an mpsc writer, reads DAP frames from stdout emitting
//!   `sky://debug/dap-message` and, for DAP `output` events, also
//!   `sky://debug/consoleAppend` with `{sessionId, category, output}`, routes
//!   each parsed message through `ObserveDAPMessage` (stack item, console
//!   buffer, custom-event fan-out), drains stderr into the dev log, and returns
//!   `(sender, pid)`.
//! - Refuses a missing `command` (mechanism: `Result` returning
//!   `InvalidArgument`), spawn failures and missing stdio pipes (mechanism:
//!   `Result` returning `IPCError`).
//!
//! ## Limits
//!
//! - Write, flush and read errors only log and end the corresponding task; when
//!   the stdout reader ends (adapter exit), the session is unregistered,
//!   `sky://debug/sessionEnd` is emitted and the owning sidecar receives
//!   `$acceptDebugSessionTerminated` (`HandleAdapterExit`).
//! - Malformed JSON bodies are emitted as `null`.
//! - Does not wait on or reap the child process.

/// Spawns an executable debug adapter and returns its stdin sender and pid.
///
/// # Errors
///
/// Returns `InvalidArgument` when `Descriptor` has no string `command`, and
/// `IPCError` when the spawn fails or stdio pipes are missing.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	Descriptor: &Value,

	SessionID: &str,

	TargetSideCar: &str,
) -> Result<
	(tokio::sync::mpsc::UnboundedSender<Vec<u8>>, Option<u32>),
	Error_Common::ErrorCommon,
> {
	let Command = M!(Descriptor |> Key("command") |> Texted)
		.ok_or_else(|| {
			Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "Descriptor.command".into(),
				Reason: "executable adapter descriptor missing 'command'"
					.into(),
			}
		})?
		.to_string();

	let Args: Vec<String> = M!(Descriptor
		|> Key("args")
		|> Listed
		|> Map(|A| {
			A.iter().filter_map(|V| V.as_str().map(str::to_string)).collect()
		})
		|> Default);

	let OptionsValue = M!(Descriptor |> Key("options") |> Clone |> Null);

	let CWD = M!(OptionsValue |> Key("cwd") |> Texted |> Map(str::to_string));

	let EnvironmentOverrides: Vec<(String, String)> = M!(OptionsValue
		|> Key("env")
		|> Objected
		|> Map(|O| {
			O.iter()
				.filter_map(|(K, V)| {
					V.as_str().map(|S| (K.clone(), S.to_string()))
				})
				.collect()
		})
		|> Default);

	let mut Specification =
		Hosted::Process::Specification::Specification::New(Command.as_str())
			.With_Arguments(Args)
			.With_Stdin(Hosted::Process::Stdin::Stdin::Piped)
			.With_Stdout(Hosted::Process::Output::Output::Capture)
			.With_Stderr(Hosted::Process::Output::Output::Capture);

	if let Some(CWDPath) = &CWD {
		Specification = Specification.With_WorkingDirectory(CWDPath.as_str());
	}

	if !EnvironmentOverrides.is_empty() {
		Specification = Specification.With_Environment(EnvironmentOverrides);
	}

	// The adapter outlives this function: a detached child is never signalled
	// by the owner and is reaped in the background when its handle is dropped.
	let mut Adapter = Hosted::Process::Spawn::Live(
		&Specification,
		Hosted::Platform::Process::Ownership::Policy::Enum::Detached,
		None,
	)
	.map_err(|Error| {
		Error_Common::ErrorCommon::IPCError {
			Description: format!(
				"Failed to spawn debug adapter '{}' for session {}: {}",
				Command, SessionID, Error
			),
		}
	})?;

	let PID = Some(Adapter.PID());

	let Stdin = Adapter
		.Take_Stdin_Async()
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"Adapter for session {} stdin pipe failed: {}",
					SessionID, Error
				),
			}
		})?
		.ok_or_else(|| {
			Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"Adapter for session {} had no stdin pipe",
					SessionID
				),
			}
		})?;

	let Stdout = Adapter
		.Take_Stdout_Async()
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"Adapter for session {} stdout pipe failed: {}",
					SessionID, Error
				),
			}
		})?
		.ok_or_else(|| {
			Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"Adapter for session {} had no stdout pipe",
					SessionID
				),
			}
		})?;

	let Stderr = Adapter
		.Take_Stderr_Async()
		.map_err(|Error| {
			Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"Adapter for session {} stderr pipe failed: {}",
					SessionID, Error
				),
			}
		})?
		.ok_or_else(|| {
			Error_Common::ErrorCommon::IPCError {
				Description: format!(
					"Adapter for session {} had no stderr pipe",
					SessionID
				),
			}
		})?;

	let (Sender, mut Receiver) =
		tokio::sync::mpsc::unbounded_channel::<Vec<u8>>();

	// Stdin writer task: drains the mpsc channel into the
	// adapter's stdin. Closes when the channel's sender is
	// dropped (UnregisterDebugSession) which propagates EOF
	// to the adapter and triggers its shutdown.
	let StdinSessionID = SessionID.to_string();

	let StdinWriter = async move {
		let mut Pipe = Stdin;

		while let Some(Frame) = Receiver.recv().await {
			match Pipe.write_all(&Frame).await {
				Err(Error) => {
					dev_log!(
						"exthost",
						"warn: [DebugAdapter] stdin write failed for session \
						 {}: {}",
						StdinSessionID,
						Error
					);

					break;
				},

				Ok(_) => {},
			}

			match Pipe.flush().await {
				Err(Error) => {
					dev_log!(
						"exthost",
						"warn: [DebugAdapter] stdin flush failed for session \
						 {}: {}",
						StdinSessionID,
						Error
					);

					break;
				},

				Ok(_) => {},
			}
		}

		let _ = Pipe.shutdown().await;

		use tokio::io::AsyncWriteExt;
	};

	if Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		StdinWriter,
	)
	.is_err()
	{
		dev_log!(
			"exthost",
			"warn: [DebugAdapter] stdin writer unavailable for session {}",
			SessionID
		);
	}

	// Stdout reader task: parses DAP frames
	// (`Content-Length: <n>\r\n\r\n<json>`) and re-emits each
	// JSON message on `sky://debug/dap-message` so the
	// renderer / Cocoon-side reverse-RPC can route it to the
	// originating session listener. Errors log and end the reader task.
	let StdoutSessionID = SessionID.to_string();

	let StdoutHandle = Environment.ApplicationHandle.clone();

	let StdoutSidecar = TargetSideCar.to_string();

	let StdoutState = Environment.ApplicationState.clone();

	let StdoutEnvironment = Environment.clone();

	let StdoutIPC: Arc<dyn Common::IPC::Provider::IPCProviderTrait> =
		Environment.Require();

	let StdoutReader = async move {
		let mut Reader = BufReader::new(Stdout);

		let mut Header = String::new();

		'frames: loop {
			Header.clear();

			let mut ContentLength: usize = 0;

			loop {
				Header.clear();

				match Reader.read_line(&mut Header).await {
					Ok(0) => break 'frames, // EOF: adapter exited

					Ok(_) => {},

					Err(Error) => {
						dev_log!(
							"exthost",
							"warn: [DebugAdapter] stdout read failed for \
							 session {}: {}",
							StdoutSessionID,
							Error
						);

						break 'frames;
					},
				}

				let Trimmed =
					Header.trim_end_matches("\r\n").trim_end_matches('\n');

				if Trimmed.is_empty() {
					break;
				}

				match Trimmed.strip_prefix("Content-Length:") {
					Some(Rest) => {
						match Rest.trim().parse::<usize>() {
							Ok(N) => {
								ContentLength = N;
							},

							Err(_) => {},
						}
					},

					None => {},
				}
			}

			if ContentLength == 0 {
				continue;
			}

			let mut Body = vec![0u8; ContentLength];

			match Reader.read_exact(&mut Body).await {
				Err(Error) => {
					dev_log!(
						"exthost",
						"warn: [DebugAdapter] stdout body read failed for \
						 session {}: {}",
						StdoutSessionID,
						Error
					);

					break 'frames;
				},

				Ok(_) => {},
			}

			let Parsed: Value =
				serde_json::from_slice(&Body).unwrap_or(Value::Null);

			if let Err(Error) = StdoutHandle.emit(
				"sky://debug/dap-message",
				json!({
					"message": Parsed,
					"sessionId": StdoutSessionID,
					"sidecarId": StdoutSidecar,
				}),
			) {
				dev_log!(
					"exthost",
					"warn: [DebugAdapter] dap-message emit failed for session \
					 {}: {}",
					StdoutSessionID,
					Error
				);
			}

			if Parsed.get("event").and_then(Value::as_str) == Some("output") {
				let OutputBody = Parsed.get("body");

				if let Err(Error) = StdoutHandle.emit(
					"sky://debug/consoleAppend",
					json!({
						"category": OutputBody
					.and_then(|Body| Body.get("category"))
					.and_then(Value::as_str)
					.unwrap_or("console"),
						"output": OutputBody
					.and_then(|Body| Body.get("output"))
					.and_then(Value::as_str)
					.unwrap_or(""),
						"sessionId": StdoutSessionID,
					}),
				) {
					dev_log!(
						"exthost",
						"warn: [DebugAdapter] consoleAppend emit failed for \
						 session {}: {}",
						StdoutSessionID,
						Error
					);
				}
			}

			// Route every adapter message through the same observer the
			// effect channels use, so stack item, console buffer and
			// custom-event fan-out are not bypassed for spawned adapters.
			ObserveDAPMessage(&StdoutEnvironment, &StdoutSessionID, &Parsed)
				.await;
		}

		HandleAdapterExit(
			&StdoutState,
			&StdoutHandle,
			StdoutIPC,
			&StdoutSessionID,
		)
		.await;

		use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
	};

	if Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		StdoutReader,
	)
	.is_err()
	{
		dev_log!(
			"exthost",
			"warn: [DebugAdapter] stdout reader unavailable for session {}",
			SessionID
		);
	}

	// Stderr drain: emit each line as a dev_log line so adapter
	// crash reasons surface alongside other Mountain logs.
	let StderrSessionID = SessionID.to_string();

	let StderrDrain = async move {
		let mut Lines = BufReader::new(Stderr).lines();

		use tokio::io::{AsyncBufReadExt, BufReader};

		while let Ok(Some(Line)) = Lines.next_line().await {
			dev_log!(
				"exthost",
				"[DebugAdapter] stderr session={}: {}",
				StderrSessionID,
				Line
			);
		}
	};

	if Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		StderrDrain,
	)
	.is_err()
	{
		dev_log!(
			"exthost",
			"warn: [DebugAdapter] stderr drain unavailable for session {}",
			SessionID
		);
	}

	dev_log!(
		"exthost",
		"[DebugProvider] Spawned executable adapter for session '{}' pid={:?} \
		 command={:?}",
		SessionID,
		PID,
		Command
	);

	Ok((Sender, PID))
}

use std::sync::Arc;

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
};
use serde_json::{Value, json};
use tauri::Emitter;

use crate::{
	Environment::{
		DebugProvider::{
			HandleAdapterExit::Fn as HandleAdapterExit,
			ObserveDAPMessage::Fn as ObserveDAPMessage,
		},
		MountainEnvironment::MountainEnvironment,
	},
	dev_log,
};
