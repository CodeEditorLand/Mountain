//! Cooperative cancellation for IPC requests.
//!
//! A request can outlive its caller: the renderer aborts, the user retypes a
//! query, a timeout fires. The wire carries the request's `CorrelationID` as a
//! sibling of `method`/`params` on `MountainIPCInvoke`, and a matching
//! `Cancel` envelope - `{CorrelationID, Kind:"Cancel", Type:"cancel"}` - on
//! `MountainIPCReceiveMessage`. This module is the seam between the two.
//!
//! Four calls, in order:
//!
//! 1. [`Admit`] - the pre-dispatch gate. It refuses a request whose id the
//!    envelope already tombstoned, otherwise registers the request and hands
//!    back the token the dispatch task polls at its first boundary.
//! 2. [`BindCurrent`] - called by a handler once it mints the internal id its
//!    own stop machinery is keyed by (search's `searchID`, git's
//!    `OperationID`). No handler signature changes: the correlation id and the
//!    registry travel in a task-local set by [`Scoped`].
//! 3. [`Consume`] - the envelope side. It takes the entry out and fires the
//!    family's *existing* cancel verb (`search:cancel`, `git:cancel`), so the
//!    stop path is the one the renderer already uses rather than a second
//!    implementation of it.
//! 4. [`Settle`] - removes the entry when the handler returns.
//!
//! Why a task-local rather than a parameter: the nine long-running operations
//! are reached through three routers and eight handler files. Threading a
//! `Cancellation` argument through them would edit every signature and every
//! call site for a value that only two of them consume. The task-local is set
//! once around the whole dispatch future, so [`BindCurrent`] finds it from
//! wherever the internal id is minted.
//!
//! Non-goal: this module does not abort a handler. Dropping the dispatch
//! future would skip the handler's own cleanup (`ActiveSearches::remove`,
//! `ClearPid`) and, for git, leave a stale pid that a later `git:cancel` could
//! SIGTERM after the OS recycles it. Cancellation therefore lands at the next
//! cooperative boundary and the handler runs its own release path.

use std::{
	collections::HashMap,
	sync::{
		Arc,
		Mutex,
		atomic::{AtomicBool, Ordering},
	},
};

use serde_json::Value;
use tauri::{AppHandle, Manager};

use crate::{
	IPC::TauriIPCServer::TauriIPCServer,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Hard ceiling on the in-flight table, mirroring the tombstone cap in
/// `TauriIPCServer/ReceiveMessage.rs`. Every entry is removed by [`Consume`] or
/// [`Settle`]; the cap only exists so a lost settle (a panic between dispatch
/// and return) cannot grow the table without bound. On overflow the table is
/// cleared with a warning - in-flight requests lose their cancel binding but
/// the IPC server keeps serving.
const INFLIGHT_LIMIT:usize = 4096;

/// What a `Cancel` envelope can act on. The id is the *internal* id the
/// family's own cancel verb already takes, not the correlation id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
	/// `search:cancel(searchID)` - flips the cooperative flag the ripgrep walk
	/// polls per entry and aborts the spawned search task.
	Search(u64),

	/// `git:cancel(operationID)` - looks the pid up in the shared process
	/// registry and SIGTERMs it (or `taskkill /T /F` on Windows).
	Git(String),

	/// Registered, but the handler has no cooperative stop: the cancel is
	/// recorded and lands when the handler returns.
	Unbound,
}

/// One admitted request, keyed by correlation id.
pub struct InFlight {
	/// Wire method that produced the request, kept for the cancel log line.
	pub Command:String,

	/// Session the id belongs to (`wind` / `sky`), derived from the id prefix
	/// the sender mints. Empty when the id does not carry a recognised prefix;
	/// an empty channel degrades the envelope's channel guard to id-only.
	pub Channel:String,

	/// Set by [`Consume`] before it fires the family verb, so a handler that
	/// polls the token sees the cancel even when the verb is a no-op.
	pub Cancelled:Arc<AtomicBool>,

	/// Filled by [`BindCurrent`] once the handler mints its internal id.
	pub Bound:Arc<Mutex<Target>>,
}

/// Correlation id -> admitted request. Cloned out of the managed IPC server so
/// a dispatch task can hold it without borrowing Tauri state across an await.
pub type Registry = Arc<Mutex<HashMap<String, InFlight>>>;

