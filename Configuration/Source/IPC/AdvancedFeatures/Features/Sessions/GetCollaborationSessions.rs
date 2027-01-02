//! # LibraryMountain::IPC::AdvancedFeatures::Features::Sessions::GetCollaborationSessions: return clones of every collaboration session in key order

impl AdvancedFeaturesFeatures {
	/// Return clones of every collaboration session in key order.
	pub async fn GetCollaborationSessions(&self) -> Vec<CollaborationSession> {
		self.collaboration_sessions
			.range_cloned::<String, _>(..)
			.map(|(_, Session)| Session)
			.collect()
	}
}

use super::*;
