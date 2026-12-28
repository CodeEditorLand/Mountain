//! # LibraryMountain::RPC::Cocoon::CocoonService::Handler: typed handler families
//!
//! ## Contract
//!
//! - Declares the `Legacy` and `Live` handler categories and re-exports each so
//!   `CocoonService::<Handler>` keeps naming every handler module directly.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the categories own the handlers.

/// Legacy (unreachable) typed handler modules.
pub mod Legacy;

/// Live typed handler modules.
pub mod Live;

pub use Legacy::*;

pub use Live::*;
