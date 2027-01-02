//! # LibraryMountain::IPC::ReactorSchema::Test::ReverseCoverage: every generated reverse route is covered
//!
//! ## Contract
//!
//! - Every `Reverse` family row of `Generated_Transport_SurfaceDescriptor`
//!   resolves under its descriptor id (`<Shape>/<Member>` =
//!   `Reverse/<Key>/<Request|Notification>`) with plane `ExtHostRPC`, mechanism
//!   `ExtHostRPC`, namespace = row `Request`, name = the handler wire from
//!   `TypeSignature`, provider = row `Handle`, no signature, no capability or
//!   fallback and source `Generated_Transport_SurfaceDescriptor`.
//! - `/Request` rows carry `Contract::Request()`; `/Notification` rows carry
//!   `Contract::Notification()`; no other suffix is generated.
//! - Every canonical descriptor with a `Reverse/` id or the reverse source is
//!   one generated reverse row: there are no extras, and no earlier source id
//!   is overwritten.
//! - Reverse ids record no routing provenance, so `ReactorParity::Catalog`
//!   keeps its inbound-only endpoint set.
//!
//! ## Limits
//!
//! - Manifest metadata only; no reverse dispatch is executed and payload
//!   shapes/signatures are not parsed.

#[test]
fn Fn() {
	let Current = Canonical::Current();

	let Provenance = Canonical::Provenance();

	let Earlier = Support::Earlier_Than_Reverse();

	let mut Manifest_IDs: BBTreeSet<String> = BBTreeSet::new();

	let mut Requests = 0usize;

	let mut Notifications = 0usize;

	let mut New = 0usize;

	for Row in Generated_Transport_SurfaceDescriptor::By_Family("Reverse") {
		let ID = format!("{}/{}", Row.Body.Shape, Row.Body.Member);

		assert!(
			Manifest_IDs.insert(ID.clone()),
			"duplicate reverse manifest id {ID}"
		);

		assert!(
			ID.ends_with("/Request") || ID.ends_with("/Notification"),
			"unexpected reverse id suffix {ID}"
		);

		let Descriptor = Current
			.find(&ID)
			.unwrap_or_else(|| panic!("missing reverse route {ID}"));

		if Earlier.contains(&ID) {
			// An earlier source would own the descriptor and the reverse row
			// would add nothing; the live manifest has no such collision.
			assert_ne!(
				Descriptor.source,
				"Generated_Transport_SurfaceDescriptor"
			);

			continue;
		}

		New += 1;

		assert_eq!(Descriptor.id, ID);

		assert_eq!(Descriptor.plane, Plane::ExtHostRPC);

		assert_eq!(Descriptor.mechanism, Mechanism::ExtHostRPC);

		assert_eq!(Descriptor.namespace, Row.Body.Request);

		assert_eq!(Descriptor.name, Wire_Of(&Row));

		assert_eq!(
			Descriptor.contract,
			(if ID.ends_with("/Request") {
				Requests += 1;

				Contract::Request()
			} else {
				Notifications += 1;

				Contract::Notification()
			})
		);

		assert_eq!(Descriptor.contract, Contract_Of(&ID));

		assert_eq!(
			Descriptor.provider,
			match Row.Body.Handle.as_str() {
				"None" | "" => String::new(),

				Value => Value.to_string(),
			}
		);

		assert_eq!(Descriptor.source, "Generated_Transport_SurfaceDescriptor");

		assert!(Descriptor.signature.is_none());

		assert!(Descriptor.capability.is_none());

		assert!(Descriptor.fallback.is_none());

		assert_eq!(
			Provenance.get(&ID),
			None,
			"reverse route {ID} must not enter the routing catalog"
		);
	}

	assert_eq!(Manifest_IDs, Support::Reverse_IDs());

	assert!(!Manifest_IDs.is_empty());

	assert_eq!(Requests + Notifications, Manifest_IDs.len());

	assert!(Requests > 0);

	assert!(Notifications > 0);

	// No earlier source id is a reverse row id, so every reverse row adds one
	// descriptor.
	assert!(Earlier.is_disjoint(&Manifest_IDs));

	// No extras: every `Reverse/` descriptor is a generated manifest row and
	// the reverse source contributes exactly the generated rows.
	let mut Reverse_Descriptors = 0usize;

	for Descriptor in Current.iter() {
		if Descriptor.id.starts_with("Reverse/") {
			assert!(
				Manifest_IDs.contains(&Descriptor.id),
				"extra reverse descriptor {}",
				Descriptor.id
			);

			assert_eq!(
				Descriptor.source,
				"Generated_Transport_SurfaceDescriptor"
			);

			Reverse_Descriptors += 1;
		} else {
			assert_ne!(
				Descriptor.source,
				"Generated_Transport_SurfaceDescriptor"
			);
		}
	}

	assert_eq!(Reverse_Descriptors, Manifest_IDs.len());

	assert_eq!(Reverse_Descriptors, New);
}

use Reactor::Routing::Contract::Contract;
use Reactor::Schema::Mechanism::Mechanism;
use Reactor::Schema::Plane::Plane;
use bbtree::unsync::BBTreeSet;

use crate::Generated_Transport_SurfaceDescriptor;
use super::{
	super::{
		Canonical::Canonical,
		Reverse::{Contract_Of, Wire_Of},
	},
	Support,
};
