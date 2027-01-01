//! # LibraryMountain::Environment::Runtime::DebugProvider::ConnectServerAdapter: TCP adapter
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <Descriptor>, <SessionID>, <TargetSideCar>) ->
//!   Result<UnboundedSender<Vec<u8>>, Error_Common::Enum>`: connects to `{
//!   type: "server", port, host? }` (host defaults to `127.0.0.1`) over TCP,
//!   spawns an mpsc-fed writer task and a DAP-frame reader that emits
//!   `sky://debug/dap-message` per message and, for DAP `output` events, also
//!   `sky://debug/consoleAppend` with `{sessionId, category, output}`, routes
//!   each parsed message through `ObserveDAPMessage`, and returns the sender.
//! - `MUST` reject a missing `port` with `InvalidArgument` (mechanism:
//!   `Result`) and map connect failures to `IPCError`.
//!
//! ## Limits
//!
//! - Write and read errors only log and end the corresponding task; when the
//!   reader ends (adapter exit), the session is unregistered,
//!   `sky://debug/sessionEnd` is emitted and the owning sidecar receives
//!   `$acceptDebugSessionTerminated` (`HandleAdapterExit`).
//! - Malformed JSON bodies are emitted as `null`.

/// Connects to a TCP debug adapter and returns the stdin frame sender.
///
/// # Errors
///
/// Returns `InvalidArgument` when `Descriptor` has no numeric `port`, and
/// `IPCError` when connecting fails.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	Descriptor: &Value,

	SessionID: &str,

	TargetSideCar: &str,
) -> Result<
	tokio::sync::mpsc::UnboundedSender<Vec<u8>>,
	Error_Common::ErrorCommon,
> {
	// Connect to an already-running debug adapter over TCP. The
	// descriptor shape is `{ type: "server", port, host? }` where
	// `host` defaults to 127.0.0.1. Python debugpy, Go dlv, and
	// most language-server-driven adapters ship in this mode.
	let Port = M!(Descriptor |> Key("port") |> Numbered).ok_or_else(|| {
		Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "Descriptor.port".into(),
			Reason: "server adapter descriptor missing 'port'".into(),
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
			Error_Common::ErrorCommon::IPCError {
				Description: format!(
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
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	// Reader task: parse DAP frames from the TCP read half and
	// re-emit each JSON message to Sky.
	let ReaderSessionID = SessionID.to_string();

	let ReaderHandle = Environment.ApplicationHandle.clone();

	let ReaderSidecar = TargetSideCar.to_string();

	let ReaderState = Environment.ApplicationState.clone();

	let ReaderEnvironment = Environment.clone();

	let ReaderIPC: Arc<dyn Common::IPC::Provider::IPCProviderTrait> =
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
								"warn: [DebugAdapter/server] read failed for \
							 session {}: {}",
								ReaderSessionID,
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
							"warn: [DebugAdapter/server] body read failed for \
						 session {}: {}",
							ReaderSessionID,
							Error
						);

						break 'frames;
					},

					Ok(_) => {},
				}

				let Parsed: Value =
					serde_json::from_slice(&Body).unwrap_or(Value::Null);

				if let Err(Error) = ReaderHandle.emit(
					"sky://debug/dap-message",
					json!({
						"message": Parsed,
						"sessionId": ReaderSessionID,
						"sidecarId": ReaderSidecar,
					}),
				) {
					dev_log!(
						"exthost",
						"warn: [DebugAdapter/server] dap-message emit failed for \
					 session {}: {}",
						ReaderSessionID,
						Error
					);
				}

				if Parsed.get("event").and_then(Value::as_str) == Some("output")
				{
					let OutputBody = Parsed.get("body");

					if let Err(Error) = ReaderHandle.emit(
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
							"sessionId": ReaderSessionID,
						}),
					) {
						dev_log!(
							"exthost",
							"warn: [DebugAdapter/server] consoleAppend emit \
						 failed for session {}: {}",
							ReaderSessionID,
							Error
						);
					}
				}

				// Route every adapter message through the shared observer so
				// stack item, console buffer and custom-event fan-out are
				// recorded for connected-server adapters too.
				ObserveDAPMessage(
					&ReaderEnvironment,
					&ReaderSessionID,
					&Parsed,
				)
				.await;
			}

			HandleAdapterExit(
				&ReaderState,
				&ReaderHandle,
				ReaderIPC,
				&ReaderSessionID,
			)
			.await;

			use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
		},
	)
	.expect("Hosted::Execution spawn requires a Tokio runtime");

	dev_log!(
		"exthost",
		"[DebugProvider] Connected to server adapter at {} for session '{}'",
		Addr,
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
