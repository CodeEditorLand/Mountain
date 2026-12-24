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

/// Shared Cocoon process lifecycle state behind a Tokio mutex.
pub(crate) static Const:Lazy<Arc<Mutex<CocoonProcessState::Struct>>> =
	Lazy::new(|| {
		Arc::new(Mutex::new(CocoonProcessState::Struct::default()))
	});

use std::sync::Arc;

use once_cell::sync::Lazy;
use tokio::sync::Mutex;

use super::CocoonProcessState;
