//! # CreateEffectForRequest::LanguageFeatures::Support::Params: provider-call argument readers
//!
//! ## Contract
//!
//! - `ArgOf::Fn`: reads one positional argument with a `null` fallback.
//! - `ResourceOf::Fn`: reads the resource argument from the positional array
//!   or a named object.
//! - `PreviousResultIdOf::Fn`: reads an optional semantic-token previous result
//!   id as a string.
//! - `CancellationTokenOf::Fn`: extracts the cancellation token (renderer
//!   request id) from a `$provide*`/`$prepare*` wire.
//!
//! ## Limits
//!
//! - This router holds no logic; each child leaf owns one reader.

pub mod ArgOf;

pub mod ResourceOf;

pub mod PreviousResultIdOf;

pub mod CancellationTokenOf;
