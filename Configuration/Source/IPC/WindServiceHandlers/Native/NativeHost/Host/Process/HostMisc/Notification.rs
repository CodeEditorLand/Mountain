//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Notification: nativeHost notifications
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one toast unit.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each unit.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Dispatch_Toast;

pub mod Show_Toast;

pub mod Clear_Toast;

pub mod Clear_Toasts;
