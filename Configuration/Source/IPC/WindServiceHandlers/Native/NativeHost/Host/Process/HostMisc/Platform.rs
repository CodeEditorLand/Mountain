//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Platform: nativeHost platform toasts
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one platform
//!   helper.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Windows_Toast;

pub mod Linux_Toast;

pub mod Xml_Escape;

pub mod AppleScript_Escape;
