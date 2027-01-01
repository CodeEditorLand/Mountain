impl ServerTauriIPCServer {

	/// Returns the current connection flag.
	pub fn GetConnectionStatus(&self) -> Result<bool, String> {
		Ok(self.is_connected.load(Ordering::Acquire))
	}
}

use super::*;
