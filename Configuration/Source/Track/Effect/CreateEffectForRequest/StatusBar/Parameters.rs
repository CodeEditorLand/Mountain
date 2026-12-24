//! # LibraryMountain::Track::Effect::CreateEffectForRequest::StatusBar::Parameters: status-bar request parameter helpers
//!
//! ## Contract
//!
//! - `EntryFromParameters::Fn(&Value) -> Result<Struct, String>`: builds the
//!   status-bar entry from either the object shape used by `$statusBar:set` or
//!   the positional MainThreadStatusBarShape.$setEntry arguments.
//! - `IDOf::Fn(&Value, &[&str]) -> String`: reads an entry or message id from
//!   the named field aliases on an object, or the first positional string, or
//!   a bare string; returns `""` when absent.
//!
//! ## Limits
//!
//! - `EntryFromParameters::Fn` refuses a missing `id` with `Err`; `IDOf::Fn`
//!   never fails and returns `""` when no alias matches.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Status-bar entry builder.
#[path = "Parameters/EntryFromParameters.rs"]
pub mod EntryFromParameters;

/// Status-bar identifier reader.
#[path = "Parameters/IDOf.rs"]
pub mod IDOf;
