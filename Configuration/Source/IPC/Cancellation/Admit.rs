//! # LibraryMountain::IPC::Cancellation::Admit: pre-dispatch gate
//!
//! ## Contract
//!
//! - `Fn(&AppHandle, Option<&str>, &str) -> Admission::StateAdmission`:
//!   pre-dispatch gate; refuses when the id is already tombstoned by a `Cancel`
//!   that beat the request (the cancel-before-start race). Otherwise registers
//!   the request and returns its token, so the dispatch task can stop at its
//!   first boundary and the envelope can bind to the handler's internal id
//!   later.
//!
//! ## Limits
//!
//! - A poisoned cancel registry or an unmanaged `TauriIPCServer` degrades to
//!   admitting without the cancel-before-start check.
//! - Overflow at `InflightLimit::Const`: with `ReactorBestEffort` off the table
//!   is cleared with a warning (original behavior). With `ReactorBestEffort`
//!   on, `State::Eviction::Evict` reclaims stale entries first and only then
//!   the oldest live entries needed for one slot, never clearing live tokens
//!   wholesale; every eviction is counted and recorded as a bounded gap, and an
//!   insert failure admits the request without a cancel binding with a
//!   `degraded` outcome and gap.

/// Pre-dispatch gate.
///
/// Refuses when the id is already tombstoned by a `Cancel` that beat the
/// request (the cancel-before-start race). Otherwise registers the request and
/// returns its token, so the dispatch task can stop at its first boundary and
/// the envelope can bind to the handler's internal id later.
pub fn Fn(
	ApplicationHandle: &AppHandle,

	CorrelationID: Option<&str>,

	Command: &str,
) -> Admission::StateAdmission {
	let ID =
		M!(Let_Some(CorrelationID.filter(|ID| !ID.trim().is_empty()), ID, {
			return Admission::StateAdmission {
				CorrelationID: None,

				Token: None,

				Scope: None,

				Count: None,

				Refused: false,
			};
		}));

	let Server = M!(Let_Some(
		ApplicationHandle.try_state::<TauriIPCServer>(),
		Server,
		{
			// The server is registered before the first invoke in a live
			// app; a miss here means the command ran outside that path.
			// Degrade to uncorrelated rather than failing the call.
			return Admission::StateAdmission {
				CorrelationID: Some(ID.to_string()),

				Token: None,

				Scope: None,

				Count: None,

				Refused: false,
			};
		}
	));

	let Channel = ChannelOf::Fn(ID);

	// Cancel-before-start: the envelope already recorded this id.
	match Server.cancel_registry.lock() {
		Ok(Guard) => {
			if Guard.contains(&(Channel.clone(), ID.to_string())) {
				dev_log!(
					"ipc",
					"[Cancellation] refused {} - correlation id {} was \
					 cancelled before dispatch",
					Command,
					ID
				);

				return Admission::StateAdmission {
					CorrelationID: Some(ID.to_string()),

					Count: None,

					Refused: true,

					Scope: None,

					Token: None,
				};
			}
		},

		Err(Error) => {
			dev_log!(
				"ipc",
				"warn: [Cancellation] cancel registry poisoned ({}) - \
				 admitting {} without a cancel-before-start check",
				Error,
				Command
			);
		},
	}

	let Token = Cancellation::New();

	let Registry = Server.inflight_registry.clone();

	let AdmittedAt = Hosted::Time::Now_Millis::Fn();

	let Sequence = NEXT_SEQUENCE.fetch_add(1, Ordering::Relaxed);

	// The in-flight count is tracked on the server: counting a tree by
	// scanning it was O(in-flight) on every correlated request, and the
	// sync `bbtree::BBTreeMap` has no `len()`.

	if Server.inflight_count.load(Ordering::Acquire) >= InflightLimit::Const {
		#[cfg(feature = "ReactorBestEffort")]
		{
			let Report = super::State::Eviction::Evict(
				&Registry,
				&Server.inflight_count,
				InflightLimit::Const,
				AdmittedAt,
			);

			if Report.Removed() > 0 {
				super::State::Eviction::Diagnostics::Shared()
					.RecordEviction(&Report);

				dev_log!(
					"ipc",
					"warn: [Cancellation] in-flight registry reached {} entries \
					 - evicted {} stale and {} oldest live entries (new request \
					 keeps its token)",
					InflightLimit::Const,
					Report.StaleEvicted.len(),
					Report.LiveEvicted.len()
				);
			}
		}

		#[cfg(not(feature = "ReactorBestEffort"))]
		{
			dev_log!(
				"ipc",
				"warn: [Cancellation] in-flight registry reached {} entries - \
			 clearing to stay bounded",
				InflightLimit::Const
			);

			let mut Keys: Vec<String> = Vec::new();

			// swallow-policy: justified: in-memory map scan cannot fail; the
			// scan result is informational
			let _ = Registry.scan::<String, ()>(.., |Key, _| {
				Keys.push(Key.clone());

				std::ops::ControlFlow::Continue(())
			});

			for Key in Keys {
				Registry.remove(&Key);
			}

			Server.inflight_count.store(0, Ordering::Release);
		}
	}

	#[cfg(feature = "ReactorBestEffort")]
	let DiagnosticChannel = Channel.clone();

	let Entry = InFlight::StateInFlight {
		Bound: Arc::new(Mutex::new(Target::Enum::Unbound)),

		Cancelled: Token.clone(),

		Channel,

		Command: Command.to_string(),

		Sequence,

		AdmittedAt,
	};

	#[cfg(feature = "ReactorBestEffort")]
	let Registered = {
		let Diagnostics = super::State::Eviction::Diagnostics::Shared();

		match Registry.insert(ID.to_string(), Entry) {
			Ok(None) => {
				Server.inflight_count.fetch_add(1, Ordering::AcqRel);

				Diagnostics.RecordAdmitted();

				true
			},

			Ok(Some(Replaced)) => {
				// The duplicate id replaced an existing entry; the new
				// request keeps its token and the count is unchanged, while
				// the replaced request's lost cancel binding is recorded.
				Diagnostics.RecordReplaced(
					ID,
					Command,
					&DiagnosticChannel,
					&Replaced.Command,
				);

				true
			},

			Err(_) => {
				Diagnostics.RecordDegraded(
					ID,
					Command,
					&DiagnosticChannel,
					"in-flight table insert failed; request admitted without \
					 cancel binding",
				);

				false
			},
		}
	};

	#[cfg(not(feature = "ReactorBestEffort"))]
	let Registered = {
		// swallow-policy: justified: in-flight registry insert returns the
		// replaced entry; not a failure
		let _ = Registry.insert(ID.to_string(), Entry);

		Server.inflight_count.fetch_add(1, Ordering::AcqRel);

		true
	};

	if !Registered {
		return Admission::StateAdmission {
			CorrelationID: Some(ID.to_string()),

			Token: None,

			Scope: None,

			Count: None,

			Refused: false,
		};
	}

	Admission::StateAdmission {
		CorrelationID: Some(ID.to_string()),

		Count: Some(Server.inflight_count.clone()),

		Refused: false,

		Scope: Some((ID.to_string(), Registry)),

		Token: Some(Token),
	}
}

use std::sync::{
	Arc,
	Mutex,
	atomic::{AtomicU64, Ordering},
};

use Hosted::Time::Scope::Scope as Cancellation;
use tauri::{AppHandle, Manager};

use super::State::{Admission, ChannelOf, InFlight, InflightLimit, Target};
use crate::{
	IPC::TauriIPCServer::Server::TauriIPCServer::ServerTauriIPCServer as TauriIPCServer,
	dev_log,
};

/// Monotonic admission order used to pick the oldest live entries at the
/// ceiling under `ReactorBestEffort`.
static NEXT_SEQUENCE: AtomicU64 = AtomicU64::new(0);
