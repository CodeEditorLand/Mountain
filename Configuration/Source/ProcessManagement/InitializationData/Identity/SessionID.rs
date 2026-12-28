//! # LibraryMountain::ProcessManagement::InitializationData::Identity::SessionID: process session id
//!
//! ## Contract
//!
//! - `Fn() -> &'static str`: returns the process-wide session ID, generating it
//!   on first access.
//!
//! ## Limits
//!
//! - Generated once per process with `Hosted::Identity::UUID::Mint`; cached for
//!   the lifetime of the process.

/// Returns the process-wide session ID, generating it on first access.
pub(crate) fn Fn() -> &'static str {

	super::SessionCache::Const.get_or_init(Hosted::Identity::UUID::Mint)
}
