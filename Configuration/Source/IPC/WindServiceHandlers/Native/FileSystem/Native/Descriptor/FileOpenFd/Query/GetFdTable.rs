//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileOpenFd::Query::GetFdTable: process-global descriptor table
//!

use super::super::Contract::FdTable::Struct as FdTable;

/// Returns the process-global descriptor table, initialising it on first use.
pub(crate) fn Fn() -> &'static FdTable {
	super::super::State::FDTable::Static.get_or_init(|| super::super::Contract::FdTable::Struct { Files:bbtree::BBTreeMap::new() })
}
