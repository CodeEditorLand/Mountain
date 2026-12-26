impl Struct {

	/// Builds the Wind file service from the runtime's reader and writer
	/// providers.
	///
	/// Returns `Ok` unconditionally.
	pub async fn GetFileService(&self) -> Result<WindFileService, String> {
		dev_log!("ipc", "[WindServiceAdapters] Getting Wind file service");

		Ok(WindFileService::new(
			{
				let Eliminated:Arc<dyn Reader::Trait> =
					self.runtime.Environment.Require();

				Eliminated
			},

			{
				let Eliminated:Arc<dyn Writer::Trait> =
					self.runtime.Environment.Require();

				Eliminated
			},
		))
	}
}

use super::*;
