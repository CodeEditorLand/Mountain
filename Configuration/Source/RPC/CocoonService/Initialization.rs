//! # LibraryMountain::RPC::CocoonService::Initialization: extension-host init handlers
//!
//! ## Contract
//!
//! - Declares `CancelOperation`, `InitExtensionHost` and `InitialHandshake`.
//!   `CancelOperation` serves the live `cancel_operation` RPC;
//!   `InitExtensionHost` and `InitialHandshake` are legacy typed handlers with
//!   no RPC in `Vine.proto` and no live caller.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `CancelOperation` owns the live
//!   cancel handler, and `InitExtensionHost` and `InitialHandshake` are
//!   retained legacy reference only.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// CancelOperation handler: cancels a pending operation by its cancellation
/// token.
pub mod CancelOperation;

/// Legacy (unreachable) InitExtensionHost handler: ingests workspace folders
/// from the init payload.
pub mod InitExtensionHost;

/// Legacy (unreachable) InitialHandshake handler: acknowledges the
/// extension-host ready ping.
pub mod InitialHandshake;
