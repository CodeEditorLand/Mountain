//! # LibraryMountain::Shim::NativeBus::File: file-system handlers
//!
//! ## Contract
//!
//! - `Delete::Fn`, `Mkdir::Fn`, `Read::Fn`, `Readdir::Fn`, `Stat::Fn` and
//!   `Write::Fn` implement the `file:*` swallowed methods over `tokio::fs`.
//!
//! ## Limits
//!
//! - Declaration file; each child owns one operation.

pub mod Delete;

pub mod Mkdir;

pub mod Read;

pub mod Readdir;

pub mod Stat;

pub mod Write;
