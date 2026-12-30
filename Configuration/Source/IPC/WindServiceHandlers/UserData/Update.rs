//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update: update channel handler index
//!
//! ## Contract
//!
//! - `MUST` declare the update handler children `ApplySpecificUpdate`,
//!   `ApplyUpdate`, `CheckForUpdates`, `DownloadUpdate`, `GetInitialState`,
//!   `IsLatestVersion`, `QuitAndInstall` and private `Shared`.
//! - Each public child owns one `update:*` wire method; `Shared` holds the
//!   release-feed, update-cache, installer-verification and Air-client helpers
//!   they call.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the update
//!   behaviour and its wire methods.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ApplySpecificUpdate;

pub mod ApplyUpdate;

pub mod CheckForUpdates;

pub mod DownloadUpdate;

pub mod GetInitialState;

pub mod IsLatestVersion;

pub mod QuitAndInstall;

pub(crate) mod Shared;
