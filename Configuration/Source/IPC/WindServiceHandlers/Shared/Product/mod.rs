//! # LibraryMountain::IPC::WindServiceHandlers::Shared::Product: product channel
//!
//! ## Contract
//!
//! - `MUST` declare `ProductRouter`, which owns the `product:*` channel
//!   handlers.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns the handlers.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod ProductRouter;
