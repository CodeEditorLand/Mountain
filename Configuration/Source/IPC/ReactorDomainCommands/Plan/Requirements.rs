//! # LibraryMountain::IPC::ReactorDomainCommands::Plan::Requirements: descriptor rows as capability requirements
//!
//! ## Contract
//!
//! - `Fn()` returns one `Requirement` per `Descriptor::All::Fn()` row, pairing
//!   the row's `capability` with its declared `fallback` policy, in descriptor
//!   table order.
//!
//! ## Limits
//!
//! - Returns an owned `Vec` so callers and tests may adjust a copy before
//!   assembling a plan; the default plan builds it once.

/// Returns one capability requirement per compiled descriptor row.
pub fn Fn() -> Vec<Reactor::Capability::Requirement> {

	super::super::Descriptor::All::Fn()
		.iter()
		.map(|Descriptor| {
			Reactor::Capability::Requirement::new(
				Descriptor.capability,

				Descriptor.fallback,
			)
		})
		.collect()
}
