//! # LibraryMountain::ProcessManagement::InitializationData::Identity::SessionID: process session id
//!
//! ## Contract
//!
//! - `Fn() -> &'static str`: returns the process-wide session ID, generating it
//!   on first access.
//!
//! ## Limits
//!
//! - Generated once per process with `Uuid::new_v4`; cached for the lifetime of
//!   the process.

/// Returns the process-wide session ID, generating it on first access.
pub(crate) fn Fn() -> &'static str {

	super::SessionCache::Const.get_or_init(|| Uuid::new_v4().to_string())
}

use uuid::Uuid;
