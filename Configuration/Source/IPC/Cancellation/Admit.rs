//! # LibraryMountain::IPC::Cancellation::Admit: pre-dispatch gate
//!
//! ## Contract
//!
//! - `Fn(&AppHandle, Option<&str>, &str) -> Admission::Struct`: pre-dispatch
//!   gate; refuses when the id is already tombstoned by a `Cancel` that beat
//!   the request (the cancel-before-start race). Otherwise registers the
//!   request and returns its token, so the dispatch task can stop at its first
//!   boundary and the envelope can bind to the handler's internal id later.
//!
//! ## Limits
//!
//! - A poisoned cancel registry or an unmanaged `TauriIPCServer` degrades to
//!   admitting without the cancel-before-start check.
//! - Overflow at `InflightLimit::Const` clears the table with a warning.

/// Pre-dispatch gate.
///
/// Refuses when the id is already tombstoned by a `Cancel` that beat the
/// request (the cancel-before-start race). Otherwise registers the request and
/// returns its token, so the dispatch task can stop at its first boundary and
/// the envelope can bind to the handler's internal id later.
pub fn Fn(
	ApplicationHandle:&AppHandle,

	CorrelationID:Option<&str>,

	Command:&str,
) -> Admission::Struct {
	let ID =
		M!(Let_Some(CorrelationID.filter(|ID| !ID.trim().is_empty()), ID, {
			return Admission::Struct {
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
			return Admission::Struct {
				CorrelationID:Some(ID.to_string()),

				Token:None,

				Scope:None,

				Count:None,

				Refused:false,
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

				return Admission::Struct {
					CorrelationID:Some(ID.to_string()),

					Count:None,

					Refused:true,

					Scope:None,

					Token:None,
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

	if Server.inflight_count.load(Ordering::Acquire) >= InflightLimit::Const {
		dev_log!(
			"ipc",
			"warn: [Cancellation] in-flight registry reached {} entries - \
			 clearing to stay bounded",
			InflightLimit::Const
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
		InFlight::Struct {
			Bound:Arc::new(Mutex::new(Target::Enum::Unbound)),
			Cancelled:Token.clone(),
			Channel,
			Command:Command.to_string(),
		},
	);

	Server.inflight_count.fetch_add(1, Ordering::AcqRel);

	Admission::Struct {
		CorrelationID:Some(ID.to_string()),

		Count:Some(Server.inflight_count.clone()),

		Refused:false,

		Scope:Some((ID.to_string(), Registry)),

		Token:Some(Token),
	}
}

use std::sync::{
	Arc,
	Mutex,
	atomic::{AtomicBool, Ordering},
};

use tauri::{AppHandle, Manager};

use super::State::{
	Admission,
	ChannelOf,
	InFlight,
	InflightLimit,
	Target,
};

use crate::{
	IPC::TauriIPCServer::Server::TauriIPCServer::Struct as TauriIPCServer,
	dev_log,
};
