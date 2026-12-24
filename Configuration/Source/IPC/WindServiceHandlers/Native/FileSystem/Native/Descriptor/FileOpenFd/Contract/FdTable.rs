//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileOpenFd::Contract::FdTable: open descriptor table
//!

use bbtree::BBTreeMap;
use tokio::fs::File;

/// Open descriptors keyed by numeric fd.
pub struct Struct {
	/// Open files keyed by their allocated numeric fd.
	pub Files:BBTreeMap<u64, File>,
}
