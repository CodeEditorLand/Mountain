//! # LibraryMountain::IPC::WindAdvancedSync::Operations::Tasks: setup and background task operations
//!
//! Router for setup and background task operations; each child owns one
//! operation.

#[path = "New.rs"]
pub mod New;

#[path = "StartPerformanceMonitoring.rs"]
pub mod StartPerformanceMonitoring;

#[path = "StartSyncTask.rs"]
pub mod StartSyncTask;
