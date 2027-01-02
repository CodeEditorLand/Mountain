//! # LibraryMountain::IPC::AdvancedFeatures::Features::SessionIdleTimeoutSeconds: idle age, in seconds, after which a collaboration session is pruned

/// Idle age, in seconds, after which a collaboration session is pruned.
pub(in crate::IPC::AdvancedFeatures::Model::Features) const Const: u64 = 300;

use std::{
	sync::{Arc, Mutex},
	time::{Duration, SystemTime},
};

use tauri::Emitter;
use tokio::time::interval;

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
