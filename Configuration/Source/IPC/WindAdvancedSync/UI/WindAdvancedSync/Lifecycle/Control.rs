//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Lifecycle::Control: construction and task control
//!
//! Router for construction, initialization and task-control methods; each
//! child owns one method group.

use super::super::*;

#[path = "New.rs"]
pub mod New;

#[path = "Initialize.rs"]
pub mod Initialize;

#[path = "StartSyncTask.rs"]
pub mod StartSyncTask;

#[path = "StartPerformanceMonitoring.rs"]
pub mod StartPerformanceMonitoring;

#[path = "RegisterCommands.rs"]
pub mod RegisterCommands;

#[path = "CloneSync.rs"]
pub mod CloneSync;
