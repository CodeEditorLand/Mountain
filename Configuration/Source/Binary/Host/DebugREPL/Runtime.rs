//! # LibraryMountain::Binary::Host::DebugREPL::Runtime: watcher ring and REPL server
//!
//! Router for the watcher ring, REPL form answerer and local listener; each
//! child owns one leaf.

/// Watcher ring accessor.
#[path = "Buffer.rs"]
pub mod Buffer;

/// Watcher ring capacity.
#[path = "Capacity.rs"]
pub mod Capacity;

/// Record one watcher line.
#[path = "Watch.rs"]
pub mod Watch;

/// Answer one declared REPL form.
#[path = "Answer.rs"]
pub mod Answer;

/// Serve one client connection.
#[path = "Serve.rs"]
pub mod Serve;

/// Start the local debug REPL.
#[path = "Install.rs"]
pub mod Install;
