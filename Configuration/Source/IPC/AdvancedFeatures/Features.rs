//! # LibraryMountain::IPC::AdvancedFeatures::Features: advanced IPC state
//!
//! ## Contract
//!
//! - `AdvancedFeaturesFeatures`: shared advanced-feature state holding the
//!   runtime handle, the cumulative `PerformanceStats`, the
//!   collaboration-session map and the `MessageCache`.
//! - `StartMonitoring() -> Result<(), String>`: spawns the three monitor tasks
//!   (`MonitorPerformance`, `CleanupCache`, `MonitorCollaborationSessions`) and
//!   returns `Ok(())`.
//! - `CacheMessage`, `GetCachedMessage`, `CreateCollaborationSession`,
//!   `AddParticipant`, `RecordMessageStatistics`, `RecordError`,
//!   `GetPerformanceStats`, `GetCacheStats`, `GetCollaborationSessions`: the
//!   aggregator surface over the cache, sessions and counters.
//! - Refuses an unknown session id in `AddParticipant` with `Err("Session not
//!   found: <SessionID>")` (mechanism: `Result` from the map `update`).
//! - Refuses a poisoned cache mutex in `CacheMessage` with `Err("Failed to
//!   access message cache")` (mechanism: `Result` from `lock`).
//!
//! ## Limits
//!
//! - `peak_message_rate` is never updated here; it stays at its initial `0`.
//! - `CalculatePerformanceStats` writes `connection_uptime` as the seconds
//!   since the previous update, not a process lifetime.
//! - `GetCachedMessage` does not check `ttl`; an expired entry is still
//!   returned until `CleanupCache` removes it.
//! - `StartMonitoring` spawns detached tasks; a panicking monitor is not
//!   reported to the caller.
//!
//! Cohesive mechanism: `AdvancedFeaturesFeatures`,
//! `SessionIdleTimeoutSeconds::Const` and `PublishActiveSessions::Fn` share the
//! collaboration-session map; the const and the free helper exist only for
//! `MonitorCollaborationSessions`.

#[path = "Features/Lifecycle.rs"]
pub mod Lifecycle;

#[path = "Features/Cache.rs"]
pub mod Cache;

#[path = "Features/Sessions.rs"]
pub mod Sessions;

#[path = "Features/Metrics.rs"]
pub mod Metrics;

/// Shared advanced-feature state; clones share the same maps and counters.
#[derive(Clone)]
pub struct AdvancedFeaturesFeatures {
	/// Runtime handle used to emit Tauri events.
	pub(in crate::IPC::AdvancedFeatures) runtime: Arc<ApplicationRunTime>,

	/// Cumulative performance counters behind a mutex.
	pub(in crate::IPC::AdvancedFeatures) performance_stats:
		Arc<Mutex<PerformanceStats>>,

	/// Collaboration sessions keyed by session id.
	pub(in crate::IPC::AdvancedFeatures) collaboration_sessions:
		Arc<BBTreeMap<String, CollaborationSession>>,

	/// Message cache behind a mutex.
	pub(in crate::IPC::AdvancedFeatures) message_cache:
		Arc<Mutex<MessageCache>>,
}

#[path = "Features/SessionIdleTimeoutSeconds.rs"]
pub mod SessionIdleTimeoutSeconds;

#[path = "Features/PublishActiveSessions.rs"]
pub mod PublishActiveSessions;

#[path = "Features/Test.rs"]
pub mod Test;

use std::{
	sync::{Arc, Mutex},
	time::{Duration, SystemTime},
};

use bbtree::BBTreeMap;
use tauri::Emitter;

use crate::{
	IPC::AdvancedFeatures::{
		CachedMessage::AdvancedFeaturesCachedMessage as CachedMessage,
		CollaborationPermissions::AdvancedFeaturesCollaborationPermissions as CollaborationPermissions,
		CollaborationSession::AdvancedFeaturesCollaborationSession as CollaborationSession,
		MessageCache::AdvancedFeaturesMessageCache as MessageCache,
		PerformanceStats::AdvancedFeaturesPerformanceStats as PerformanceStats,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
