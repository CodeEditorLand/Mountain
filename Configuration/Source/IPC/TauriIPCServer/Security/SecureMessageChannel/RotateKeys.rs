impl SecuritySecureMessageChannel {

	/// Replaces both keys with a freshly generated pair.
	///
	/// # Errors
	/// Returns a string error when key generation fails.
	pub fn RotateKeys(&mut self) -> Result<(), String> {
		*self = Self::new()?;
		Ok(())
	}
}

use super::*;
