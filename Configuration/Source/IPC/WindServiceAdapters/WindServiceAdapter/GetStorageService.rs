use super::*;

impl Struct {

	/// Builds the Wind storage service from the runtime's storage provider.
	///
	/// Returns `Ok` unconditionally.
	pub async fn GetStorageService(
		&self,
	) -> Result<WindStorageService, String> {
		dev_log!("ipc", "[WindServiceAdapters] Getting Wind storage service");

		Ok(WindStorageService::new({
			let Eliminated:Arc<dyn Storage::Provider::Trait> =
				self.runtime.Environment.Require();

			Eliminated
		}))
	}
}
