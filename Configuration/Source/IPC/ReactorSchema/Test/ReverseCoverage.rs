//! # LibraryMountain::IPC::ReactorSchema::Test::ReverseCoverage: every generated reverse route is covered
//!
//! ## Contract
//!
//! - Every `Reverse/` row of `Generated_Transport::Entries()` resolves under
//!   its manifest id (`Reverse/<Key>/<Request|Notification>`) with plane
//!   `ExtHostRpc`, mechanism `ExtHostRpc`, namespace = row `Shape.Name`, name =
//!   row `Handler.Wire`, provider = row `Proxy.ID`, no signature, no capability
//!   or fallback and source `Generated_Transport::Manifest`.
//! - `/Request` rows carry `Contract::Request()`; `/Notification` rows carry
//!   `Contract::Notification()`; no other suffix is generated.
//! - Every canonical descriptor with a `Reverse/` id or the reverse source is
//!   one generated reverse row: there are no extras, and no earlier source id
//!   is overwritten.
//! - Reverse ids record no routing provenance, so `ReactorParity::Catalog`
//!   keeps its inbound-only surface set.
//!
//! ## Limits
//!
//! - Manifest metadata only; no reverse dispatch is executed and payload
//!   shapes/signatures are not parsed.

use std::collections::BTreeSet;

use Reactor::{
	Routing::Contract,
	Schema::{Mechanism, Plane},
};

use crate::Generated_Transport;
use super::{
	super::{Canonical::Canonical, Reverse::Contract_Of},
	Support,
};

#[test]
fn Fn() {
	let Current = Canonical::Current();

	let Provenance = Canonical::Provenance();

	let Earlier = Support::Earlier_Than_Reverse();

	let mut Manifest_Ids:BTreeSet<String> = BTreeSet::new();

	let mut Requests = 0usize;

	let mut Notifications = 0usize;

	let mut New = 0usize;

	for Entry in Generated_Transport::Entries() {
		if !Entry.ID.starts_with("Reverse/") {
			continue;
		}

		let Id = Entry.ID.clone();

		assert!(
			Manifest_Ids.insert(Id.clone()),
			"duplicate reverse manifest id {Id}"
		);

		assert!(
			Id.ends_with("/Request") || Id.ends_with("/Notification"),
			"unexpected reverse id suffix {Id}"
		);

		let Descriptor = Current
			.find(&Id)
			.unwrap_or_else(|| panic!("missing reverse route {Id}"));

		if Earlier.contains(&Id) {
			// An earlier source would own the descriptor and the reverse row
			// would add nothing; the live manifest has no such collision.
			assert_ne!(Descriptor.source, "Generated_Transport::Manifest");

			continue;
		}

		New += 1;

		let Expected_Contract = if Id.ends_with("/Request") {
			Requests += 1;

			Contract::Request()
		} else {
			Notifications += 1;

			Contract::Notification()
		};

		assert_eq!(Descriptor.id, Id);

		assert_eq!(Descriptor.plane, Plane::ExtHostRpc);

		assert_eq!(Descriptor.mechanism, Mechanism::ExtHostRpc);

		assert_eq!(Descriptor.namespace, Entry.Shape.Name);

		assert_eq!(Descriptor.name, Entry.Handler.Wire);

		assert_eq!(Descriptor.contract, Expected_Contract);

		assert_eq!(Descriptor.contract, Contract_Of(&Id));

		let Proxy = Entry
			.Proxy
			.as_ref()
			.unwrap_or_else(|| panic!("reverse route {Id} has no proxy"));

		assert_eq!(Descriptor.provider, Proxy.ID);

		assert_eq!(Descriptor.source, "Generated_Transport::Manifest");

		assert!(Descriptor.signature.is_none());

		assert!(Descriptor.capability.is_none());

		assert!(Descriptor.fallback.is_none());

		assert_eq!(
			Provenance.get(&Id),
			None,
			"reverse route {Id} must not enter the routing catalog"
		);
	}

	assert_eq!(Manifest_Ids, Support::Reverse_Ids());

	assert!(!Manifest_Ids.is_empty());

	assert_eq!(Requests + Notifications, Manifest_Ids.len());

	assert!(Requests > 0);

	assert!(Notifications > 0);

	// No earlier source id is a reverse row id, so every reverse row adds one
	// descriptor.
	assert!(Earlier.is_disjoint(&Manifest_Ids));

	// No extras: every `Reverse/` descriptor is a generated manifest row and
	// the reverse source contributes exactly the generated rows.
	let mut Reverse_Descriptors = 0usize;

	for Descriptor in Current.iter() {
		if Descriptor.id.starts_with("Reverse/") {
			assert!(
				Manifest_Ids.contains(&Descriptor.id),
				"extra reverse descriptor {}",
				Descriptor.id
			);

			assert_eq!(Descriptor.source, "Generated_Transport::Manifest");

			Reverse_Descriptors += 1;
		} else {
			assert_ne!(Descriptor.source, "Generated_Transport::Manifest");
		}
	}

	assert_eq!(Reverse_Descriptors, Manifest_Ids.len());

	assert_eq!(Reverse_Descriptors, New);
}
