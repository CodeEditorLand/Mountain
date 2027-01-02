//! # LibraryMountain::IPC::AdvancedFeatures::Features::Sessions::AddParticipant: add `participant` to `session_id` once (duplicates are ignored) and refresh `last_activity`

impl AdvancedFeaturesFeatures {
	/// Add `participant` to `session_id` once (duplicates are ignored) and
	/// refresh `last_activity`.
	///
	/// # Errors
	///
	/// Returns `Err("Session not found: <SessionID>")` when the map has no
	/// entry for `session_id`.
	pub async fn AddParticipant(
		&self,

		session_id: &str,

		participant: String,
	) -> Result<(), String> {
		if self
			.collaboration_sessions
			.update(session_id, |_, session| {
				if !session.participants.contains(&participant) {
					session.participants.push(participant);

					session.last_activity = Hosted::Time::Now_Seconds::Fn();

					dev_log!(
						"lifecycle",
						"Participant added to session: {}",
						session_id
					);
				}
			})
			.is_none()
		{
			return Err(format!("Session not found: {}", session_id));
		}

		Ok(())
	}
}

use super::*;
