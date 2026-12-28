//! # LibraryMountain::Track::Effect::CreateEffectForRequest::StatusBar::Parameters: status-bar request parameter helpers
//!
//! ## Contract
//!
//! - `IDOf::Fn(&Value, &[&str]) -> String`: reads an entry or message id from
//!   the named field aliases on an object, or the first positional string, or a
//!   bare string; returns `""` when absent.
//!
//! ## Limits
//!
//! - `IDOf::Fn` never fails and returns `""` when no alias matches.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Status-bar identifier reader.
#[path = "Parameters/IDOf.rs"]
pub mod IDOf;
