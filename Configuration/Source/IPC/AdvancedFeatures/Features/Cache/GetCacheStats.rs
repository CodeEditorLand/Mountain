//! # LibraryMountain::IPC::AdvancedFeatures::Features::Cache::GetCacheStats: return a clone of the message cache

impl AdvancedFeaturesFeatures {
	/// Return a clone of the message cache.
	pub async fn GetCacheStats(&self) -> Result<MessageCache, String> {
		let cache = M!(Locked(self.message_cache));

		Ok(cache.clone())
	}
}

use super::*;
