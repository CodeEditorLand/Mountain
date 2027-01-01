//! # LibraryMountain::Environment::Runtime::DebugProvider::ConnectPipeServerAdapter: pipe
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <Descriptor>, <SessionID>, <TargetSideCar>) ->
//!   Result<UnboundedSender<Vec<u8>>, Error_Common::Enum>`: connects to `{
//!   type: "pipeServer", path }` over a Unix domain socket or Windows named
//!   pipe, spawns an mpsc-fed writer task and a DAP-frame reader that emits
//!   `sky://debug/dap-message` per message and, for DAP `output` events, also
//!   `sky://debug/consoleAppend` with `{sessionId, category, output}`, routes
//!   each parsed message through `ObserveDAPMessage`, and returns the sender.
//! - `MUST` reject a missing `path` with `InvalidArgument` (mechanism:
//!   `Result`) and map connect failures to `IPCError`.
//!
//! ## Limits
//!
//! - Write and read errors only log and end the corresponding task; the
//!   returned sender does not report them. When the reader ends (adapter exit),
//!   the session is unregistered, `sky://debug/sessionEnd` is emitted and the
//!   owning sidecar receives `$acceptDebugSessionTerminated`
//!   (`HandleAdapterExit`).
//! - Malformed JSON bodies are emitted as `null`.

/// Connects to a pipe debug adapter and returns the stdin frame sender.
///
/// # Errors
///
/// Returns `InvalidArgument` when `Descriptor` has no string `path`, and
/// `IPCError` when connecting to the pipe fails.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	Descriptor: &Value,

	SessionID: &str,

	TargetSideCar: &str,
) -> Result<
	tokio::sync::mpsc::UnboundedSender<Vec<u8>>,
	Error_Common::ErrorCommon,
> {
	// Connect to an already-running debug adapter over a Unix
	// domain socket (macOS/Linux) or named pipe (Windows). The
	// descriptor shape is `{ type: "pipeServer", path }`.
	let PipePath = M!(Descriptor |> Key("path") |> Texted)
		.ok_or_else(|| {
			Error_Common::ErrorCommon::InvalidArgument {
				ArgumentName: "Descriptor.path".into(),
				Reason: "pipeServer adapter descriptor missing 'path'".into(),
			}
		})?
		.to_string();

	dev_log!(
		"exthost",
		"[DebugProvider] Connecting to debug adapter pipe at '{}' (session \
		 '{}')",
		PipePath,
		SessionID
	);

	#[cfg(unix)]
	let (ReadHalf, WriteHalf) = {
		tokio::io::split(
			tokio::net::UnixStream::connect(&PipePath).await.map_err(
				|Error| {
					Error_Common::ErrorCommon::IPCError {
						Description: format!(
							"Failed to connect to debug adapter pipe '{}' for \
							 session {}: {}",
							PipePath, SessionID, Error
						),
					}
				},
			)?,
		)
	};

	#[cfg(windows)]
	let (ReadHalf, WriteHalf) = {
		// On Windows, named pipes use \\.\pipe\<name>. Tokio's
		// NamedPipeClient handles both directions.

		tokio::io::split(
			tokio::net::windows::named_pipe::ClientOptions::new()
				.open(&PipePath)
				.map_err(|Error| {
					Error_Common::ErrorCommon::IPCError {
						Description: format!(
							"Failed to open named pipe '{}' for session {}: {}",
							PipePath, SessionID, Error
						),
					}
				})?,
		)
	};

	let (Sender, mut Receiver) =
		tokio::sync::mpsc::unbounded_channel::<Vec<u8>>();

	let PipeWriterSessionID = SessionID.to_string();

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			let mut Pipe = WriteHalf;

			use tokio::io::AsyncWriteExt;

			while let Some(Frame) = Receiver.recv().await {
				match Pipe.write_all(&Frame).await {
					Err(Error) => {
						dev_log!(
							"exthost",
							"warn: [DebugAdapter/pipe] write failed for session \
						 {}: {}",
							PipeWriterSessionID,
							Error
						);

						break;
					},

					Ok(_) => {},
				}

				let _ = Pipe.flush().await;
			}
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	let PipeReaderSessionID = SessionID.to_string();

	let PipeReaderHandle = Environment.ApplicationHandle.clone();

	let PipeReaderSidecar = TargetSideCar.to_string();

	let PipeReaderState = Environment.ApplicationState.clone();

	let PipeReaderEnvironment = Environment.clone();

	let PipeReaderIPC: Arc<dyn Common::IPC::Provider::IPCProviderTrait> =
		Environment.Require();

	Hosted::Execution::Spawn::Owned(
		Hosted::Execution::Lane::ExecutionLane::Background,
		async move {
			let mut Reader = BufReader::new(ReadHalf);

			let mut Header = String::new();

			'frames: loop {
				Header.clear();

				let mut ContentLength: usize = 0;

				loop {
					Header.clear();

					match Reader.read_line(&mut Header).await {
						Ok(0) => break 'frames,
						Ok(_) => {},
						Err(Error) => {
							dev_log!(
								"exthost",
								"warn: [DebugAdapter/pipe] read failed for \
							 session {}: {}",
								PipeReaderSessionID,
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
							"warn: [DebugAdapter/pipe] body read failed for \
						 session {}: {}",
							PipeReaderSessionID,
							Error
						);

						break 'frames;
					},

					Ok(_) => {},
				}

				let Parsed: Value =
					serde_json::from_slice(&Body).unwrap_or(Value::Null);

				if let Err(Error) = PipeReaderHandle.emit(
					"sky://debug/dap-message",
					json!({
						"message": Parsed,
						"sessionId": PipeReaderSessionID,
						"sidecarId": PipeReaderSidecar,
					}),
				) {
					dev_log!(
						"exthost",
						"warn: [DebugAdapter/pipe] dap-message emit failed for \
					 session {}: {}",
						PipeReaderSessionID,
						Error
					);
				}

				if Parsed.get("event").and_then(Value::as_str) == Some("output")
				{
					let OutputBody = Parsed.get("body");

					if let Err(Error) = PipeReaderHandle.emit(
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
							"sessionId": PipeReaderSessionID,
						}),
					) {
						dev_log!(
							"exthost",
							"warn: [DebugAdapter/pipe] consoleAppend emit failed \
						 for session {}: {}",
							PipeReaderSessionID,
							Error
						);
					}
				}

				// Route every adapter message through the shared observer so
				// stack item, console buffer and custom-event fan-out are
				// recorded for pipe adapters too.
				ObserveDAPMessage(
					&PipeReaderEnvironment,
					&PipeReaderSessionID,
					&Parsed,
				)
				.await;
			}

			HandleAdapterExit(
				&PipeReaderState,
				&PipeReaderHandle,
				PipeReaderIPC,
				&PipeReaderSessionID,
			)
			.await;

			use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	dev_log!(
		"exthost",
		"[DebugProvider] Connected to pipe adapter at '{}' for session '{}'",
		PipePath,
		SessionID
	);

	Ok(Sender)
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
