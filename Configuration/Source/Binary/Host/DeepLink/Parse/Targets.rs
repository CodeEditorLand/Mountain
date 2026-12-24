//! # LibraryMountain::Binary::Host::DeepLink::Parse::Targets: target extraction and argv splitting
//!
//! Router for the deep-link target type and the argv parsers; each child owns
//! one leaf.

/// One external target extracted from argv.
#[path = "Target.rs"]
pub mod Target;

/// The argv split consumed by `Entry::Parse::Run::Fn`.
#[path = "Outcome.rs"]
pub mod Outcome;

/// Split argv into clap arguments and deep-link targets.
#[path = "Split.rs"]
pub mod Split;

/// Parse argv forwarded by a second instance into targets.
#[path = "Forwarded.rs"]
pub mod Forwarded;

/// Classify one positional token as a target.
#[path = "Classify.rs"]
pub mod Classify;
