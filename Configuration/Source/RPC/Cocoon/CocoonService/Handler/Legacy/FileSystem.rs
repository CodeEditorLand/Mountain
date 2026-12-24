//! # LibraryMountain::RPC::Cocoon::CocoonService::FileSystem: file-system handlers
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. `Stat` is retained because
//!   `Lower/Configuration/Source/TrackTest.rs` declares it as a Track
//!   derivation input and `Lower/Configuration/Source/Protocol/Stat.rs` reads
//!   it as the `CocoonRPC` realisation; the other ten file-system handlers were
//!   removed with the other unreachable typed handlers.
//!
//! ## Contract
//!
//! - Declares the `Stat` file-system `CocoonService` handler module.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns the operation.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// Reports path metadata (`is_file`, `is_directory`, `size`, `mtime`).
pub mod Stat;
