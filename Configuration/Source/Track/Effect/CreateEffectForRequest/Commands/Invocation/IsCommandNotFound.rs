//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Commands::Invocation::IsCommandNotFound: command-not-found classifier
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true when the stringified
//!   `Error::Common::ErrorCommon::CommandNotFound` shape is seen.
//!
//! ## Limits
//!
//! - Matches the error text only; it does not inspect the error type.

/// True when the stringified `Error::Common::ErrorCommon::CommandNotFound` shape is
/// seen - the registry dead-end where the command id is unknown to Mountain.
/// Other execution errors (handler threw, IPC failure) MUST NOT trigger the
/// Cocoon fallback: the command was found and already ran.
pub(crate) fn Fn(Error:&str) -> bool {

	Error.starts_with("Command '") && Error.ends_with("' not found")
}
