//! # LibraryMountain::Test::ReplSmoke::Support: shared REPL client helpers
//!
//! Line-based client for Mountain's in-process DebugREPL. Each child owns one
//! helper; the live tests compose them.

#[path = "Support/Endpoint.rs"]
pub mod Endpoint;

#[path = "Support/Connection.rs"]
pub mod Connection;

#[path = "Support/Connect.rs"]
pub mod Connect;

#[path = "Support/Require.rs"]
pub mod Require;

#[path = "Support/Timeout.rs"]
pub mod Timeout;

#[path = "Support/Reply.rs"]
pub mod Reply;
