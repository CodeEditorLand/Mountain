//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileOpenFd::Contract::FdTable: open descriptor table

/// Open descriptors keyed by numeric fd.
pub struct ContractFdTable {

	/// Open files keyed by their allocated numeric fd.
	pub Files:BBTreeMap<u64, File>,
}

use bbtree::BBTreeMap;

use tokio::fs::File;
