//! # CreateEffectForRequest::Git: the git exec method
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true only for `$gitExec`.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect that runs `git` with the supplied args and
//!   working directory.
//! - `MUST` time out the git process after 30 seconds and return `exitCode`,
//!   `stdout` and `stderr` as JSON.
//! - Refuses any other method with `Matches::Fn == false` and `CreateEffect::Fn
//!   == None` (mechanism: exact equality and `match`).
//!
//! ## Limits
//!
//! - Does not treat a non-zero exit code as an error; it is reported in
//!   `exitCode`.
//! - Decodes stdout and stderr lossily as UTF-8 and does not accept binary
//!   output.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Git method predicate.
#[path = "Git/Matches.rs"]
pub mod Matches;

/// Git effect constructor.
#[path = "Git/CreateEffect.rs"]
pub mod CreateEffect;
