//! # LibraryMountain::IPC::Cancellation::Consume: cancel in-flight request
//!
//! ## Contract
//!
//! - `Fn(&AppHandle, Channel, ID) -> bool`: envelope side: stop the in-flight
//!   handler named by `ID`, if there is one. Returns `true` when a request was
//!   in flight for this id (whether or not it had a cooperative stop), `false`
//!   when the cancel arrived for a request that already settled or never
//!   started, when the server is not managed, or when the channel does not
//!   match.
//!
//! ## Limits
//!
//! - A cancel scoped to another session must not stop this request; an empty
//!   channel on either side degrades to matching on the id alone.
//! - Fires the family cancel verb only for `Target::Enum::Search` and
//!   `Target::Enum::Git`; `Unbound` only logs.

/// Envelope side: stop the in-flight handler named by `ID`, if there is one.
///
/// Returns `true` when a request was in flight for this id (whether or not it
/// had a cooperative stop), `false` when the cancel arrived for a request that
/// already settled or never started, when the server is not managed, or when
/// the channel does not match.
pub async fn Fn(ApplicationHandle:&AppHandle, Channel:&str, ID:&str) -> bool {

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

		if Server
			.inflight_registry
			.read(ID, |_, Entry| {
				!Channel.is_empty()

					&& !Entry.Channel.is_empty()

					&& Entry.Channel != Channel
			})
			.unwrap_or(false)

		{
			return false;
		}

		Server.inflight_registry.remove(ID)
	};

	let Entry = M!(Let_Some(Entry, Entry, {
		return false;
	}));

	let _ = Server.inflight_count.try_update(
		Ordering::AcqRel,

		Ordering::Acquire,

		|N| Some(N.saturating_sub(1)),
	);

	// Cancel first: a handler that polls the scope sees the cancel even when
	// the family verb below is a no-op (unknown id, already exited).
	let _ = Entry.Cancelled.Cancel();

	let Target = match Entry.Bound.lock() {
		Ok(Guard) => Guard.clone(),

		Err(_) => Target::Enum::Unbound,
	};

	match Target {
		Target::Enum::Search(SearchID) => {
			let RunTime = ApplicationHandle
				.try_state::<Arc<ApplicationRunTime>>()
				.map(|State| State.inner().clone());

			match RunTime {
				Some(RunTime) => {
					let _ = crate::IPC::WindServiceHandlers::Editor::Search::SearchRouter::route(
						RunTime,

						Store::Foundation::Vocabulary::IPC::Search_Cancel,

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

		Target::Enum::Git(OperationID) => {
			let _ =
				crate::IPC::WindServiceHandlers::SourceControl::Git::Handle::HandleCancel::Fn(vec![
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

		Target::Enum::Unbound => {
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

use std::sync::{Arc, atomic::Ordering};

use serde_json::Value;

use tauri::{AppHandle, Manager};

use super::State::Target;

use crate::{
	IPC::TauriIPCServer::Server::TauriIPCServer::ServerTauriIPCServer as TauriIPCServer,
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
