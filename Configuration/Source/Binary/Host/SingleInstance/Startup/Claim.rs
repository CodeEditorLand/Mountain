//! # LibraryMountain::Binary::Host::SingleInstance::Startup::Claim: claim or forward
//!
//! ## Contract
//!
//! - `Fn() -> ClaimOutcome::StartupClaimOutcome`: returns `Bypass` when
//!   disabled or given a query flag; resolves the lockfile path; binds a
//!   loopback listener; then up to six attempts: when a lockfile exists,
//!   removes it as stale (only if the record still matches) when the recorded
//!   PID is dead, or forwards argv to the recorded primary when that PID is
//!   alive (`Secondary` on `Ok`, or on `Busy` while the PID is still alive
//!   after re-probing; a `Busy` handshake whose PID has since died is recovered
//!   as stale), removes a stale lockfile on `Stale`, or publishes a new record
//!   and starts the accept loop (`Primary(Guard::LockGuard)`); removes a
//!   malformed lockfile after three attempts; returns `Bypass` when binding,
//!   publishing, accept-thread startup or retries fail.
//!
//! ## Limits
//!
//! - Never blocks startup on the guard; 40 ms between retries; loopback TCP
//!   only. PID liveness comes from `Lock::ProcessAlive::Fn`; an unknown probe
//!   result is treated as alive, preserving the historical `Busy` -> exit
//!   behavior rather than risking a duplicate primary.

/// Claims the single-instance lock or forwards argv to the running primary.
pub fn Fn() -> ClaimOutcome {
	if IsDisabled::Fn() {
		return ClaimOutcome::Bypass;
	}

	let Args: Vec<OsString> = std::env::args_os().skip(1).collect();

	if Args.iter().any(|Each| IsQueryFlag::Fn(&Each.to_string_lossy())) {
		return ClaimOutcome::Bypass;
	}

	let Some(LockPath) = Lock::Path::Fn() else {
		return ClaimOutcome::Bypass;
	};

	if let Some(Parent) = LockPath.parent() {
		if let Err(Error) = std::fs::create_dir_all(Parent) {
			dev_log!(
				"lifecycle",
				"warn: [SingleInstance] lock directory creation failed for {}: {}",
				Parent.display(),
				Error
			);
		}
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

	let Token = Hosted::Identity::UUID::Mint();

	let ForwardArgs = Parse::Absolutize::Fn(&Args);

	// Upstream `--wait`: the launcher creates a temporary marker file and the
	// primary deletes it when the opened window closes (`whenDeleted`). A
	// forwarded launch needs the marker path in the request so the primary
	// knows which file to delete.
	let WaitRequested =
		crate::Binary::Host::SingleInstance::Wait::Requests_Wait(&ForwardArgs);

	for Attempt in 0..6 {
		match Lock::Read::Fn(&LockPath) {
			Ok(Existing) => {
				// A dead recorded PID proves the lockfile is stale even when
				// its old loopback port now accepts connections from an
				// unrelated process (which would otherwise surface as `Busy`
				// and make this launch exit as a phantom Secondary). Recover
				// before probing so we never connect to a recycled port.
				if !Lock::ProcessAlive::Fn(Existing.pid) {
					dev_log!(
						"lifecycle",
						"warn: [SingleInstance] Recorded primary pid={} is not \
						 running; removing stale lockfile {}",
						Existing.pid,
						LockPath.display()
					);

					Lock::RemoveIfMatches::Fn(&LockPath, &Existing);
				} else {
					let WaitMarker = match WaitRequested {
						true => crate::Binary::Host::SingleInstance::Wait::Create_Marker(),

						false => None,
					};

					match Forward::Send::Fn_With_Wait(
						Existing.port,
						&Existing.token,
						&ForwardArgs,
						WaitMarker.as_deref(),
					) {
						Ok(()) => {
							dev_log!(
								"lifecycle",
								"[SingleInstance] Forwarded argv to primary \
								 pid={} port={}",
								Existing.pid,
								Existing.port
							);

							return match WaitMarker {
								Some(Marker) => {
									ClaimOutcome::Secondary_Wait(
										Existing.port,
										vec![Marker],
									)
								},

								None => ClaimOutcome::Secondary,
							};
						},

						Err(SendFailure::Busy) => {
							if let Some(Marker) = &WaitMarker {
								crate::Binary::Host::SingleInstance::Wait::Delete_Marker(Marker);
							}

							// Re-probe after the wait: the primary may have
							// exited while this process awaited its
							// acknowledgement. `Busy` is only authoritative
							// while the recorded PID is still alive; otherwise
							// the port belongs to an unrelated process and the
							// lockfile is stale.
							match BusyRecovery(Lock::ProcessAlive::Fn(
								Existing.pid,
							)) {
								Recovery::Secondary => {
									dev_log!(
										"lifecycle",
										"warn: [SingleInstance] Primary pid={} \
										 did not acknowledge; exiting to avoid \
										 a duplicate instance",
										Existing.pid
									);

									return ClaimOutcome::Secondary;
								},

								Recovery::RecoverStale => {
									dev_log!(
										"lifecycle",
										"warn: [SingleInstance] Busy handshake \
										 but recorded primary pid={} is gone; \
										 removing stale lockfile {}",
										Existing.pid,
										LockPath.display()
									);

									Lock::RemoveIfMatches::Fn(
										&LockPath, &Existing,
									);
								},
							}
						},

						Err(SendFailure::Stale) => {
							if let Some(Marker) = &WaitMarker {
								crate::Binary::Host::SingleInstance::Wait::Delete_Marker(Marker);
							}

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
				}
			},

			Err(ReadFailure::Missing) => {
				match Lock::Publish::Fn(
					&LockPath,
					&Record {
						pid: std::process::id(),

						port: Port,

						token: Token.clone(),
					},
				) {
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

						return ClaimOutcome::Primary(Lock::Guard::LockGuard);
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

/// What to do after a `Busy` loopback handshake.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Recovery {
	/// Recorded primary is still alive: exit cleanly as a secondary.
	Secondary,

	/// Recorded primary is gone: remove the matching lockfile and retry.
	RecoverStale,
}

/// Maps a `Busy` handshake to a recovery action using PID liveness.
///
/// A live recorded PID preserves the historical `Secondary` exit (the primary
/// is simply slow to acknowledge). A dead PID means the recorded port is now
/// owned by an unrelated process, so the lockfile is stale and must be
/// recovered instead of exiting during boot.
fn BusyRecovery(PIDAlive: bool) -> Recovery {
	if PIDAlive { Recovery::Secondary } else { Recovery::RecoverStale }
}

#[cfg(test)]
mod Tests {
	use super::{BusyRecovery, Recovery};

	#[test]
	fn Busy_With_Live_PID_Stays_Secondary() {
		assert_eq!(BusyRecovery(true), Recovery::Secondary);
	}

	#[test]
	fn Busy_With_Dead_PID_Recovers_Stale_Lock() {
		assert_eq!(BusyRecovery(false), Recovery::RecoverStale);
	}
}

use std::{ffi::OsString, net::TcpListener, time::Duration};

use super::{
	ClaimOutcome::StartupClaimOutcome as ClaimOutcome,
	IsDisabled,
	IsQueryFlag,
};
use crate::{
	Binary::Host::{
		DeepLink::Parse,
		SingleInstance::{
			Forward,
			Forward::SendFailure::ForwardSendFailure as SendFailure,
			Listen,
			Lock,
			Lock::{
				ReadFailure::LockReadFailure as ReadFailure,
				Record::LockRecordRow as Record,
			},
		},
	},
	dev_log,
};
