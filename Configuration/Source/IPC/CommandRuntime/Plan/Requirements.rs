//! # LibraryMountain::IPC::CommandRuntime::Plan::Requirements: descriptor rows as capability requirements
//!
//! ## Contract
//!
//! - `Fn::<S>()` returns one `Requirement` per descriptor row of slice `S`,
//!   pairing the row's `capability` with its declared `fallback` policy, in
//!   descriptor table order.
//!
//! ## Limits
//!
//! - Returns an owned `Vec` so callers and tests may adjust a copy before
//!   assembling a plan; the default plan builds it once.

/// Returns one capability requirement per compiled descriptor row.
pub fn Fn<S: Slice::Trait>() -> Vec<Reactor::Capability::Requirement::Requirement> {
	S::Descriptors()
		.iter()
		.map(|Descriptor| {
			Reactor::Capability::Requirement::Requirement::new(
				Descriptor.capability,
				Descriptor.fallback,
			)
		})
		.collect()
}

use super::super::Slice;