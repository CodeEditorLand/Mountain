//! # Mountain::IPC::AdvancedFeatures::Features: advanced IPC state
//!
//! ## Contract
//!
//! - `Struct`: shared advanced-feature state holding the runtime handle, the
//!   cumulative `PerformanceStats`, the collaboration-session map and the
//!   `MessageCache`.
//! - `StartMonitoring() -> Result<(), String>`: spawns the three monitor tasks
//!   (`MonitorPerformance`, `CleanupCache`, `MonitorCollaborationSessions`) and
//!   returns `Ok(())`.
//! - `CacheMessage`, `GetCachedMessage`, `CreateCollaborationSession`,
//!   `AddParticipant`, `RecordMessageStatistics`, `RecordError`,
//!   `GetPerformanceStats`, `GetCacheStats`, `GetCollaborationSessions`: the
//!   aggregator surface over the cache, sessions and counters.
//! - Refuses an unknown session id in `AddParticipant` with `Err("Session not
//!   found: <SessionId>")` (mechanism: `Result` from the map `update`).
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
//! Cohesive mechanism: `Struct`, `SessionIdleTimeoutSeconds` and
//! `PublishActiveSessions` share the collaboration-session map; the const and
//! the free helper exist only for `MonitorCollaborationSessions`.

use std::{
	collections::HashMap,
	sync::{Arc, Mutex},
	time::{Duration, SystemTime},
};

use bbtree::BBTreeMap;
use tauri::Emitter;
use tokio::time::interval;

