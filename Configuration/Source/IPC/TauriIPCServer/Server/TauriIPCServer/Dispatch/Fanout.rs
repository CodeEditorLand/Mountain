//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Dispatch::Fanout:
//! listener payload fanout for `IncomingMessage`
//!
//! ## Contract
//!
//! - `Fn` invokes every listener registered for the message's channel; the
//!   missing-channel notice is logged and listener errors are reported.
//! - Without `ReactorTauriFanout` each listener receives its own deep clone of
//!   the `serde_json::Value` payload while the listener read latch is held.
//! - With `ReactorTauriFanout` the payload is wrapped in one `Arc` shared by
//!   every listener, and callbacks run after the read latch is released, so a
//!   callback may register, remove or re-read listeners without deadlocking.
//!
//! ## Limits
//!
//! - A panicking callback is not caught; it unwinds through `Fn` as before.
//! - Under `ReactorTauriFanout` the callback list is copied before any callback
//!   runs, so a listener registered by a callback does not receive the message
//!   currently being fanned out.

/// Dispatches `Data` to the listeners registered for `Channel`.
///
/// Default path: each listener receives its own deep clone while the listener
/// read latch is held, and errors are logged inline as before.
#[cfg(not(feature = "ReactorTauriFanout"))]
pub(super) fn Fn(
	Listeners:&BBTreeMap<String, Vec<ListenerCallback>>,

	Channel:&str,

	Data:serde_json::Value,
) {
	if Listeners
		.read(Channel, |_, ChannelListeners| {
			for Callback in ChannelListeners {
				match Callback(Data.clone()) {
					Err(e) => {
						dev_log!(
							"ipc",
							"error: [TauriIPCServer] Error in listener for \
							 channel {}: {}",
							Channel,
							e
						);
					},

					Ok(_) => {},
				}
			}
		})
		.is_none()
	{
		dev_log!(
			"ipc",
			"[TauriIPCServer] No listeners found for channel: {}",
			Channel
		);
	}
}

/// Dispatches `Data` to the listeners registered for `Channel`, sharing one
/// `Arc` payload and invoking callbacks after releasing the read latch.
///
/// `ReportError` is called once per failing listener; a failure does not stop
/// later listeners.
#[cfg(feature = "ReactorTauriFanout")]
pub(super) fn Fn(
	Listeners:&BBTreeMap<String, Vec<ListenerCallback>>,

	Channel:&str,

	Data:serde_json::Value,

	mut ReportError:impl FnMut(String),
) {
	let Callbacks =
		Listeners.read(Channel, |_, ChannelListeners| ChannelListeners.clone());

	let Some(Callbacks) = Callbacks else {
		dev_log!(
			"ipc",
			"[TauriIPCServer] No listeners found for channel: {}",
			Channel
		);

		return;
	};

	let SharedData = Arc::new(Data);

	for Callback in Callbacks {
		if let Err(e) = Callback(Arc::clone(&SharedData)) {
			ReportError(e);
		}
	}
}

use super::*;
