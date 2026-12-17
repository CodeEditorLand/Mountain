//! # Mountain::IPC::WindServiceHandlers::Git::Shared::RunningProcesses
//!
//! ## What this is
//!
//! Returns the global PID registry used for cancel-by-`OperationID`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it exposes the shared registry by reference.

use bbtree::BBTreeMap;

pub fn Fn() -> &'static BBTreeMap<String, u32> { super::running_processes() }
