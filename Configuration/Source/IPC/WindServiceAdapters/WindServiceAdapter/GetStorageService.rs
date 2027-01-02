//! # LibraryMountain::IPC::WindServiceAdapters::WindServiceAdapter::GetStorageService: builds the Wind storage service from the runtime's storage provider

impl WindServiceAdaptersWindServiceAdapter {
	/// Builds the Wind storage service from the runtime's storage provider.
	///
	/// Returns `Ok` unconditionally.
	pub async fn GetStorageService(
		&self,
	) -> Result<WindStorageService, String> {
		dev_log!("ipc", "[WindServiceAdapters] Getting Wind storage service");

		Ok(WindStorageService::new({
			let Eliminated: Arc<dyn Storage::Provider::StorageProviderTrait> =
				self.runtime.Environment.Require();

			Eliminated
		}))
	}
}

use super::*;
