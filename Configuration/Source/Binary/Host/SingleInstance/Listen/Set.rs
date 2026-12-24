//! # LibraryMountain::Binary::Host::SingleInstance::Listen::Set: publish listener and token
//!
//! ## Contract
//!
//! - `Fn(<Listener>, <Token>)`: stores the handshake token (first write wins)
//!   and the listener in the listener slot, replacing any previous listener.
//!
//! ## Limits
//!
//! - The token cannot be replaced once set.

use std::net::TcpListener;

use super::ListenerSlot;
use super::Token;

/// Stores the primary's listener and handshake token before `Start` spawns the
/// accept thread.
pub fn Fn(ListenerValue:TcpListener, TokenValue:String) {
	let _ = Token::Static.set(TokenValue);

	*ListenerSlot::Fn().lock() = Some(ListenerValue);
}
