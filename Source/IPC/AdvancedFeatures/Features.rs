//! `AdvancedFeatures` aggregator - holds the runtime handle,
//! cumulative `PerformanceStats::Struct`, the realtime
//! collaboration-session map, and the
//! `MessageCache::Struct`. Spawns three monitor tasks
//! (`monitor_performance`, `cleanup_cache`,
//! `monitor_collaboration_sessions`) on `start_monitoring`.
//! The 12-method impl is kept in one file - tightly-coupled
//! cluster.

use std::{
	collections::HashMap,
	sync::{Arc, Mutex},
	time::{Duration, SystemTime},
};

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
		Arc<Mutex<HashMap<String, CollaborationSession>>>,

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
				last_update:SystemTime::now()
					.duration_since(SystemTime::UNIX_EPOCH)
					.unwrap_or_default()
					.as_secs(),
				connection_uptime:0,
			})),

			collaboration_sessions:Arc::new(Mutex::new(HashMap::new())),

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
		let mut stats =
			self.performance_stats.lock().unwrap_or_else(|e| e.into_inner());

		stats.connection_uptime = SystemTime::now()
			.duration_since(SystemTime::UNIX_EPOCH)
			.unwrap_or_default()
			.as_secs()
			- stats.last_update;

		stats.last_update = SystemTime::now()
			.duration_since(SystemTime::UNIX_EPOCH)
			.unwrap_or_default()
			.as_secs();

		stats.clone()
	}

	async fn cleanup_cache(&self) {
		let mut interval = interval(Duration::from_secs(60));

		loop {
			interval.tick().await;

			let current_time = SystemTime::now()
				.duration_since(SystemTime::UNIX_EPOCH)
				.unwrap_or_default()
				.as_secs();

			let mut cache =
				self.message_cache.lock().unwrap_or_else(|e| e.into_inner());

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

			let current_time = SystemTime::now()
				.duration_since(SystemTime::UNIX_EPOCH)
				.unwrap_or_default()
				.as_secs();

			let ActiveSessions = PublishActiveSessions(
				&self.collaboration_sessions,
				current_time,
				|Event, Sessions| {
					self.runtime
						.Environment
						.ApplicationHandle
						.emit(Event, Sessions)
						.map_err(|e| e.to_string())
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

		let cached_message = CachedMessage {
			data,

			timestamp:SystemTime::now()
				.duration_since(SystemTime::UNIX_EPOCH)
				.unwrap_or_default()
				.as_secs(),

			ttl,
		};

		cache.cached_messages.insert(message_id.clone(), cached_message);

		cache.cache_size = cache.cached_messages.len();

		dev_log!("lifecycle", "Message cached: {}, TTL: {}s", message_id, ttl);

		Ok(())
	}

	pub async fn get_cached_message(
		&self,

		message_id:&str,
	) -> Option<serde_json::Value> {
		let mut cache =
			self.message_cache.lock().unwrap_or_else(|e| e.into_inner());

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
		let mut sessions = self.collaboration_sessions.lock().map_err(|e| {
			format!("Failed to access collaboration sessions: {}", e)
		})?;

		let session = CollaborationSession {
			session_id:session_id.clone(),

			participants:Vec::new(),

			active_documents:Vec::new(),

			last_activity:SystemTime::now()
				.duration_since(SystemTime::UNIX_EPOCH)
				.unwrap_or_default()
				.as_secs(),

			permissions,
		};

		sessions.insert(session_id, session);

		dev_log!("lifecycle", "Collaboration session created");

		Ok(())
	}

	pub async fn add_participant(
		&self,

		session_id:&str,

		participant:String,
	) -> Result<(), String> {
		let mut sessions = self.collaboration_sessions.lock().map_err(|e| {
			format!("Failed to access collaboration sessions: {}", e)
		})?;

		match sessions.get_mut(session_id) {
			Some(session) => {
				if !session.participants.contains(&participant) {
					session.participants.push(participant);

					session.last_activity = SystemTime::now()
						.duration_since(SystemTime::UNIX_EPOCH)
						.unwrap_or_default()
						.as_secs();

					dev_log!(
						"lifecycle",
						"Participant added to session: {}",
						session_id
					);
				}
			},

			None => {
				return Err(format!("Session not found: {}", session_id));
			},
		}

		Ok(())
	}

	pub async fn record_message_statistics(
		&self,

		sent:bool,

		processing_time_ms:u64,
	) {
		let mut stats =
			self.performance_stats.lock().unwrap_or_else(|e| e.into_inner());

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
		let mut stats =
			self.performance_stats.lock().unwrap_or_else(|e| e.into_inner());

		stats.error_count += 1;
	}

	pub async fn get_performance_stats(
		&self,
	) -> Result<PerformanceStats, String> {
		Ok(self.calculate_performance_stats().await)
	}

	pub async fn get_cache_stats(&self) -> Result<MessageCache, String> {
		let cache =
			self.message_cache.lock().unwrap_or_else(|e| e.into_inner());

		Ok(cache.clone())
	}

	pub async fn get_collaboration_sessions(
		&self,
	) -> Vec<CollaborationSession> {
		let sessions = self
			.collaboration_sessions
			.lock()
			.unwrap_or_else(|e| e.into_inner());

		sessions.values().cloned().collect()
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
const SESSION_IDLE_TIMEOUT_SECS:u64 = 300;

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
	Sessions:&Mutex<HashMap<String, CollaborationSession>>,

	CurrentTime:u64,

	Emit:F,
) -> Result<usize, String>
where
	F: Fn(&str, &[CollaborationSession]) -> Result<(), String>, {
	let (Active, Count):(Vec<CollaborationSession>, usize) = {
		let mut SessionsGuard =
			Sessions.lock().unwrap_or_else(|e| e.into_inner());

		SessionsGuard.retain(|_, Session| {
			CurrentTime - Session.last_activity < SESSION_IDLE_TIMEOUT_SECS
		});

		(SessionsGuard.values().cloned().collect(), SessionsGuard.len())
	};

	Emit("collaboration-sessions-update", &Active)?;

	Ok(Count)
}

#[cfg(test)]
mod Test {

	use std::{
		collections::HashMap,
		sync::{Arc, Mutex},
		time::Duration,
	};

	use super::PublishActiveSessions;
	use crate::IPC::AdvancedFeatures::{
		CollaborationPermissions::Struct as CollaborationPermissions,
		CollaborationSession::Struct as CollaborationSession,
	};

	/// An emit that holds the guard across the listener blocks forever, so the
	/// bound is what turns the hang into a failure instead of a stuck suite.
	const BOUND:Duration = Duration::from_secs(2);

	fn Sessions() -> Arc<Mutex<HashMap<String, CollaborationSession>>> {
		Arc::new(Mutex::new(HashMap::from([(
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
		)])))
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
					let Reentered = ListenerSessions
						.lock()
						.expect("collaboration sessions");

					let _ = Reentered.len();

					assert_eq!(Active.len(), 1);

					Ok(())
				},
			);

			let _ = Sender.send(Result);
		});

		let Count = tokio::time::timeout(BOUND, Receiver)
			.await
			.expect(
				"collaboration monitor held collaboration_sessions across emit",
			)
			.expect("collaboration monitor thread panicked")
			.expect("collaboration sessions emit failed");

		assert_eq!(Count, 1);

		assert_eq!(Observer.lock().expect("collaboration sessions").len(), 1);
	}
}
