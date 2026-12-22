//! # LibraryMountain::Environment::DebugProvider::ConnectServerAdapter: TCP adapter
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <Descriptor>, <SessionID>, <TargetSideCar>) ->
//!   Result<UnboundedSender<Vec<u8>>, Error_Common::Enum>`: connects to `{
//!   type: "server", port, host? }` (host defaults to `127.0.0.1`) over TCP,
//!   spawns an mpsc-fed writer task and a DAP-frame reader that emits
//!   `sky://debug/dap-message` per message and, for DAP `output` events, also
//!   `sky://debug/consoleAppend` with `{sessionId, category, output}`, and
//!   returns the sender.
//! - `MUST` reject a missing `port` with `InvalidArgument` (mechanism:
//!   `Result`) and map connect failures to `IPCError`.
//!
//! ## Limits
//!
//! - Write and read errors only log and end the corresponding task.
//! - Malformed JSON bodies are emitted as `null`.

use Common::Error::Common as Error_Common;

use serde_json::{Value, json};

use tauri::Emitter;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

/// Connects to a TCP debug adapter and returns the stdin frame sender.
///
/// # Errors
///
/// Returns `InvalidArgument` when `Descriptor` has no numeric `port`, and
/// `IPCError` when connecting fails.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	Descriptor:&Value,

	SessionID:&str,

	TargetSideCar:&str,
) -> Result<tokio::sync::mpsc::UnboundedSender<Vec<u8>>, Error_Common::Enum> {

	// Connect to an already-running debug adapter over TCP. The
	// descriptor shape is `{ type: "server", port, host? }` where
	// `host` defaults to 127.0.0.1. Python debugpy, Go dlv, and
	// most language-server-driven adapters ship in this mode.
	let Port = M!(Descriptor |> Key("port") |> Numbered).ok_or_else(|| {
		Error_Common::Enum::InvalidArgument {
			ArgumentName:"Descriptor.port".into(),
			Reason:"server adapter descriptor missing 'port'".into(),
		}
	})? as u16;

	let Addr = format!(
		"{}:{}",

		M!(Descriptor |> Key("host") |> Texted |> Or("127.0.0.1") |> Genic),

		Port
	);

	dev_log!(
		"exthost",

		"[DebugProvider] Connecting to debug adapter server at {} (session \
		 '{}')",
		Addr,

		SessionID
	);

	let (ReadHalf, WriteHalf) = tokio::io::split(
		tokio::net::TcpStream::connect(&Addr).await.map_err(|Error| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"Failed to connect to debug adapter server at {} for \
					 session {}: {}",
					Addr, SessionID, Error
				),
			}
		})?,
	);

	let (Sender, mut Receiver) =
		tokio::sync::mpsc::unbounded_channel::<Vec<u8>>();

	// Writer task: drain mpsc into the TCP write half.
	let WriterSessionID = SessionID.to_string();

	tokio::spawn(async move {
		use tokio::io::AsyncWriteExt;

		let mut Pipe = WriteHalf;

		while let Some(Frame) = Receiver.recv().await {
			match Pipe.write_all(&Frame).await {
				Err(Error) => {
					dev_log!(
						"exthost",

						"warn: [DebugAdapter/server] write failed for session \
						 {}: {}",
						WriterSessionID,

						Error
					);

					break;
				},

				Ok(_) => {},
			}

			let _ = Pipe.flush().await;
		}
	});

	// Reader task: parse DAP frames from the TCP read half and
	// re-emit each JSON message to Sky.
	let ReaderSessionID = SessionID.to_string();

	let ReaderHandle = Environment.ApplicationHandle.clone();

	let ReaderSidecar = TargetSideCar.to_string();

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

							"warn: [DebugAdapter/server] read failed for \
							 session {}: {}",
							ReaderSessionID,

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

						"warn: [DebugAdapter/server] body read failed for \
						 session {}: {}",
						ReaderSessionID,

						Error
					);

					return;
				},

				Ok(_) => {},
			}

			let Parsed:Value =
				serde_json::from_slice(&Body).unwrap_or(Value::Null);

			let _ = ReaderHandle.emit(
				"sky://debug/dap-message",

				json!({
					"message": Parsed,
					"sessionId": ReaderSessionID,
					"sidecarId": ReaderSidecar,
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

				let _ = ReaderHandle.emit(
					"sky://debug/consoleAppend",

					json!({
						"category": Category,
						"output": Output,
						"sessionId": ReaderSessionID,
					}),
				);
			}
		}
	});

	dev_log!(
		"exthost",

		"[DebugProvider] Connected to server adapter at {} for session '{}'",

		Addr,

		SessionID
	);

	Ok(Sender)
}
