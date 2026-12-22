//! # LibraryMountain::RPC::CocoonService::GenericRequest::Commands
//!
//! ## Contract
//!
//! - Declares `Execute`, `ExecuteCommand` and `UnregisterCommand`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Execute`, `ExecuteCommand` and
//!   `UnregisterCommand` own execution.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Execute;

pub mod ExecuteCommand;

pub mod UnregisterCommand;
