//! # LibraryMountain::IPC::AdvancedFeatures::Features::Sessions::CreateCollaborationSession: insert a new session under `session_id` with empty participants and documents, `last_activity` set to now and the given permissions

impl AdvancedFeaturesFeatures {
	/// Insert a new session under `session_id` with empty participants and
	/// documents, `last_activity` set to now and the given permissions.
	pub async fn CreateCollaborationSession(
		&self,

		session_id: String,

		permissions: CollaborationPermissions,
	) -> Result<(), String> {
		let session = CollaborationSession {
			active_documents: Vec::new(),

			last_activity: Hosted::Time::Now_Seconds::Fn(),

			participants: Vec::new(),

			permissions,

			session_id: session_id.clone(),
		};

		let _ = self.collaboration_sessions.insert(session_id, session);

		dev_log!("lifecycle", "Collaboration session created");

		Ok(())
	}
}

use super::*;
