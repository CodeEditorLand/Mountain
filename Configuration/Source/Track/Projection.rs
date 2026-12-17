//! # Track::Projection: the derived dispatch model, expanded
//!
//! ## What this is
//!
//! Generated Rust: the dispatch order, each domain's decline convention and
//! predicate, the language provider registration table, and the findings the
//! derivation could prove. `Build.rs` writes the file into `OUT_DIR`; this file
//! includes it and declares nothing of its own.
//!
//! ## Why it exists
//!
//! The registration table is the first thing this replaces: thirty-four
//! hand-maintained match arms become one generated lookup. Everything else here
//! is evidence - a query a test can make instead of reading four files.
//!
//! ## What it refuses
//!
//! - A handwritten definition: anything added here would be a second source of
//!   truth for the same table.
//! - A runtime file read: the model is emitted at build time, so nothing is
//!   opened when the binary runs.
//!
//! Generated: the body is `TrackModel.rs` from `Generated/TrackModel.rs`.

include!("../Generated/TrackModel.rs");