use crate::{
	IPC::AdvancedFeatures::{
		CachedMessage::Struct as CachedMessage,
		CollaborationPermissions::Struct as CollaborationPermissions,
		CollaborationSession::Struct as CollaborationSession,
		MessageCache::Struct as MessageCache,
		PerformanceStats::Struct as PerformanceStats,
	},
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Shared advanced-feature state; clones share the same maps and counters.
#[derive(Clone)]
pub struct Struct {
	/// Runtime handle used to emit Tauri events.
	pub(super) runtime:Arc<ApplicationRunTime>,

	/// Cumulative performance counters behind a mutex.
	pub(super) performance_stats:Arc<Mutex<PerformanceStats>>,

	/// Collaboration sessions keyed by session id.
	pub(super) collaboration_sessions:
		Arc<BBTreeMap<String, CollaborationSession>>,

	/// Message cache behind a mutex.
	pub(super) message_cache:Arc<Mutex<MessageCache>>,
}

impl Struct {
	/// Create the state with empty counters, an empty cache and an empty
	/// session map.
	pub fn new(runtime:Arc<ApplicationRunTime>) -> Self {
		dev_log!("lifecycle", "Initializing advanced IPC features");

		Self {
			collaboration_sessions:Arc::new(BBTreeMap::new()),

			message_cache:Arc::new(Mutex::new(MessageCache {
				cache_hits:0,
				cache_misses:0,
				cache_size:0,
				cached_messages:HashMap::new(),
			})),

			performance_stats:Arc::new(Mutex::new(PerformanceStats {
				average_processing_time_ms:0.0,
				connection_uptime:0,
				error_count:0,
				last_update:M!(Since(SystemTime::now())),
				peak_message_rate:0,
				total_messages_received:0,
				total_messages_sent:0,
			})),

			runtime,
		}
	}

	/// Spawn the performance, cache-cleanup and session monitors; returns
	/// `Ok(())` after spawning.
	pub async fn StartMonitoring(&self) -> Result<(), String> {
		dev_log!("lifecycle", "Starting advanced monitoring");

		let features1 = self.CloneFeatures();

		let features2 = self.CloneFeatures();

		let features3 = self.CloneFeatures();

		tokio::spawn(async move {
			features1.MonitorPerformance().await;
		});

		tokio::spawn(async move {
			features2.CleanupCache().await;
		});

		tokio::spawn(async move {
			features3.MonitorCollaborationSessions().await;
		});

		Ok(())
	}

	/// Emit `ipc-performance-stats` every 10 seconds; an emit failure is
	/// logged and the loop continues.
	async fn MonitorPerformance(&self) {
		let mut interval = interval(Duration::from_secs(10));

		loop {
			interval.tick().await;

			let stats = self.CalculatePerformanceStats().await;

			match self
				.runtime
				.Environment
				.ApplicationHandle
				.emit("ipc-performance-stats", &stats)
			{
				Err(e) => {
					dev_log!(
						"ipc",
						"error: [AdvancedFeatures] Failed to emit performance \
						 stats: {}",
						e
					);
				},

				Ok(_) => {},
			}

			dev_log!("lifecycle", "Performance stats updated");
		}
	}

	/// Set `connection_uptime` to the seconds since `last_update`, stamp
	/// `last_update` with now and return a clone of the stats.
	async fn CalculatePerformanceStats(&self) -> PerformanceStats {
		let mut stats = M!(Locked(self.performance_stats));

		stats.connection_uptime =
			M!(Since(SystemTime::now())) - stats.last_update;

		stats.last_update = M!(Since(SystemTime::now()));

		stats.clone()
	}

	/// Every 60 seconds, drop entries whose `timestamp + ttl` has passed and
	/// refresh `cache_size`.
	async fn CleanupCache(&self) {
		let mut interval = interval(Duration::from_secs(60));

		loop {
			interval.tick().await;

			let current_time = M!(Since(SystemTime::now()));

			let mut cache = M!(Locked(self.message_cache));

			cache.cached_messages.retain(|_, cached_message| {
				current_time < cached_message.timestamp + cached_message.ttl
			});

			cache.cache_size = cache.cached_messages.len();

			dev_log!(
				"lifecycle",
				"Cache cleaned, {} entries remaining",
				cache.cache_size
			);
		}
	}

	/// Every 30 seconds, prune idle sessions through `PublishActiveSessions`
	/// and log the active count; an emit failure is logged.
	async fn MonitorCollaborationSessions(&self) {
		let mut interval = interval(Duration::from_secs(30));

		loop {
			interval.tick().await;

			let current_time = M!(Since(SystemTime::now()));

			let ActiveSessions = PublishActiveSessions(
				&self.collaboration_sessions,
				current_time,
				|Event, Sessions| {
					M!(self.runtime
						.Environment
						.ApplicationHandle
						.emit(Event, Sessions)
						|> Text)
				},
			);

			match ActiveSessions {
				Ok(Count) => {
					dev_log!(
						"lifecycle",
						"Collaboration sessions monitored, {} active",
						Count
					);
				},

				Err(e) => {
					dev_log!(
						"ipc",
						"error: [AdvancedFeatures] Failed to emit \
						 collaboration sessions: {}",
						e
					);
				},
			}
		}
	}

	/// Insert or replace the cache entry under `message_id`, stamp it with now
	/// and refresh `cache_size`.
	///
	/// # Errors
	///
	/// Returns `Err("Failed to access message cache")` when the cache mutex is
	/// poisoned.
	pub async fn CacheMessage(
		&self,

		message_id:String,

		data:serde_json::Value,

		ttl:u64,
	) -> Result<(), String> {
		let mut cache = M!(self.message_cache.lock()
			|> Context("Failed to access message cache"))?;

		let cached_message =
			CachedMessage { data, timestamp:M!(Since(SystemTime::now())), ttl };

		cache.cached_messages.insert(message_id.clone(), cached_message);

		cache.cache_size = cache.cached_messages.len();

		dev_log!("lifecycle", "Message cached: {}, TTL: {}s", message_id, ttl);

		Ok(())
	}

	/// Return a clone of the payload cached under `message_id` and count a hit
	/// or a miss; `ttl` is not checked here.
	pub async fn GetCachedMessage(
		&self,

		message_id:&str,
	) -> Option<serde_json::Value> {
		let mut cache = M!(Locked(self.message_cache));

		let result = cache
			.cached_messages
			.get(message_id)
			.map(|cached_message| cached_message.data.clone());

		if result.is_some() {
			cache.cache_hits += 1;
		} else {
			cache.cache_misses += 1;
		}

		result
	}

	/// Insert a new session under `session_id` with empty participants and
	/// documents, `last_activity` set to now and the given permissions.
	pub async fn CreateCollaborationSession(
		&self,

		session_id:String,

		permissions:CollaborationPermissions,
	) -> Result<(), String> {
		let session = CollaborationSession {
			active_documents:Vec::new(),

			last_activity:M!(Since(SystemTime::now())),

			participants:Vec::new(),

			permissions,

			session_id:session_id.clone(),
		};

		let _ = self.collaboration_sessions.insert(session_id, session);

		dev_log!("lifecycle", "Collaboration session created");

		Ok(())
	}

	/// Add `participant` to `session_id` once (duplicates are ignored) and
	/// refresh `last_activity`.
	///
	/// # Errors
	///
	/// Returns `Err("Session not found: <SessionId>")` when the map has no
	/// entry for `session_id`.
	pub async fn AddParticipant(
		&self,

		session_id:&str,

		participant:String,
	) -> Result<(), String> {
		let Updated =
			self.collaboration_sessions.update(session_id, |_, session| {
				if !session.participants.contains(&participant) {
					session.participants.push(participant);

					session.last_activity = M!(Since(SystemTime::now()));

					dev_log!(
						"lifecycle",
						"Participant added to session: {}",
						session_id
					);
				}
			});

		if Updated.is_none() {
			return Err(format!("Session not found: {}", session_id));
		}

		Ok(())
	}

	/// Count one sent or received message and update the running mean
	/// processing time.
	pub async fn RecordMessageStatistics(
		&self,

		sent:bool,

		processing_time_ms:u64,
	) {
		let mut stats = M!(Locked(self.performance_stats));

		if sent {
			stats.total_messages_sent += 1;
		} else {
			stats.total_messages_received += 1;
		}

		let total_messages =
			stats.total_messages_sent + stats.total_messages_received;

		stats.average_processing_time_ms = (stats.average_processing_time_ms
			* (total_messages - 1) as f64
			+ processing_time_ms as f64)
			/ total_messages as f64;
	}

	/// Increment the cumulative error count.
	pub async fn RecordError(&self) {
		let mut stats = M!(Locked(self.performance_stats));

		stats.error_count += 1;
	}

	/// Return a refreshed clone of the performance stats.
	pub async fn GetPerformanceStats(
		&self,
	) -> Result<PerformanceStats, String> {
		Ok(self.CalculatePerformanceStats().await)
	}

	/// Return a clone of the message cache.
	pub async fn GetCacheStats(&self) -> Result<MessageCache, String> {
		let cache = M!(Locked(self.message_cache));

		Ok(cache.clone())
	}

	/// Return clones of every collaboration session in key order.
	pub async fn GetCollaborationSessions(&self) -> Vec<CollaborationSession> {
		self.collaboration_sessions
			.range_cloned::<String, _>(..)
			.map(|(_, Session)| Session)
			.collect()
	}

	/// Clone the shared handles for a spawned monitor task.
	pub(super) fn CloneFeatures(&self) -> Self {
		Self {
			collaboration_sessions:self.collaboration_sessions.clone(),

			message_cache:self.message_cache.clone(),

			performance_stats:self.performance_stats.clone(),

			runtime:self.runtime.clone(),
		}
	}
}

/// Idle age, in seconds, after which a collaboration session is pruned.
const SessionIdleTimeoutSeconds:u64 = 300;

/// Prunes sessions idle for `SessionIdleTimeoutSeconds` or more, then emits
/// `collaboration-sessions-update` with the survivors.
///
/// `Emit` is the sink, `(event, payload) -> result`;
/// `MonitorCollaborationSessions` passes the Tauri handle's `emit`, the tests
/// pass a listener that re-enters the map.
///
/// The map is a concurrent `BBTreeMap` and takes `&self` for mutation, so no
/// lock is held across `Emit`: Tauri delivers an event to Rust listeners on
/// the emitting thread, and a listener that reads `Sessions` there does not
/// deadlock against this function.
///
/// Returns the number of sessions still active, or the `Emit` error.
fn PublishActiveSessions<F>(
	Sessions:&BBTreeMap<String, CollaborationSession>,

	CurrentTime:u64,

	Emit:F,
) -> Result<usize, String>
where
	F: Fn(&str, &[CollaborationSession]) -> Result<(), String>, {
	let mut Stale:Vec<String> = Vec::new();

	let _ = Sessions.scan::<String, ()>(.., |Key, Session| {
		if !(CurrentTime - Session.last_activity < SessionIdleTimeoutSeconds) {
			Stale.push(Key.clone());
		}

		std::ops::ControlFlow::Continue(())
	});

	for Key in Stale {
		Sessions.remove(&Key);
	}

	let Active:Vec<CollaborationSession> = Sessions
		.range_cloned::<String, _>(..)
		.map(|(_, Session)| Session)
		.collect();

	let Count = Active.len();

	Emit("collaboration-sessions-update", &Active)?;

	Ok(Count)
}

/// Proves `PublishActiveSessions` completes when its emit listener re-enters
/// the session map; the wait is bounded so a block fails instead of hanging.
#[cfg(test)]
mod Test {
	use std::{sync::Arc, time::Duration};

	use bbtree::BBTreeMap;

	use super::PublishActiveSessions;
	use crate::IPC::AdvancedFeatures::{
		CollaborationPermissions::Struct as CollaborationPermissions,
		CollaborationSession::Struct as CollaborationSession,
	};

	/// Bound on the monitor thread's reply; a listener that blocked the emit
	/// would hit this instead of hanging the suite.
	const Bound:Duration = Duration::from_secs(2);

	/// Build a one-session map with `last_activity` set to 100.
	fn Sessions() -> Arc<BBTreeMap<String, CollaborationSession>> {
		let Sessions = Arc::new(BBTreeMap::new());

		let _ = Sessions.insert(
			"session-1".to_string(),
			CollaborationSession {
				active_documents:Vec::new(),
				last_activity:100,
				participants:vec!["alice".to_string()],
				permissions:CollaborationPermissions {
					can_comment:false,
					can_edit:true,
					can_share:false,
					can_view:true,
				},
				session_id:"session-1".to_string(),
			},
		);

		Sessions
	}

	/// The emit listener reads the session map on the emitting thread; the
	/// call still returns one active session within `Bound`.
	#[tokio::test]
	async fn collaboration_sessions_survive_a_listener_that_reenters_the_guard()
	{
		let Sessions = Sessions();

		let Observer = Arc::clone(&Sessions);

		let (Sender, Receiver) = tokio::sync::oneshot::channel();

		std::thread::spawn(move || {
			let ListenerSessions = Arc::clone(&Sessions);

			let Result = PublishActiveSessions(
				&Sessions,
				200,
				|_Event, Active:&[CollaborationSession]| {
					let _ = ListenerSessions.contains_key("session-1");

					assert_eq!(Active.len(), 1);

					Ok(())
				},
			);

			let _ = Sender.send(Result);
		});

		let Count = tokio::time::timeout(Bound, Receiver)
			.await
			.expect(
				"collaboration monitor held collaboration_sessions across emit",
			)
			.expect("collaboration monitor thread panicked")
			.expect("collaboration sessions emit failed");

		assert_eq!(Count, 1);

		assert!(Observer.contains_key("session-1"));
	}
}
