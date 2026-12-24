//! # LibraryMountain::Binary::Host::SingleInstance::Listen::Listener: stored listener
//!
//! ## Contract
//!
//! - `Static`: `OnceLock<Mutex<Option<TcpListener>>>` process-wide listener
//!   slot.
//!
//! ## Limits
//!
//! - Initialized lazily; stores at most one listener.

pub(super) static Static:OnceLock<Mutex<Option<TcpListener>>> =
	OnceLock::new();

use std::net::TcpListener;
use std::sync::OnceLock;

use parking_lot::Mutex;
