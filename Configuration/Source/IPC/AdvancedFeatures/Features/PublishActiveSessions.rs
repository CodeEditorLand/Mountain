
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
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use crate::IPC::AdvancedFeatures::Features::SessionIdleTimeoutSeconds::Const as SessionIdleTimeoutSeconds;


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
pub(in crate::IPC::AdvancedFeatures::Features) fn Fn<F>(
	Sessions:&BBTreeMap<String, CollaborationSession>,

	CurrentTime:u64,

	Emit:F,
) -> Result<usize, String>
where
	F: Fn(&str, &[CollaborationSession]) -> Result<(), String>, {
	let mut Stale:Vec<String> = Vec::new();

	let _ = Sessions.scan::<String, ()>(.., |Key, Session| {
		if !(CurrentTime - Session.last_activity < SessionIdleTimeoutSeconds::Const) {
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

	Emit("collaboration-sessions-update", &Active)?;

	Ok(Active.len())
}
