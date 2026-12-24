//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Process::HostMisc::Proxy: nativeHost proxy and registry atoms
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one proxy helper.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Read_Proxy_Config_With_Package;

pub mod Scutil_Proxy_Output;

pub mod Scutil_Proxy_Fields;

pub mod Proxy_Entries;

pub mod Resolve_Proxy_With_Package;

pub mod Reg_Query_Value;

pub mod Windows_Get_String_Reg_Key;
