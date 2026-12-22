//! # LibraryMountain::Environment::DebugProvider::ConnectPipeServerAdapter: pipe
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <Descriptor>, <SessionID>, <TargetSideCar>) ->
//!   Result<UnboundedSender<Vec<u8>>, Error_Common::Enum>`: connects to `{
//!   type: "pipeServer", path }` over a Unix domain socket or Windows named
//!   pipe, spawns an mpsc-fed writer task and a DAP-frame reader that emits
//!   `sky://debug/dap-message` per message and, for DAP `output` events, also
//!   `sky://debug/consoleAppend` with `{sessionId, category, output}`, and
//!   returns the sender.
//! - `MUST` reject a missing `path` with `InvalidArgument` (mechanism:
//!   `Result`) and map connect failures to `IPCError`.
//!
//! ## Limits
//!
//! - Write and read errors only log and end the corresponding task; the
//!   returned sender does not report them.
//! - Malformed JSON bodies are emitted as `null`.

use Common::Error::Common as Error_Common;

use serde_json::{Value, json};

use tauri::Emitter;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Connects to a pipe debug adapter and returns the stdin frame sender.
///
/// # Errors
///
/// Returns `InvalidArgument` when `Descriptor` has no string `path`, and
/// `IPCError` when connecting to the pipe fails.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	Descriptor:&Value,

	SessionID:&str,

	TargetSideCar:&str,
) -> Result<tokio::sync::mpsc::UnboundedSender<Vec<u8>>, Error_Common::Enum> {

	// Connect to an already-running debug adapter over a Unix
	// domain socket (macOS/Linux) or named pipe (Windows). The
	// descriptor shape is `{ type: "pipeServer", path }`.
	let PipePath = M!(Descriptor |> Key("path") |> Texted)
		.ok_or_else(|| {
			Error_Common::Enum::InvalidArgument {
				ArgumentName:"Descriptor.path".into(),
				Reason:"pipeServer adapter descriptor missing 'path'".into(),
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
					Error_Common::Enum::IPCError {
						Description:format!(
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
					Error_Common::Enum::IPCError {
						Description:format!(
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

	tokio::spawn(async move {
		use tokio::io::AsyncWriteExt;

		let mut Pipe = WriteHalf;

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
	});

	let PipeReaderSessionID = SessionID.to_string();

	let PipeReaderHandle = Environment.ApplicationHandle.clone();

	let PipeReaderSidecar = TargetSideCar.to_string();

	tokio::spawn(async move {
		use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};

		let mut Reader = BufReader::new(ReadHalf);

		let mut Header = String::new();

		loop {
			Header.clear();

			let mut ContentLength:usize = 0;

			loop {
				Header.clear();

				match Reader.read_line(&mut Header).await {
					Ok(0) => return,
					Ok(_) => {},
					Err(Error) => {
						dev_log!(
							"exthost",

							"warn: [DebugAdapter/pipe] read failed for \
							 session {}: {}",
							PipeReaderSessionID,

							Error
						);

						return;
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

					return;
				},

				Ok(_) => {},
			}

			let Parsed:Value =
				serde_json::from_slice(&Body).unwrap_or(Value::Null);

			let _ = PipeReaderHandle.emit(
				"sky://debug/dap-message",

				json!({
					"message": Parsed,
					"sessionId": PipeReaderSessionID,
					"sidecarId": PipeReaderSidecar,
				}),
			);

			if Parsed.get("event").and_then(Value::as_str) == Some("output") {
				let OutputBody = Parsed.get("body");

				let Category = OutputBody
					.and_then(|Body| Body.get("category"))
					.and_then(Value::as_str)
					.unwrap_or("console");

				let Output = OutputBody
					.and_then(|Body| Body.get("output"))
					.and_then(Value::as_str)
					.unwrap_or("");

				let _ = PipeReaderHandle.emit(
					"sky://debug/consoleAppend",

					json!({
						"category": Category,
						"output": Output,
						"sessionId": PipeReaderSessionID,
					}),
				);
			}
		}
	});

	dev_log!(
		"exthost",

		"[DebugProvider] Connected to pipe adapter at '{}' for session '{}'",

		PipePath,

		SessionID
	);

	Ok(Sender)
}
