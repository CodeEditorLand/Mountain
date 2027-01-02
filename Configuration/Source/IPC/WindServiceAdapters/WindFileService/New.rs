//! # LibraryMountain::IPC::WindServiceAdapters::WindFileService::New: creates a file service over `reader` and `writer`

impl WindServiceAdaptersWindFileService {
	/// Creates a file service over `reader` and `writer`.
	pub fn new(
		reader: Arc<dyn Reader::ContractReader>,

		writer: Arc<dyn Writer::ContractWriter>,
	) -> Self {
		Self { reader, writer }
	}
}

use super::*;
