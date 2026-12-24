//! # LibraryMountain::RPC::Cocoon::CocoonService::Initialization: extension-host init handlers
//!
//! ## Contract
//!
//! - Declares `CancelOperation`, which serves the live `cancel_operation` RPC.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `CancelOperation` owns the live
//!   cancel handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// CancelOperation handler: cancels a pending operation by its cancellation
/// token.
pub mod CancelOperation;
