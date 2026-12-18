//! # Mountain::IPC::Cancellation
//!
//! ## What this is
//!
//! Cooperative cancellation seam between `MountainIPCInvoke`'s `CorrelationID`
//! and a `Cancel` envelope: `Admit` (pre-dispatch gate + token), `BindCurrent`
//! (handler registers its internal id — `searchID`, git `OperationID` — via a
//! task-local set by `Scoped`), `Consume` (fires the family's existing cancel
//! verb) and `Settle`; in-flight table capped at 4096.
//!
//! ## What it refuses
//!
//! - Tombstoned correlation ids are refused at admission; a lost settle that
//!   overflows the table clears it with a warning; this module never aborts a
//!   handler — cancellation lands at the next cooperative boundary.

use std::sync::{
	Arc,
	Mutex,
	atomic::{AtomicBool, Ordering},
};

use bbtree::BBTreeMap;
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
const InflightLimit:usize = 4096;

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
pub type Registry = Arc<BBTreeMap<String, InFlight>>;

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

	/// The server's in-flight counter, decremented by [`Settle`] when the
	/// request leaves the table. `None` when nothing was registered.
	pub Count:Option<Arc<std::sync::atomic::AtomicUsize>>,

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
	let ID =
		M!(Let_Some(CorrelationID.filter(|ID| !ID.trim().is_empty()), ID, {
			return Admission {
				CorrelationID:None,

				Token:None,

				Scope:None,

				Count:None,

				Refused:false,
			};
		}));

	let Server = M!(Let_Some(
		ApplicationHandle.try_state::<TauriIPCServer>(),
		Server,
		{
			// The server is registered before the first invoke in a live
			// app; a miss here means the command ran outside that path.
			// Degrade to uncorrelated rather than failing the call.
			return Admission {
				CorrelationID:Some(ID.to_string()),

				Token:None,

				Scope:None,

				Count:None,

				Refused:false,
			};
		}
	));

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

					Count:None,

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

	// The in-flight count is tracked on the server: counting a tree by
	// scanning it was O(in-flight) on every correlated request, and the
	// sync `bbtree::BBTreeMap` has no `len()`.
	let InFlightCount = Server.inflight_count.load(Ordering::Acquire);

	if InFlightCount >= InflightLimit {
		dev_log!(
			"ipc",
			"warn: [Cancellation] in-flight registry reached {} entries - \
			 clearing to stay bounded",
			InflightLimit
		);

		let mut Keys:Vec<String> = Vec::new();

		let _ = Registry.scan::<String, ()>(.., |Key, _| {
			Keys.push(Key.clone());

			std::ops::ControlFlow::Continue(())
		});

		for Key in Keys {
			Registry.remove(&Key);
		}

		Server.inflight_count.store(0, Ordering::Release);
	}

	let _ = Registry.insert(
		ID.to_string(),
		InFlight {
			Command:Command.to_string(),
			Channel,
			Cancelled:Token.clone(),
			Bound:Arc::new(Mutex::new(Target::Unbound)),
		},
	);

	Server.inflight_count.fetch_add(1, Ordering::AcqRel);

	Admission {
		CorrelationID:Some(ID.to_string()),

		Token:Some(Token),

		Scope:Some((ID.to_string(), Registry)),

		Count:Some(Server.inflight_count.clone()),

		Refused:false,
	}
}

/// True when the gate's token has been flipped - the dispatch task's first
/// boundary check.
pub fn IsCancelled(Token:&Option<Arc<AtomicBool>>) -> bool {
	Token.as_ref().map(|Token| Token.load(Ordering::Acquire)).unwrap_or(false)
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

	// Clone the slot out first so the registry read is never held while the
	// per-request lock is taken.
	let Slot = Registry.read(&ID, |_, Entry| Entry.Bound.clone());

	let Slot = M!(Let_Some(Slot, Slot, {
		return;
	}));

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
	let Server = M!(Let_Some(
		ApplicationHandle.try_state::<TauriIPCServer>(),
		Server,
		{
			return false;
		}
	));

	let Entry = {
		// A cancel scoped to another session must not stop this request.
		// Both sides derive the channel the same way; an empty channel on
		// either side degrades to matching on the id alone.
		let Belongs = Server
			.inflight_registry
			.read(ID, |_, Entry| {
				!Channel.is_empty()
					&& !Entry.Channel.is_empty()
					&& Entry.Channel != Channel
			})
			.unwrap_or(false);

		if Belongs {
			return false;
		}

		Server.inflight_registry.remove(ID)
	};

	let Entry = M!(Let_Some(Entry, Entry, {
		return false;
	}));

	let _ = Server.inflight_count.fetch_update(
		Ordering::AcqRel,
		Ordering::Acquire,
		|N| Some(N.saturating_sub(1)),
	);

	// Flip first: a handler that polls the token sees the cancel even when the
	// family verb below is a no-op (unknown id, already exited).
	Entry.Cancelled.store(true, Ordering::Release);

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

						Store::Vocabulary::IPC::Search_Cancel,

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

	if Registry.remove(ID).is_some() {
		if let Some(Count) = &Admission.Count {
			let _ =
				Count.fetch_update(Ordering::AcqRel, Ordering::Acquire, |N| {
					Some(N.saturating_sub(1))
				});
		}
	}
}
