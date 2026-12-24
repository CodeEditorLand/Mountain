//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::State: process-local nativeHost state
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one state cell.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each cell.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Live_Toasts;

pub mod Lock_Map;

pub mod Window_Folder_Locations;

pub mod Window_Assignment_Contexts;
