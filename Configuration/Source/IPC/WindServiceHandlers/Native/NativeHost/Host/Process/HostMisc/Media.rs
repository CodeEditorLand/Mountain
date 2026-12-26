//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Media: nativeHost media access and app windows
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one media helper.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Run_Osascript_Jxa;

pub mod Run_Osascript_AppleScript;

pub mod Mac_Media_Access_Status;

pub mod Windows_Media_Access_Status;

pub mod Get_Media_Access_Status;

pub mod Windows_App_Windows;

pub mod Get_App_Windows;
