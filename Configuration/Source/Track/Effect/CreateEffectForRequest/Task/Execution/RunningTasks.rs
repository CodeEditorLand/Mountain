//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Execution::RunningTasks: live spawned-task map storage
//!
//! ## Contract
//!
//! - `Static`: process-wide map of live Mountain-spawned task processes (run id
//!   → OS pid), created on first use.
//!
//! ## Limits
//!
//! - Storage only; `RunningTaskMap::Fn` initializes and returns it.

/// Live Mountain-spawned task processes: run id → OS pid.
pub(super) static Static:OnceLock<Mutex<HashMap<u64, u32>>> = OnceLock::new();

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
