//! # Mountain::IPC::WindServiceHandlers::Commands: command registry handlers
//!
//! ## What this is
//!
//! Declaration file for the Wind command registry handlers; it declares
//! `Execute` and `GetAll` and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own
//!   execution and listing.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Execute;

pub mod GetAll;
