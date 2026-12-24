//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Commands: command registry handlers
//!
//! ## Contract
//!
//! - `MUST` expose the Wind command registry handlers through the two child
//!   atoms: `Execute` and `GetAll`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own execution and
//!   listing.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod Execute;

pub mod GetAll;
