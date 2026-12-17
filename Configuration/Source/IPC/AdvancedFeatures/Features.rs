//! # Mountain::IPC::AdvancedFeatures::Features
//!
//! ## What this is
//!
//! `AdvancedFeatures` aggregator: holds the runtime handle, cumulative
//! `PerformanceStats`, the realtime collaboration-session map and
//! `MessageCache`; `start_monitoring` spawns three monitor tasks
//! (`monitor_performance`, `cleanup_cache`, `monitor_collaboration_sessions`);
//! the 12-method impl stays in this file.
//!
//! ## What it refuses
//!
//! - Nothing at this level: unknown session ids return `None`.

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

#[derive(Clone)]
pub struct Struct {
	pub(super) runtime:Arc<ApplicationRunTime>,

	pub(super) performance_stats:Arc<Mutex<PerformanceStats>>,

	pub(super) collaboration_sessions:
		Arc<BBTreeMap<String, CollaborationSession>>,

	pub(super) message_cache:Arc<Mutex<MessageCache>>,
}

impl Struct {
	pub fn new(runtime:Arc<ApplicationRunTime>) -> Self {
		dev_log!("lifecycle", "Initializing advanced IPC features");

		Self {
			runtime,

			performance_stats:Arc::new(Mutex::new(PerformanceStats {
				total_messages_sent:0,
				total_messages_received:0,
				average_processing_time_ms:0.0,
				peak_message_rate:0,
				error_count:0,
				last_update:M!(Since(SystemTime::now())),
				connection_uptime:0,
			})),

			collaboration_sessions:Arc::new(BBTreeMap::new()),

			message_cache:Arc::new(Mutex::new(MessageCache {
				cached_messages:HashMap::new(),
				cache_hits:0,
				cache_misses:0,
				cache_size:0,
			})),
		}
	}

	pub async fn start_monitoring(&self) -> Result<(), String> {
		dev_log!("lifecycle", "Starting advanced monitoring");

		let features1 = self.clone_features();

		let features2 = self.clone_features();

		let features3 = self.clone_features();

		tokio::spawn(async move {
			features1.monitor_performance().await;
		});

		tokio::spawn(async move {
			features2.cleanup_cache().await;
		});

		tokio::spawn(async move {
			features3.monitor_collaboration_sessions().await;
		});

		Ok(())
	}

	async fn monitor_performance(&self) {
		let mut interval = interval(Duration::from_secs(10));

		loop {
			interval.tick().await;

			let stats = self.calculate_performance_stats().await;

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

	async fn calculate_performance_stats(&self) -> PerformanceStats {
		let mut stats = M!(Locked(self.performance_stats));

		stats.connection_uptime =
			M!(Since(SystemTime::now())) - stats.last_update;

		stats.last_update = M!(Since(SystemTime::now()));

		stats.clone()
	}

	async fn cleanup_cache(&self) {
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

	async fn monitor_collaboration_sessions(&self) {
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

	pub async fn cache_message(
		&self,

		message_id:String,

		data:serde_json::Value,

		ttl:u64,
	) -> Result<(), String> {
		let mut cache = self
			.message_cache
			.lock()
			.map_err(|e| format!("Failed to access message cache: {}", e))?;

		let cached_message =
			CachedMessage { data, timestamp:M!(Since(SystemTime::now())), ttl };

		cache.cached_messages.insert(message_id.clone(), cached_message);

		cache.cache_size = cache.cached_messages.len();

		dev_log!("lifecycle", "Message cached: {}, TTL: {}s", message_id, ttl);

		Ok(())
	}

	pub async fn get_cached_message(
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

	pub async fn create_collaboration_session(
		&self,

		session_id:String,

		permissions:CollaborationPermissions,
	) -> Result<(), String> {
		let session = CollaborationSession {
			session_id:session_id.clone(),

			participants:Vec::new(),

			active_documents:Vec::new(),

			last_activity:M!(Since(SystemTime::now())),

			permissions,
		};

		let _ = self.collaboration_sessions.insert(session_id, session);

		dev_log!("lifecycle", "Collaboration session created");

		Ok(())
	}

	pub async fn add_participant(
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

	pub async fn record_message_statistics(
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

	pub async fn record_error(&self) {
		let mut stats = M!(Locked(self.performance_stats));

		stats.error_count += 1;
	}

	pub async fn get_performance_stats(
		&self,
	) -> Result<PerformanceStats, String> {
		Ok(self.calculate_performance_stats().await)
	}

	pub async fn get_cache_stats(&self) -> Result<MessageCache, String> {
		let cache = M!(Locked(self.message_cache));

		Ok(cache.clone())
	}

	pub async fn get_collaboration_sessions(
		&self,
	) -> Vec<CollaborationSession> {
		self.collaboration_sessions
			.range_cloned::<String, _>(..)
			.map(|(_, Session)| Session)
			.collect()
	}

	pub(super) fn clone_features(&self) -> Self {
		Self {
			runtime:self.runtime.clone(),

			performance_stats:self.performance_stats.clone(),

			collaboration_sessions:self.collaboration_sessions.clone(),

			message_cache:self.message_cache.clone(),
		}
	}
}

/// Idle age, in seconds, after which a collaboration session is pruned.
const SessionIdleTimeoutSeconds:u64 = 300;

/// Prunes idle sessions, then emits `collaboration-sessions-update` with the
/// survivors.
///
/// `Emit` is the sink, `(event, payload) -> result`;
/// `monitor_collaboration_sessions` passes the Tauri handle's `emit`, the tests
/// pass a listener that re-enters the state.
///
/// The active list and the count the caller logs afterwards are both taken
/// while the guard is held, and the guard is dropped before `Emit` runs: Tauri
/// delivers an event to Rust listeners on the emitting thread, so a listener
/// that re-enters `collaboration_sessions` would otherwise deadlock against
/// this function's own guard.
///
/// Returns the number of sessions still active.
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

#[cfg(test)]
mod Test {

	use std::{sync::Arc, time::Duration};

	use bbtree::BBTreeMap;

	use super::PublishActiveSessions;
	use crate::IPC::AdvancedFeatures::{
		CollaborationPermissions::Struct as CollaborationPermissions,
		CollaborationSession::Struct as CollaborationSession,
	};

	/// An emit that holds the guard across the listener blocks forever, so the
	/// bound is what turns the hang into a failure instead of a stuck suite.
	const Bound:Duration = Duration::from_secs(2);

	fn Sessions() -> Arc<BBTreeMap<String, CollaborationSession>> {
		let Sessions = Arc::new(BBTreeMap::new());

		let _ = Sessions.insert(
			"session-1".to_string(),
			CollaborationSession {
				session_id:"session-1".to_string(),
				participants:vec!["alice".to_string()],
				active_documents:Vec::new(),
				last_activity:100,
				permissions:CollaborationPermissions {
					can_edit:true,
					can_view:true,
					can_comment:false,
					can_share:false,
				},
			},
		);

		Sessions
	}

	/// `collaboration-sessions-update` reaches the advanced-features surface,
	/// which reads `collaboration_sessions` to answer. Tauri delivers the event
	/// to listeners on the emitting thread, so the listener below runs inside
	/// `emit`; if the monitor still holds that guard, both wait forever.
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
