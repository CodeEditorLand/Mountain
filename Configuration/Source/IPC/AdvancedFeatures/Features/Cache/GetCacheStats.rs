impl AdvancedFeaturesFeatures {

	/// Return a clone of the message cache.
	pub async fn GetCacheStats(&self) -> Result<MessageCache, String> {
		let cache = M!(Locked(self.message_cache));

		Ok(cache.clone())
	}
}

use super::*;
