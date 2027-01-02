//! # LibraryMountain::IPC::AdvancedFeatures::Features::Lifecycle::CloneFeatures: clone the shared handles for a spawned monitor task

impl AdvancedFeaturesFeatures {
	/// Clone the shared handles for a spawned monitor task.
	pub(in crate::IPC::AdvancedFeatures) fn CloneFeatures(&self) -> Self {
		Self {
			collaboration_sessions: self.collaboration_sessions.clone(),

			message_cache: self.message_cache.clone(),

			performance_stats: self.performance_stats.clone(),

			runtime: self.runtime.clone(),
		}
	}
}

use super::*;