tokio::task_local! {

	// The admitted request's correlation id and the registry it lives in.
	// Set once by `Scoped` around the dispatch future; read by `BindCurrent`
	// from inside a handler.
	pub static CurrentRequest: (String, Registry);
}

/// What the gate decided for one invoke.
pub struct Admission {
	/// The id that arrived on the wire, normalised (blank ids become `None`).
	pub CorrelationID:Option<String>,

	/// Polled at the dispatch task's first boundary. `None` for an
	/// uncorrelated request or when the IPC server is not yet managed.
	pub Token:Option<Arc<AtomicBool>>,

	/// Scope for [`Scoped`]; `None` when nothing was registered.
	pub Scope:Option<(String, Registry)>,

	/// True when the envelope tombstoned this id before the request arrived -
	/// the caller must not dispatch.
	pub Refused:bool,
}

/// Derive the session a correlation id belongs to.
///
/// The sender mints `wind-<salt>-<n>` and `sky-<salt>-<n>`; the prefix is the
/// only channel marker available on the invoke path, which carries no channel
/// of its own. An unrecognised id yields `""`, which makes the envelope's
/// channel guard fall back to matching on the id alone.
fn ChannelOf(ID:&str) -> String {
	match ID.split('-').next() {
		Some("wind") => "wind".to_string(),

		Some("sky") => "sky".to_string(),

		_ => String::new(),
	}
}

