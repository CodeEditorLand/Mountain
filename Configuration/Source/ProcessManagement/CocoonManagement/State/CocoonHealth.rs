//! # LibraryMountain::ProcessManagement::CocoonManagement::State::CocoonHealth: shared health state
//!
//! ## Contract
//!
//! - `Const`: shared Cocoon health monitor state behind a Tokio mutex.
//!
//! ## Limits
//!
//! - Lazily initialized once; shared by the launch and health modules.

use std::sync::Arc;

use once_cell::sync::Lazy;
use tokio::sync::Mutex;

use crate::IPC::Common::HealthStatus::HealthMonitor::Struct as HealthMonitor;

/// Shared Cocoon health monitor state behind a Tokio mutex.
pub(in super::super::super) static Const:Lazy<Arc<Mutex<HealthMonitor>>> =
	Lazy::new(|| Arc::new(Mutex::new(HealthMonitor::new())));
