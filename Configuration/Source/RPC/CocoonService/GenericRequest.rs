//! # Mountain::RPC::CocoonService::GenericRequest: request atoms
//!
//! ## What this is
//!
//! Generic-request atom modules for `process_mountain_request`; it declares
//! `Commands`, `Dispatcher`, `FileSystem`, `Secrets` and `WindowDialogs` and
//! holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own request
//!   handling.
//! Schema index: this file declares its children and holds no definition of its
//! own.
pub mod Commands;

pub mod Dispatcher;

pub mod FileSystem;

pub mod Secrets;

pub mod WindowDialogs;
