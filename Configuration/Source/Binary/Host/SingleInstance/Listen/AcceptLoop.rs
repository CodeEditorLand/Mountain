//! # LibraryMountain::Binary::Host::SingleInstance::Listen::AcceptLoop: accept forwarded connections
//!
//! ## Contract
//!
//! - `Fn(<Listener>, <Token>)`: accepts forwarded connections sequentially and
//!   handles each through `Handle::Fn`; an accept error is logged and ends the
//!   loop.
//!
//! ## Limits
//!
//! - Single-threaded; no reconnect after the listener closes.

/// Accepts forwarded connections until the listener closes.
pub(super) fn Fn(ListenerValue:TcpListener, TokenValue:String) {

	for Stream in ListenerValue.incoming() {
		match Stream {
			Ok(Stream) => Handle::Fn(Stream, &TokenValue),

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

use std::net::TcpListener;

use super::Handle;

use crate::dev_log;
