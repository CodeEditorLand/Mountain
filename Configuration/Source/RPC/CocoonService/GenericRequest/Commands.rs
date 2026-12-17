//! # Mountain::RPC::CocoonService::GenericRequest::Commands
//!
//! ## What this is
//!
//! Declaration file for the generic-request command handlers; it declares
//! `Execute`, `ExecuteCommand` and `UnregisterCommand` and holds no definition
//! of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   execution.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Execute;

pub mod ExecuteCommand;

pub mod UnregisterCommand;
