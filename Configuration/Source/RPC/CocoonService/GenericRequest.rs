//! # LibraryMountain::RPC::CocoonService::GenericRequest: request atoms
//!
//! ## Contract
//!
//! - Declares `Commands`, `Dispatcher`, `FileSystem`, `Secrets` and
//!   `WindowDialogs`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Commands`, `Dispatcher`,
//!   `FileSystem`, `Secrets` and `WindowDialogs` own request handling.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
pub mod Commands;

pub mod Dispatcher;

pub mod FileSystem;

pub mod Secrets;

pub mod WindowDialogs;
