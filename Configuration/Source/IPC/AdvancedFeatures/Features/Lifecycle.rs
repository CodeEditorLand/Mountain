//! # LibraryMountain::IPC::AdvancedFeatures::Features::Lifecycle: lifecycle monitoring, performance-stats and cache-cleanup commands

#[path = "Lifecycle/New.rs"]
pub mod New;

#[path = "Lifecycle/StartMonitoring.rs"]
pub mod StartMonitoring;

#[path = "Lifecycle/MonitorPerformance.rs"]
pub mod MonitorPerformance;

#[path = "Lifecycle/CalculatePerformanceStats.rs"]
pub mod CalculatePerformanceStats;

#[path = "Lifecycle/CleanupCache.rs"]
pub mod CleanupCache;

#[path = "Lifecycle/MonitorCollaborationSessions.rs"]
pub mod MonitorCollaborationSessions;

#[path = "Lifecycle/CloneFeatures.rs"]
pub mod CloneFeatures;

use super::*;
