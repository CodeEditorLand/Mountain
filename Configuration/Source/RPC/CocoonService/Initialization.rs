//! # LibraryMountain::RPC::CocoonService::Initialization: extension-host init handlers
//!
//! ## Contract
//!
//! - Declares `CancelOperation`, `InitExtensionHost` and `InitialHandshake`,
//!   one module per initialization RPC.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `CancelOperation`,
//!   `InitExtensionHost` and `InitialHandshake` own the handlers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// CancelOperation handler: cancels a pending operation by its cancellation
/// token.
pub mod CancelOperation;

/// InitExtensionHost handler: ingests workspace folders from the init payload.
pub mod InitExtensionHost;

/// InitialHandshake handler: acknowledges the extension-host ready ping.
pub mod InitialHandshake;
