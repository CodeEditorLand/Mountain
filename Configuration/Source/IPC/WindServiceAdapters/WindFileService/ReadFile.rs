//! # LibraryMountain::IPC::WindServiceAdapters::WindFileService::ReadFile: reads the bytes of the file at `path`

impl WindServiceAdaptersWindFileService {
	/// Reads the bytes of the file at `path`.
	///
	/// # Errors
	///
	/// Returns the reader's error stringified when the read fails.
	pub async fn ReadFile(&self, path: String) -> Result<Vec<u8>, String> {
		M!(self.reader
			.ReadFile(&PathBuf::from(path))
			.await
			|> Text)
	}
}

use super::*;
