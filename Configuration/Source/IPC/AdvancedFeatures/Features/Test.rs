//! # LibraryMountain::IPC::AdvancedFeatures::Features::Test: proves `PublishActiveSessions` completes when its emit listener re-enters the session map; the wait is bounded so a block fails instead of

/// Proves `PublishActiveSessions` completes when its emit listener re-enters
/// the session map; the wait is bounded so a block fails instead of hanging.
#[cfg(test)]
mod Test {
	/// Bound on the monitor thread's reply; a listener that blocked the emit
	/// would hit this instead of hanging the suite.
	const Bound: Duration = Duration::from_secs(2);

	/// Build a one-session map with `last_activity` set to 100.
	fn Sessions() -> Arc<BBTreeMap<String, CollaborationSession>> {
		let Sessions = Arc::new(BBTreeMap::new());

		let _ = Sessions.insert(
			"session-1".to_string(),
			CollaborationSession {
				active_documents: Vec::new(),
				last_activity: 100,
				participants: vec!["alice".to_string()],
				permissions: CollaborationPermissions {
					can_comment: false,
					can_edit: true,
					can_share: false,
					can_view: true,
				},
				session_id: "session-1".to_string(),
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

			let _ = Sender.send(PublishActiveSessions(
				&Sessions,
				200,
				|_Event, Active: &[CollaborationSession]| {
					let _ = ListenerSessions.contains_key("session-1");

					assert_eq!(Active.len(), 1);

					Ok(())
				},
			));
		});

		assert_eq!(
			tokio::time::timeout(Bound, Receiver)
				.await
				.expect(
					"collaboration monitor held collaboration_sessions across \
					 emit",
				)
				.expect("collaboration monitor thread panicked")
				.expect("collaboration sessions emit failed"),
			1
		);

		assert!(Observer.contains_key("session-1"));
	}

	use std::{sync::Arc, time::Duration};

	use bbtree::BBTreeMap;

	use super::PublishActiveSessions;
	use crate::IPC::AdvancedFeatures::{
		CollaborationPermissions::AdvancedFeaturesCollaborationPermissions as CollaborationPermissions,
		CollaborationSession::AdvancedFeaturesCollaborationSession as CollaborationSession,
	};
}

use std::{
	sync::{Arc, Mutex},
	time::{Duration, SystemTime},
};

use bbtree::BBTreeMap;
use tauri::Emitter;
use tokio::time::interval;

use crate::{
	IPC::AdvancedFeatures::{
		CachedMessage::AdvancedFeaturesCachedMessage as CachedMessage,
		CollaborationPermissions::AdvancedFeaturesCollaborationPermissions as CollaborationPermissions,
		CollaborationSession::AdvancedFeaturesCollaborationSession as CollaborationSession,
		Features::PublishActiveSessions::Fn as PublishActiveSessions,
		MessageCache::AdvancedFeaturesMessageCache as MessageCache,
		PerformanceStats::AdvancedFeaturesPerformanceStats as PerformanceStats,
	},
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
