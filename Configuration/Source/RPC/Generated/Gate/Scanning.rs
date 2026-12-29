//! # LibraryMountain::RPC::Generated::Gate::Scanning: source scans
//!
//! ## Contract
//!
//! - Declares the gate scan children: `Rust_Files` and `Scan_Tree`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the scans.

/// Recursively collects every `*.rs` file under a directory.
mod Rust_Files;

/// Sums the silent-null scan over every `*.rs` under a source tree.
pub mod Scan_Tree;
