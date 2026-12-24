//! # LibraryMountain::Binary::Host::SingleInstance::Lock::Io: lockfile record and I/O
//!
//! Router for the record shape, path resolution, read, atomic publish and
//! stale/malformed removal; each child owns one leaf.

/// The lockfile record published by the primary instance.
#[path = "Record.rs"]
pub mod Record;

/// Why the lockfile could not be read as a record.
#[path = "ReadFailure.rs"]
pub mod ReadFailure;

/// Per-user lockfile path resolution.
#[path = "Path.rs"]
pub mod Path;

/// Read and parse the lockfile record.
#[path = "Read.rs"]
pub mod Read;

/// Publish the lockfile atomically.
#[path = "Publish.rs"]
pub mod Publish;

/// Remove a stale lockfile matching an expected record.
#[path = "RemoveIfMatches.rs"]
pub mod RemoveIfMatches;

/// Remove a malformed lockfile.
#[path = "RemoveIfMalformed.rs"]
pub mod RemoveIfMalformed;
