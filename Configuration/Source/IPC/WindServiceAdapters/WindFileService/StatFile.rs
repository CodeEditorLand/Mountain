//! # LibraryMountain::IPC::WindServiceAdapters::WindFileService::StatFile: returns the stat result for `path` as JSON

impl WindServiceAdaptersWindFileService {
	/// Returns the stat result for `path` as JSON.
	///
	/// # Errors
	///
	/// Returns the reader's error stringified when the stat fails.
	pub async fn StatFile(
		&self,

		path: String,
	) -> Result<serde_json::Value, String> {
		Ok(json!(
			self.reader
				.StatFile(&PathBuf::from(path))
				.await
				.map_err(|e: Error_Common::ErrorCommon| e.to_string())?
		))
	}
}

use super::*;
