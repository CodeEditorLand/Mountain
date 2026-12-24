//! # LibraryMountain::ProcessManagement::CocoonManagement::State::CocoonState: shared lifecycle state
//!
//! ## Contract
//!
//! - `Const`: shared Cocoon process lifecycle state behind a Tokio mutex.
//!
//! ## Limits
//!
//! - Lazily initialized once; shared by the lifecycle, health and launch
//!   modules.

use std::sync::Arc;

use once_cell::sync::Lazy;
use tokio::sync::Mutex;

use super::CocoonProcessState;

/// Shared Cocoon process lifecycle state behind a Tokio mutex.
pub(in super::super::super) static Const:Lazy<Arc<Mutex<CocoonProcessState::Struct>>> =
	Lazy::new(|| {
		Arc::new(Mutex::new(CocoonProcessState::Struct::default()))
	});
