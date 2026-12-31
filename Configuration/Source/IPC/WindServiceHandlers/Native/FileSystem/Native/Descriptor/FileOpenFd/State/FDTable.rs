//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileOpenFd::State::FDTable: process-global descriptor table cell

/// Lazily initialised process-global descriptor table.
pub(in crate::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileOpenFd) static Static:OnceLock<FdTable::ContractFdTable> = OnceLock::new();

use std::sync::OnceLock;

use super::super::Contract::FdTable;
