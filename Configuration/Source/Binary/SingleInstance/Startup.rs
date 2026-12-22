//! # LibraryMountain::Binary::SingleInstance::Startup: claim or forward
//!
//! ## Contract
//!
//! - `Claim() -> ClaimOutcome`: runs before CLI parsing and before the Tokio
//!   runtime exists.
//!   - `Primary(Guard)`: bound a loopback listener, published the lockfile
//!     atomically, started the accept thread (`Listen::Start`) and returned the
//!     guard that releases the lockfile on drop.
//!   - `Secondary`: an existing primary accepted the forwarded argv over the
//!     loopback channel; the caller returns from `Entry::Fn` (exit code 0).
//!   - `Bypass`: no guard is installed and the process boots normally. Chosen
//!     for CLI query flags (`--help`, `-h`, `--version`, `-V`, `help`), an
//!     explicit `MountainSingleInstance=Off` opt-out, or when the listener or
//!     lockfile cannot be created (never block startup on the guard).
//! - `MUST` forward raw argv (with relative path arguments absolutised against
//!   the second instance's working directory) so file paths, `land://`,
//!   `fiddee://` and `vscode://`-style URIs reach the primary's parser.
//! - `MUST` remove a stale lockfile only when the loopback handshake proves the
//!   recorded primary is gone (`SendFailure::Stale`) and the record is still
//!   the one that was read.
//! - Refuses a duplicate launch when the primary is alive but slow to
//!   acknowledge (`SendFailure::Busy`): exits as `Secondary` without replacing
//!   the lockfile.
//!
//! ## Limits
//!
//! - Reads `MountainSingleInstance` from the process environment only; a
//!   value set in `.env.Land` is loaded later and does not affect the claim.
//! - A lockfile that stays unreadable after three retries is removed as
//!   garbage; a concurrent fallback publish is retried before that.
//! - On exhausted retries the process continues as primary without a guard
//!   rather than refusing to start.
//! - Loopback TCP is the transport on every OS; Windows named pipes and Unix
//!   domain sockets are not used.

use std::ffi::OsString;
use std::net::TcpListener;
use std::time::Duration;

use crate::{
	Binary::{
		DeepLink::Parse,
		SingleInstance::{
			Forward::{self, SendFailure},
			Listen,
			Lock::{self, Guard, ReadFailure, Record},
		},
	},
	dev_log,
};

/// Outcome of the startup single-instance claim.
pub enum ClaimOutcome {
	/// This process is the primary; the guard releases the lockfile on drop.
	Primary(Guard),

	/// An existing primary accepted the forwarded arguments; exit cleanly.
	Secondary,

	/// Single-instance is bypassed (CLI query or explicit opt-out); boot
	/// normally.
	Bypass,
}

/// Claims the single-instance lock or forwards argv to the running primary.
pub fn Claim() -> ClaimOutcome {
	if IsDisabled() {
		return ClaimOutcome::Bypass;
	}

	let Args:Vec<OsString> = std::env::args_os().skip(1).collect();

	if Args.iter().any(|Each| IsQueryFlag(&Each.to_string_lossy())) {
		return ClaimOutcome::Bypass;
	}

	let Some(LockPath) = Lock::Path() else {
		return ClaimOutcome::Bypass;
	};

	if let Some(Parent) = LockPath.parent() {
		let _ = std::fs::create_dir_all(Parent);
	}

	let Listener = match TcpListener::bind(("127.0.0.1", 0)) {
		Ok(Listener) => Listener,

		Err(Error) => {
			dev_log!(
				"lifecycle",
				"warn: [SingleInstance] bind failed: {}; continuing without \
				 guard",
				Error
			);

			return ClaimOutcome::Bypass;
		},
	};

	let Port = match Listener.local_addr() {
		Ok(Addr) => Addr.port(),

		Err(_) => return ClaimOutcome::Bypass,
	};

	let Token = uuid::Uuid::new_v4().to_string();

	let ForwardArgs = Parse::Absolutize(&Args);

	for Attempt in 0..6 {
		match Lock::Read(&LockPath) {
			Ok(Existing) => {
				match Forward::Send(
					Existing.port,
					&Existing.token,
					&ForwardArgs,
				) {
					Ok(()) => {
						dev_log!(
							"lifecycle",
							"[SingleInstance] Forwarded argv to primary \
							 pid={} port={}",
							Existing.pid,
							Existing.port
						);

						return ClaimOutcome::Secondary;
					},

					Err(SendFailure::Busy) => {
						dev_log!(
							"lifecycle",
							"warn: [SingleInstance] Primary pid={} did not \
							 acknowledge; exiting to avoid a duplicate \
							 instance",
							Existing.pid
						);

						return ClaimOutcome::Secondary;
					},

					Err(SendFailure::Stale) => {
						dev_log!(
							"lifecycle",
							"warn: [SingleInstance] Removing stale lockfile \
							 for pid={} port={}",
							Existing.pid,
							Existing.port
						);

						Lock::RemoveIfMatches(&LockPath, &Existing);
					},
				}
			},

			Err(ReadFailure::Missing) => {
				let NewRecord = Record {
					pid:std::process::id(),

					port:Port,

					token:Token.clone(),
				};

				match Lock::Publish(&LockPath, &NewRecord) {
					Ok(true) => {
						Lock::Remember(LockPath.clone(), Token.clone());

						Listen::Set(Listener, Token.clone());

						if !Listen::Start() {
							// No accept thread means no second launch can
							// forward to this process; release the lockfile
							// instead of holding a dead guard.
							Lock::Release();

							dev_log!(
								"lifecycle",
								"warn: [SingleInstance] Accept loop did not \
								 start; continuing without guard"
							);

							return ClaimOutcome::Bypass;
						}

						dev_log!(
							"lifecycle",
							"[SingleInstance] Primary claimed lockfile {} \
							 port={}",
							LockPath.display(),
							Port
						);

						return ClaimOutcome::Primary(Guard);
					},

					Ok(false) => {},

					Err(Error) => {
						dev_log!(
							"lifecycle",
							"warn: [SingleInstance] publish failed: {}; \
							 continuing without guard",
							Error
						);

						return ClaimOutcome::Bypass;
					},
				}
			},

			Err(ReadFailure::Malformed) => {
				if Attempt >= 2 {
					Lock::RemoveIfMalformed(&LockPath);
				}
			},
		}

		std::thread::sleep(Duration::from_millis(40));
	}

	dev_log!(
		"lifecycle",
		"warn: [SingleInstance] Could not claim or forward after retries; \
		 continuing as primary without guard"
	);

	ClaimOutcome::Bypass
}

/// Whether single-instance is explicitly disabled in the process environment.
fn IsDisabled() -> bool {
	match std::env::var("MountainSingleInstance") {
		Ok(Value) => {
			matches!(
				Value.trim().to_ascii_lowercase().as_str(),
				"0" | "off" | "false" | "disabled" | "no"
			)
		},

		Err(_) => false,
	}
}

/// Whether a token is a CLI query that must run locally, not be forwarded.
fn IsQueryFlag(Token:&str) -> bool {
	matches!(Token, "--help" | "-h" | "--version" | "-V" | "help")
}
