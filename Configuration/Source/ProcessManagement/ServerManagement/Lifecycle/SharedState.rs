//! # LibraryMountain::ProcessManagement::ServerManagement::Lifecycle::SharedState: shared process state
//!
//! ## Contract
//!
//! - `Const`: shared vanilla-server process state.
//!
//! ## Limits
//!
//! - Lazily initialized once; private to `ServerManagement`.

/// Shared vanilla-server process state.
pub(crate) static Const: Lazy<Arc<Mutex<ServerState::LifecycleServerState>>> =
	Lazy::new(|| {
		Arc::new(Mutex::new(ServerState::LifecycleServerState::default()))
	});

use std::sync::{Arc, Mutex};

use once_cell::sync::Lazy;

use super::ServerState;
