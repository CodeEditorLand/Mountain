//! # LibraryMountain::IPC::ReactorSchema::Test::RPCCoverage: every Generated RPC surface is covered
//!
//! ## Contract
//!
//! - Every `METHODS`, `DISPATCH`, `HANDLERS` and `GAPS` surface resolves in the
//!   canonical schema; surfaces not claimed by an earlier source are
//!   `ExtHostRPC` descriptors carrying the metadata of the first table that
//!   lists them, in `METHODS`, `DISPATCH`, `HANDLERS`, `GAPS` order, with no
//!   signature and the conservative unknown contract.
//! - The count of `ExtHostRPC` descriptors equals the number of generated
//!   surfaces not claimed by earlier sources plus the generated reverse
//!   transport rows not claimed by an earlier source or an RPC table.
//!
//! ## Limits
//!
//! - Row metadata only; no dispatch execution is exercised. Surfaces listed by
//!   several tables keep the first table's namespace, name, provider and
//!   source.

#[test]
fn Fn() {
	let Current = Canonical::Current();

	let Earlier = Support::Earlier_Than_RPC();

	// First table to list a surface owns its descriptor; later tables keep the
	// earlier row unchanged.
	let mut First: BBTreeMap<String, &'static str> = BBTreeMap::new();

	for Method in RPC::METHODS {
		First.entry(Method.Surface.to_string()).or_insert("METHODS");
	}

	for Dispatch in RPC::DISPATCH {
		First.entry(Dispatch.Surface.to_string()).or_insert("DISPATCH");
	}

	for Handler in RPC::HANDLERS {
		First.entry(Handler.Surface.to_string()).or_insert("HANDLERS");
	}

	for Gap in RPC::GAPS {
		First.entry(Gap.Surface.to_string()).or_insert("GAPS");
	}

	assert_eq!(
		First.keys().cloned().collect::<BBTreeSet<String>>(),
		Support::RPC_Surfaces()
	);

	assert!(!First.is_empty());

	let mut New = 0usize;

	for (Surface, Table) in &First {
		let Descriptor = Current
			.find(Surface)
			.unwrap_or_else(|| panic!("missing RPC surface {Surface}"));

		if Earlier.contains(Surface) {
			assert_ne!(Descriptor.mechanism, Mechanism::ExtHostRPC);

			continue;
		}

		New += 1;

		assert_eq!(Descriptor.id, *Surface);

		assert_eq!(Descriptor.mechanism, Mechanism::ExtHostRPC);

		assert!(Descriptor.signature.is_none());

		assert_eq!(Descriptor.contract, Unknown_Contract());

		Support::Assert_Unknown_Contract(Descriptor.contract);

		assert!(Descriptor.capability.is_none());

		assert!(Descriptor.fallback.is_none());

		match *Table {
			"METHODS" => {
				let Row = RPC::Find_Method(Surface)
					.unwrap_or_else(|| panic!("no METHODS row for {Surface}"));

				assert_eq!(Descriptor.plane, Side_Plane(Row.Side));

				assert_eq!(Descriptor.namespace, Row.Shape);

				assert_eq!(Descriptor.name, Row.Method);

				assert_eq!(Descriptor.provider, Row.Side);

				assert_eq!(Descriptor.source, "Generated::RPC::METHODS");
			},

			"DISPATCH" => {
				let Row = RPC::Find_Dispatch(Surface)
					.unwrap_or_else(|| panic!("no DISPATCH row for {Surface}"));

				assert_eq!(Descriptor.plane, Side_Plane(Shape_Side(Row.Shape)));

				assert_eq!(Descriptor.plane, Plane::RendererMain);

				assert_eq!(Descriptor.namespace, Row.Shape);

				assert_eq!(Descriptor.name, Row.Method);

				assert_eq!(Descriptor.provider, "MainThread");

				assert_eq!(Descriptor.source, "Generated::RPC::DISPATCH");
			},

			"HANDLERS" => {
				let Row = RPC::Find(Surface)
					.unwrap_or_else(|| panic!("no HANDLERS row for {Surface}"));

				assert_eq!(Descriptor.plane, Side_Plane(Row.Side));

				assert_eq!(Descriptor.namespace, Row.Shape);

				assert_eq!(Descriptor.name, Row.Shape);

				assert_eq!(Descriptor.provider, Row.Provider);

				assert_eq!(Descriptor.source, "Generated::RPC::HANDLERS");
			},

			"GAPS" => {
				let Row = RPC::Find_Gap(Surface)
					.unwrap_or_else(|| panic!("no GAPS row for {Surface}"));

				assert_eq!(Descriptor.plane, Side_Plane(Shape_Side(Row.Shape)));

				assert_eq!(Descriptor.plane, Plane::RendererMain);

				assert_eq!(Descriptor.namespace, Row.Shape);

				assert_eq!(Descriptor.name, Row.Shape);

				assert_eq!(Descriptor.provider, "");

				assert_eq!(Descriptor.source, "Generated::RPC::GAPS");
			},

			Other => panic!("unexpected RPC table {Other}"),
		}
	}

	// Reverse transport rows share the `ExtHostRPC` mechanism but have their
	// own `Reverse/` ids; count only those not claimed by an earlier source or
	// an RPC table.
	let Reverse_New = Support::Reverse_IDs()
		.iter()
		.filter(|ID| !Earlier.contains(*ID) && !First.contains_key(*ID))
		.count();

	assert_eq!(
		Current.by_mechanism(Mechanism::ExtHostRPC).count(),
		New + Reverse_New
	);
}

use Reactor::Schema::Mechanism::Mechanism;
use Reactor::Schema::Plane::Plane;
use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::Generated::RPC;
use super::{
	super::{
		Canonical::Canonical,
		Merge::Unknown_Contract,
		RPC::{Shape_Side, Side_Plane},
	},
	Support,
};
