//! # LibraryMountain::ExtensionManagement::Gallery::Transport: shared transport helpers
//!
//! ## Contract
//!
//! - `Client::Fn`: the one pooled HTTP client.
//! - `Unique_Counter::Const`, `Unique::Fn`: process-unique token for atomic
//!   download temp files.
//! - `Fetch_Version_Body::Fn`: fetches one explicit version's detail body.
//! - `Select_Compatible_Body::Fn`: selects the newest accepted version body.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.

/// The shared HTTP client.
pub mod Client;

/// Monotonic suffix for temporary cache files.
pub mod Unique_Counter;

/// A process-unique token for the atomic download temp file.
pub mod Unique;

/// Fetches one explicit version's detail body.
pub mod Fetch_Version_Body;

/// Selects the newest accepted version body.
pub mod Select_Compatible_Body;
