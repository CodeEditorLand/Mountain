//! # LibraryMountain::IPC::WindServiceAdapters::WindFileService::WriteFile: writes `content` to `path`, creating or overwriting the file

impl WindServiceAdaptersWindFileService {
	/// Writes `content` to `path`, creating or overwriting the file.
	///
	/// # Errors
	///
	/// Returns the writer's error stringified when the write fails.
	pub async fn WriteFile(
		&self,

		path: String,

		content: Vec<u8>,
	) -> Result<(), String> {
		self.writer
			.WriteFile(&PathBuf::from(path), content, true, true)
			.await
			.map_err(|e: Error_Common::ErrorCommon| e.to_string())
	}
}

use super::*;
