//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch: shared channel plumbing
//!
//! ## Contract
//!
//! - `MUST` declare the channel-argument helpers (`Arguments`), the checksum
//!   channel (`Checksum`), the command registry handlers (`Commands`) and the
//!   boot-time event replay (`Sky`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Shared channel-argument helpers (`Text`, `Id_Of`, `Name_Of`).
pub mod Arguments;

/// Checksum channel (`checksum:checksum` → SHA-256 hex).
pub mod Checksum;

pub mod Commands;

pub mod Sky;
