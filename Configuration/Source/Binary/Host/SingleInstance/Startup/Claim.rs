//! # LibraryMountain::Binary::Host::SingleInstance::Startup::Claim: claim or forward
//!
//! ## Contract
//!
//! - `Fn() -> ClaimOutcome::Enum`: returns `Bypass` when disabled or given a
//!   query flag; resolves the lockfile path; binds a loopback listener; then
//!   up to six attempts: forwards argv to a live primary (`Secondary`, or
//!   `Secondary` on `Busy`), removes a stale lockfile on `Stale`, or publishes
//!   a new record and starts the accept loop (`Primary(Guard::Struct)`);
//!   removes a malformed lockfile after three attempts; returns `Bypass` when
//!   binding, publishing, accept-thread startup or retries fail.
//!
//! ## Limits
//!
//! - Never blocks startup on the guard; 40 ms between retries; loopback TCP
//!   only.

/// Claims the single-instance lock or forwards argv to the running primary.
pub fn Fn() -> ClaimOutcome {
	if IsDisabled::Fn() {
		return ClaimOutcome::Bypass;
	}

	let Args:Vec<OsString> = std::env::args_os().skip(1).collect();

	if Args.iter().any(|Each| IsQueryFlag::Fn(&Each.to_string_lossy())) {
		return ClaimOutcome::Bypass;
	}

	let Some(LockPath) = Lock::Path::Fn() else {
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

	let ForwardArgs = Parse::Absolutize::Fn(&Args);

	for Attempt in 0..6 {
		match Lock::Read::Fn(&LockPath) {
			Ok(Existing) => {
				match Forward::Send::Fn(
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

						Lock::RemoveIfMatches::Fn(&LockPath, &Existing);
					},
				}
			},

			Err(ReadFailure::Missing) => {
				let NewRecord = Record {
					pid:std::process::id(),

					port:Port,

					token:Token.clone(),
				};

				match Lock::Publish::Fn(&LockPath, &NewRecord) {
					Ok(true) => {
						Lock::Remember::Fn(LockPath.clone(), Token.clone());

						Listen::Set::Fn(Listener, Token.clone());

						if !Listen::Start::Fn() {
							// No accept thread means no second launch can
							// forward to this process; release the lockfile
							// instead of holding a dead guard.
							Lock::Release::Fn();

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

						return ClaimOutcome::Primary(Lock::Guard::Struct);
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
					Lock::RemoveIfMalformed::Fn(&LockPath);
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

use std::{ffi::OsString, net::TcpListener, time::Duration};

use super::ClaimOutcome::Enum as ClaimOutcome;
use super::IsDisabled;
use super::IsQueryFlag;
use crate::Binary::Host::DeepLink::Parse;
use crate::Binary::Host::SingleInstance::Forward::SendFailure::Enum as SendFailure;
use crate::Binary::Host::SingleInstance::{
	Forward,
	Listen,
	Lock,
};
use crate::Binary::Host::SingleInstance::Lock::ReadFailure::Enum as ReadFailure;
use crate::Binary::Host::SingleInstance::Lock::Record::Struct as Record;
use crate::dev_log;
