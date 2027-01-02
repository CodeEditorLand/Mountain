//! # LibraryMountain::IPC::AdvancedFeatures::Features::Metrics: message statistics, error count and performance-stats commands

#[path = "Metrics/RecordMessageStatistics.rs"]
pub mod RecordMessageStatistics;

#[path = "Metrics/RecordError.rs"]
pub mod RecordError;

#[path = "Metrics/GetPerformanceStats.rs"]
pub mod GetPerformanceStats;

use super::*;