/// Pre-dispatch gate.
///
/// Refuses when the id is already tombstoned by a `Cancel` that beat the
/// request (the cancel-before-start race). Otherwise registers the request and
/// returns its token, so the dispatch task can stop at its first boundary and
/// the envelope can bind to the handler's internal id later.
pub fn Admit(
	ApplicationHandle:&AppHandle,

	CorrelationID:Option<&str>,

	Command:&str,
) -> Admission {
	let Some(ID) = CorrelationID.filter(|ID| !ID.trim().is_empty()) else {
		return Admission {
			CorrelationID:None,

			Token:None,

			Scope:None,

			Refused:false,
		};
	};

	let Some(Server) = ApplicationHandle.try_state::<TauriIPCServer>() else {
		// The server is registered before the first invoke in a live app; a
		// miss here means the command ran outside that path. Degrade to
		// uncorrelated rather than failing the call.
		return Admission {
			CorrelationID:Some(ID.to_string()),

			Token:None,

			Scope:None,

			Refused:false,
		};
	};

	let Channel = ChannelOf(ID);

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

				return Admission {
					CorrelationID:Some(ID.to_string()),

					Token:None,

					Scope:None,

					Refused:true,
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

	let Token = Arc::new(AtomicBool::new(false));

	let Registry = Server.inflight_registry.clone();

	match Registry.lock() {
		Ok(mut Guard) => {
			if Guard.len() >= INFLIGHT_LIMIT {
				dev_log!(
					"ipc",
					"warn: [Cancellation] in-flight registry reached {} \
					 entries - clearing to stay bounded",
					INFLIGHT_LIMIT
				);

				Guard.clear();
			}

			Guard.insert(
				ID.to_string(),
				InFlight {
					Command:Command.to_string(),
					Channel,
					Cancelled:Token.clone(),
					Bound:Arc::new(Mutex::new(Target::Unbound)),
				},
			);
		},

		Err(Error) => {
			dev_log!(
				"ipc",
				"warn: [Cancellation] in-flight registry poisoned ({}) - {} \
				 cannot be cancelled mid-flight",
				Error,
				Command
			);

			return Admission {
				CorrelationID:Some(ID.to_string()),

				Token:None,

				Scope:None,

				Refused:false,
			};
		},
	}

	Admission {
		CorrelationID:Some(ID.to_string()),

		Token:Some(Token),

		Scope:Some((ID.to_string(), Registry)),

		Refused:false,
	}
}

/// True when the gate's token has been flipped - the dispatch task's first
/// boundary check.
pub fn IsCancelled(Token:&Option<Arc<AtomicBool>>) -> bool {
	Token.as_ref().map(|Token| Token.load(Ordering::SeqCst)).unwrap_or(false)
}

/// Run the dispatch future with the admitted request published to the
/// task-local. `None` (an uncorrelated request) runs the future untouched.
pub async fn Scoped<F>(
	Scope:Option<(String, Registry)>,

	Future:F,
) -> F::Output
where
	F: std::future::Future, {
	match Scope {
		Some((ID, Registry)) => {
			CurrentRequest.scope((ID, Registry), Future).await
		},

		None => Future.await,
	}
}

/// Publish the internal id a handler just minted, so a `Cancel` envelope
/// naming this request's correlation id can reach the family's own stop verb.
///
/// A no-op when the call did not arrive through a correlated invoke (gRPC
/// paths, the WebSocket tier, direct router tests) - there is no envelope that
/// could name it.
pub fn BindCurrent(Target:Target) {
	let Ok((ID, Registry)) = CurrentRequest
		.try_with(|(ID, Registry)| (ID.clone(), Registry.clone()))
	else {
		return;
	};

	// Clone the slot out first so the registry lock is never held while the
	// per-request lock is taken.
	let Slot = match Registry.lock() {
		Ok(Guard) => Guard.get(&ID).map(|Entry| Entry.Bound.clone()),

		Err(_) => None,
	};

	let Some(Slot) = Slot else {
		return;
	};

	match Slot.lock() {
		Ok(mut Guard) => {
			*Guard = Target;
		},

		Err(_) => {},
	}
}

/// Envelope side: stop the in-flight handler named by `ID`, if there is one.
///
/// Returns `true` when a request was in flight for this id (whether or not it
/// had a cooperative stop), `false` when the cancel arrived for a request that
/// already settled or never started.
pub async fn Consume(
	ApplicationHandle:&AppHandle,

	Channel:&str,

	ID:&str,
) -> bool {
	let Some(Server) = ApplicationHandle.try_state::<TauriIPCServer>() else {
		return false;
	};

	let Entry = {
		let Ok(mut Guard) = Server.inflight_registry.lock() else {
			return false;
		};

		// A cancel scoped to another session must not stop this request.
		// Both sides derive the channel the same way; an empty channel on
		// either side degrades to matching on the id alone.
		let Belongs = match Guard.get(ID) {
			Some(Entry) => {
				!Channel.is_empty()
					&& !Entry.Channel.is_empty()
					&& Entry.Channel != Channel
			},

			None => false,
		};

		match Belongs {
			true => return false,

			false => Guard.remove(ID),
		}
	};

	let Some(Entry) = Entry else {
		return false;
	};

	// Flip first: a handler that polls the token sees the cancel even when the
	// family verb below is a no-op (unknown id, already exited).
	Entry.Cancelled.store(true, Ordering::SeqCst);

	let Target = match Entry.Bound.lock() {
		Ok(Guard) => Guard.clone(),

		Err(_) => Target::Unbound,
	};

	match Target {
		Target::Search(SearchID) => {
			let RunTime = ApplicationHandle
				.try_state::<Arc<ApplicationRunTime>>()
				.map(|State| State.inner().clone());

			match RunTime {
				Some(RunTime) => {
					let _ = crate::IPC::WindServiceHandlers::Search::SearchRouter::route(
						RunTime,

						"search:cancel",

						vec![serde_json::json!(SearchID)],
					)
					.await;

					dev_log!(
						"search",
						"[Cancellation] {} → search:cancel id={} ({})",
						ID,
						SearchID,
						Entry.Command
					);
				},

				None => {},
			}
		},

		Target::Git(OperationID) => {
			let _ =
				crate::IPC::WindServiceHandlers::Git::HandleCancel::Fn(vec![
					Value::String(OperationID.clone()),
				])
				.await;

			dev_log!(
				"git",
				"[Cancellation] {} → git:cancel op={} ({})",
				ID,
				OperationID,
				Entry.Command
			);
		},

		Target::Unbound => {
			dev_log!(
				"ipc",
				"[Cancellation] {} flagged; {} has no cooperative stop - it \
				 will finish, its result is discarded",
				ID,
				Entry.Command
			);
		},
	}

	true
}

/// Remove the request from the in-flight table once the handler returned. Safe
/// to call after [`Consume`] already removed it.
pub fn Settle(Admission:&Admission) {
	let Some((ID, Registry)) = &Admission.Scope else {
		return;
	};

	match Registry.lock() {
		Ok(mut Guard) => {
			Guard.remove(ID);
		},

		Err(_) => {},
	}
}
