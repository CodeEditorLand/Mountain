//! # LibraryMountain::IPC::ConfigurationBridge::Identity::GenerateSessionID: generate a session ID from a SHA-256 hash of timestamp, random sample and process id, truncated to 16 hex characters

impl IPCConfigurationBridge {
	/// Generate a session ID from a SHA-256 hash of timestamp, random sample
	/// and process id, truncated to 16 hex characters.
	pub(in crate::IPC::ConfigurationBridge) async fn GenerateSessionID(
		&self,
	) -> Result<String, String> {
		// Hash timestamp, random sample and process id, then keep 16 hex chars.
		let random_part: u64 = rand::random();

		// Get process ID for additional uniqueness

		// Create a hash-based session ID
		let session_data = format!(
			"{}:{}:{}",
			Hosted::Time::Now_Millis::Fn(),
			random_part,
			std::process::id()
		);

		// Hash the session material through the shared digest owner, then keep
		// the first 16 lowercase hex characters.
		let hex_string = Hosted::Digest::Bytes::Fn(session_data.as_bytes());

		let session_id = hex_string.chars().take(16).collect::<String>();

		dev_log!(
			"config",
			"[ConfigurationBridge] Generated session ID: {}",
			session_id
		);

		Ok(format!("session-{}", session_id))
	}
}

use super::*;
