//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Window: nativeHost window atoms
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one window atom.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each atom.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Window_Key;

pub mod Window_Payload;

pub mod Set_Window_Folder_Location;

pub mod Set_Window_Assignment_Context;

pub mod Handle_Title_Double_Click;

pub mod Set_Window_Ignore_Mouse_Events;
