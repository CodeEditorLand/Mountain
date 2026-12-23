//! # LibraryMountain::Binary::SingleInstance::Listen: primary accept loop
//!
//! ## Contract
//!
//! - `Set(<TcpListener>, <Token>)`: stores the primary's listener and handshake
//!   token before `Start` spawns the accept thread.
//! - `Start() -> bool`: takes the stored listener and spawns the named
//!   `MountainSingleInstance` thread; returns `true` only when the thread was
//!   spawned. Returns `false` when no listener was published or the thread
//!   could not be spawned, so `Startup::Claim` can release the lockfile rather
//!   than leave a primary that cannot accept forwarded argv.
//! - `MUST` start the accept thread before the Tauri app exists: the thread
//!   only parses forwarded argv and queues targets through `Deliver::Submit`,
//!   which does not need an `AppHandle`. That keeps the acknowledgement window
//!   independent of startup duration.
//! - Each connection reads one JSON line `{ token, args }`, verifies the token,
//!   converts args through `DeepLink::Parse::Forwarded`, queues the targets,
//!   requests a show/focus of the primary's `main` window, and replies `{ "ok":
//!   true }`; an invalid token or malformed line replies `{ "ok": false }`.
//! - Refuses to block the accept loop forever: read/write timeouts are bounded.
//!
//! ## Limits
//!
//! - Connections are handled sequentially on one thread; a local client that
//!   stalls is dropped after the read timeout.
//! - Does not deliver events itself; `Deliver` waits for the workbench's
//!   Restored phase before emitting.
//! - A listener that has not been stored is never recreated; the caller falls
//!   back to normal boot.

use std::{
	io::{BufRead, BufReader, Write},
	net::{TcpListener, TcpStream},
	sync::OnceLock,
	time::Duration,
};

use parking_lot::Mutex;

use crate::dev_log;

static Listener:OnceLock<Mutex<Option<TcpListener>>> = OnceLock::new();

static Token:OnceLock<String> = OnceLock::new();

/// Returns the listener slot, initializing it on first use.
fn ListenerSlot() -> &'static Mutex<Option<TcpListener>> {
	Listener.get_or_init(|| Mutex::new(None))
}

/// Stores the primary's listener and handshake token before `Start` spawns the
/// accept thread.
pub fn Set(ListenerValue:TcpListener, TokenValue:String) {
	let _ = Token.set(TokenValue);

	*ListenerSlot().lock() = Some(ListenerValue);
}

/// Spawns the accept thread. Returns `false` when no listener was published or
/// the thread could not be spawned.
pub fn Start() -> bool {
	let Some(ListenerValue) = ListenerSlot().lock().take() else {
		return false;
	};

	let Some(TokenValue) = Token.get().cloned() else {
		return false;
	};

	match std::thread::Builder::new()
		.name("MountainSingleInstance".to_string())
		.spawn(move || AcceptLoop(ListenerValue, TokenValue))
	{
		Ok(_) => {
			dev_log!(
				"lifecycle",
				"[SingleInstance] Primary accept loop started"
			);

			true
		},

		Err(Error) => {
			dev_log!(
				"lifecycle",
				"warn: [SingleInstance] Failed to start accept thread: {}",
				Error
			);

			false
		},
	}
}

/// Accepts forwarded connections until the listener closes.
fn AcceptLoop(ListenerValue:TcpListener, TokenValue:String) {
	for Stream in ListenerValue.incoming() {
		match Stream {
			Ok(Stream) => Handle(Stream, &TokenValue),

			Err(Error) => {
				dev_log!(
					"lifecycle",
					"warn: [SingleInstance] accept failed: {}",
					Error
				);

				break;
			},
		}
	}
}

/// Handles one forwarded connection.
fn Handle(mut Stream:TcpStream, TokenValue:&str) {
	let _ = Stream.set_read_timeout(Some(Duration::from_millis(2_000)));

	let _ = Stream.set_write_timeout(Some(Duration::from_millis(1_000)));

	let Ok(ReaderStream) = Stream.try_clone() else {
		return;
	};

	let mut Reader = BufReader::new(ReaderStream);

	let mut Line = String::new();

	if Reader.read_line(&mut Line).is_err() {
		return;
	}

	let Parsed = serde_json::from_str::<serde_json::Value>(Line.trim());

	let Authorized = match &Parsed {
		Ok(Value) => {
			Value
				.get("token")
				.and_then(serde_json::Value::as_str)
				.map(|Each| Each == TokenValue)
				.unwrap_or(false)
		},

		Err(_) => false,
	};

	if !Authorized {
		let _ = Stream.write_all(b"{\"ok\":false}\n");

		let _ = Stream.flush();

		return;
	}

	let Args:Vec<String> = match &Parsed {
		Ok(Value) => {
			Value
				.get("args")
				.and_then(serde_json::Value::as_array)
				.map(|Items| {
					Items
						.iter()
						.filter_map(|Each| Each.as_str().map(str::to_string))
						.collect()
				})
				.unwrap_or_default()
		},

		Err(_) => Vec::new(),
	};

	let Targets = crate::Binary::DeepLink::Parse::Forwarded(&Args);

	let Count = Targets.len();

	crate::Binary::SingleInstance::Deliver::Submit(Targets);

	crate::Binary::SingleInstance::Deliver::RequestFocus();

	let _ = Stream.write_all(b"{\"ok\":true}\n");

	let _ = Stream.flush();

	dev_log!(
		"lifecycle",
		"[SingleInstance] Forwarded {} target(s) to the primary",
		Count
	);
}
