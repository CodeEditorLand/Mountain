//! # LibraryMountain::ExtensionManagement::Gallery::Transport: shared transport helpers
//!
//! ## Contract
//!
//! - `Client::Fn`: the one pooled HTTP client.
//! - `Unique_Counter::Const`, `Unique::Fn`: process-unique token for atomic
//!   download temp files.
//! - `Fetch_Version_Body::Fn`: fetches one explicit version's detail body.
//! - `Select_Compatible_Body::Fn`: selects the newest accepted version body.
//! - `Send_With_Retry::Fn`: bounded retry for gallery GET requests.
//! - `Registry_Version_Rows::Fn`: paged full version history lookup.
//! - `Detail_Tags::Fn`: one extension's lowercase detail tags.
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

/// Sends one gallery GET with bounded retry.
pub mod Send_With_Retry;

/// Finds an accepted version row in the paged registry history.
pub mod Registry_Version_Rows;

/// One extension's lowercase detail tags.
pub mod Detail_Tags;
