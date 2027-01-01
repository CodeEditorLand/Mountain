//! # LibraryMountain::Binary::Host::SingleInstance::Lock::Guard::ImplDrop: release on drop
//!
//! ## Contract
//!
//! - `Drop for Struct`: calls `Lock::Release::Fn` when the guard is dropped.
//!
//! ## Limits
//!
//! - Release errors are ignored by `Release::Fn`.

impl Drop for LockGuard {

	fn drop(&mut self) { Release::Fn(); }
}

use super::{super::Release, LockGuard};
