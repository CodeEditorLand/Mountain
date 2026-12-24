

/// Idle age, in seconds, after which a collaboration session is pruned.
pub(in crate::IPC::AdvancedFeatures::Model::Features) const Const:u64 = 300;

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
