//! # LibraryMountain::IPC::WindServiceAdapters::WindServiceAdapter::GetEnvironmentService: builds the Wind environment service

impl WindServiceAdaptersWindServiceAdapter {
	/// Builds the Wind environment service.
	///
	/// Returns `Ok` unconditionally.
	pub async fn GetEnvironmentService(
		&self,
	) -> Result<WindEnvironmentService, String> {
		dev_log!(
			"ipc",
			"[WindServiceAdapters] Getting Wind environment service"
		);

		Ok(WindEnvironmentService::new())
	}
}

use super::*;
