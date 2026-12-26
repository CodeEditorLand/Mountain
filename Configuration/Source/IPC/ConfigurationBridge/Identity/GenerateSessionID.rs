impl Struct {

	/// Generate a session ID from a SHA-256 hash of timestamp, random sample
	/// and process id, truncated to 16 hex characters.
	pub(in crate::IPC::ConfigurationBridge) async fn GenerateSessionID(
		&self,
	) -> Result<String, String> {
		// Hash timestamp, random sample and process id, then keep 16 hex chars.
		let random_part:u64 = rand::random();

		// Get process ID for additional uniqueness

		// Create a hash-based session ID
		let session_data = format!(
			"{}:{}:{}",

			M!(SystemTime::now()
			.duration_since(UNIX_EPOCH)
			|> Map(|Each| Each.as_millis())
			|> Default),

			random_part,

			std::process::id()
		);

		let mut hasher = sha2::Sha256::new();

		hasher.update(session_data.as_bytes());

		// Convert to hex string and take first 16 characters. sha2 0.11
		// dropped the `LowerHex` impl from `Digest::finalize()`'s output
		// (now `hybrid_array::Array`); `hex::encode` produces the same
		// lowercase-hex string the old `format!("{:x}", ...)` emitted.
		let hex_string = hex::encode(hasher.finalize());

		let session_id = hex_string.chars().take(16).collect::<String>();

		dev_log!(
			"config",

			"[ConfigurationBridge] Generated session ID: {}",

			session_id
		);

		use std::time::{SystemTime, UNIX_EPOCH};

		Ok(format!("session-{}", session_id))
	}
}

use super::*;
