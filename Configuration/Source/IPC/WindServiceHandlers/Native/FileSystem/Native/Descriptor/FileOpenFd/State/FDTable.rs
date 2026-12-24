//! # LibraryMountain::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileOpenFd::State::FDTable: process-global descriptor table cell
//!

use std::sync::OnceLock;

use super::super::Contract::FdTable;

/// Lazily initialised process-global descriptor table.
pub(in crate::IPC::WindServiceHandlers::Native::FileSystem::Native::Descriptor::FileOpenFd) static Static:OnceLock<FdTable::Struct> = OnceLock::new();
