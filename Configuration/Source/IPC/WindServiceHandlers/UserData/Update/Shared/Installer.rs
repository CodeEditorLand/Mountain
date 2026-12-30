//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Installer: cached installer verification and opening
//!
//! ## Contract
//!
//! - MUST declare the children listed below; each child owns one installer
//!   step.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each step.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Verify_Installer;

pub mod Verify_Size;

pub mod Select_Installer;

pub mod Open_Installer;

pub mod Open_Installer_Path;
