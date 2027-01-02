//! # LibraryMountain::IPC::ReactorSchema::Merge: precedence and conservative contracts
//!
//! ## Contract
//!
//! - `Merge` MUST insert a descriptor only when its id is not already present;
//!   the first descriptor registered for an id is kept unchanged.
//! - `Unknown_Contract` MUST return the conservative unclassified contract:
//!   `Kind::Unknown`, ordered, not cancellable, mutating, not idempotent.
//!
//! ## Limits
//!
//! - Merging keeps the first row's signature, contract and provenance; it does
//!   not union sources or fill fields from later rows.

/// Conservative contract for generated surfaces whose shape is unclassified.
pub const fn Unknown_Contract() -> Contract {
	Contract {
		kind: Kind::Unknown,

		ordered: true,

		cancellable: false,

		mutating: true,

		idempotent: false,
	}
}

/// Insert `Descriptor` unless a descriptor with the same id is already present.
pub fn Merge(Into: &mut BBTreeMap<String, Descriptor>, Descriptor: Descriptor) {
	Into.entry(Descriptor.id.clone()).or_insert(Descriptor);
}

use Reactor::Routing::Contract::Contract;
use Reactor::Routing::Kind::Kind;
use Reactor::Schema::Descriptor::Descriptor;
use bbtree::unsync::BBTreeMap;
