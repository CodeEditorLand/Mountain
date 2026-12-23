//! # LibraryMountain::Track::Projection: the derived dispatch model, expanded
//!
//! ## Contract
//!
//! - Includes the build-generated `Generated/Rest/TrackModel.rs` with
//!   `include!`; this file declares nothing of its own.
//! - `Build.rs` writes `TrackModel.rs` into `Configuration/Generated/Rest/`
//!   only when its bytes change.
//! - `MUST NOT` add handwritten definitions here; they would be a second source
//!   of truth for the generated table.
//!
//! ## Limits
//!
//! - Does not read a file at runtime; the model is emitted at build time.
//! - Nothing at this level: generated include; the generated file owns the
//!   dispatch order, decline conventions, predicates, registration table and
//!   findings.
//!
//! Generated: the body is `TrackModel.rs` from `Generated/Rest/TrackModel.rs`.
//! Because: the model is emitted at build time so the registration table has
//! one source of truth and nothing is opened when the binary runs.

include!("../../Generated/Rest/TrackModel.rs");
