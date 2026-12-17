//! # Mountain::Environment::DebugProvider::ConnectServerAdapter
//!
//! ## What this is
//!
//! Connects to a `{type: "server", port, host?}` debug adapter over TCP and
//! wires the stream: an mpsc-fed writer task plus a DAP-frame reader that
//! re-emits each message on `sky://debug/dap-message`; returns the sender.
//!
//! ## What it refuses
//!
//! - Missing `port`: `InvalidArgument`; connect failure: `IPCError`; write/read
//!   errors end the corresponding task.

use CommonLibrary::Error::Common;
use serde_json::{Value, json};
use tauri::Emitter;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	Descriptor:&Value,

	SessionID:&str,

	TargetSideCar:&str,
) -> Result<tokio::sync::mpsc::UnboundedSender<Vec<u8>>, Common::Enum> {
	// Connect to an already-running debug adapter over TCP. The
	// descriptor shape is `{ type: "server", port, host? }` where
	// `host` defaults to 127.0.0.1. Python debugpy, Go dlv, and
	// most language-server-driven adapters ship in this mode.
	let Port = M!(Descriptor |> Key("port") |> Numbered).ok_or_else(|| {
		Common::Enum::InvalidArgument {
			ArgumentName:"Descriptor.port".into(),
			Reason:"server adapter descriptor missing 'port'".into(),
		}
	})? as u16;

	let Host =
		M!(Descriptor |> Key("host") |> Texted |> Or("127.0.0.1") |> Genic);

	let Addr = format!("{}:{}", Host, Port);

	dev_log!(
		"exthost",
		"[DebugProvider] Connecting to debug adapter server at {} (session \
		 '{}')",
		Addr,
		SessionID
	);

	let TCPStream =
		tokio::net::TcpStream::connect(&Addr).await.map_err(|Error| {
			Common::Enum::IPCError {
				Description:format!(
					"Failed to connect to debug adapter server at {} for \
					 session {}: {}",
					Addr, SessionID, Error
				),
			}
		})?;

	let (ReadHalf, WriteHalf) = tokio::io::split(TCPStream);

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
					"sessionId": ReaderSessionID,
					"sidecarId": ReaderSidecar,
					"message": Parsed,
				}),
			);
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
