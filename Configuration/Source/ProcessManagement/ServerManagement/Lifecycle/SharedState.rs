//! # LibraryMountain::ProcessManagement::ServerManagement::Lifecycle::SharedState: shared process state
//!
//! ## Contract
//!
//! - `Const`: shared vanilla-server process state.
//!
//! ## Limits
//!
//! - Lazily initialized once; private to `ServerManagement`.

use std::sync::{Arc, Mutex};

use once_cell::sync::Lazy;

use super::ServerState;

/// Shared vanilla-server process state.
pub(super) static Const:Lazy<Arc<Mutex<ServerState::Struct>>> =
	Lazy::new(|| Arc::new(Mutex::new(ServerState::Struct::default())));
