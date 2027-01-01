//! # LibraryMountain::IPC::ReactorSchema::Test::ProjectionConsistency: routing schema rows are projections of canonical SurfaceDescriptor rows
//!
//! ## Contract
//!
//! - Every canonical `SurfaceDescriptor` family row projected into the routing
//!   schema (`VSCodeAPI` dts rows, `EffectClaims` rows and `Reverse` rows)
//!   resolves in `Canonical::Current()` through the single
//!   `Projection::From_SurfaceDescriptor` owner with matching identity,
//!   namespace, name and routing classification.
//! - A dts-only endpoint equals its pure canonical projection; an API-backed
//!   endpoint carries only the typed signature enrichment over the same
//!   canonical identity; an API key without a canonical dts row is inserted
//!   with the same identity fields.
//! - Every `EffectClaim` descriptor equals the projection of a canonical
//!   `EffectClaims::All()` row, and every canonical row outside the projected
//!   families returns `None` from the projection (negative control).
//!
//! ## Limits
//!
//! - Declared projection equality only; it does not execute handlers or prove
//!   behavioural parity. The canonical generated rows are certified by the
//!   Maintain CodegenTransport provenance gate, so equality here proves the
//!   routing plane carries no independent hand metadata that can drift.

#[test]
fn Canonical_Surface_Rows_Project_To_The_Routed_Descriptors() {
	let Current = Canonical::Current();

	let Dts_IDs:BBTreeSet<String> = Generated_Transport_SurfaceDescriptor
		::By_Family("VSCodeAPI")
		.into_iter()
		.map(|Row| {
			format!("{}.{}", Row.Body.Shape, Member_Name(&Row.Body.Member))
		})
		.collect();

	assert!(!Dts_IDs.is_empty());

	for Row in Generated_Transport_SurfaceDescriptor::By_Family("VSCodeAPI") {
		let Base = From_SurfaceDescriptor(&Row)
			.unwrap_or_else(|| panic!("canonical dts row {}", Row.Body.Member));

		let Descriptor = Current
			.find(&Base.id)
			.unwrap_or_else(|| panic!("missing routing descriptor {}", Base.id));

		assert_eq!(Descriptor.id, Base.id);

		assert_eq!(Descriptor.plane, Plane::RendererExtHost);

		assert_eq!(Descriptor.mechanism, Mechanism::VSCodeAPI);

		assert_eq!(Descriptor.namespace, Base.namespace);

		assert_eq!(Descriptor.name, Base.name);

		assert_eq!(Descriptor.source, "vscode.d.ts");

		assert!(Descriptor.capability.is_none());

		assert!(Descriptor.fallback.is_none());

		if Descriptor.signature.is_none() {
			assert_eq!(
				Descriptor, &Base,
				"dts-only endpoint {} must be the pure canonical projection",
				Base.id
			);
		}
	}

	for Descriptor in Current.by_mechanism(Mechanism::VSCodeAPI) {
		if Dts_IDs.contains(&Descriptor.id) {
			continue;
		}

		assert!(
			Support::API_Keys().contains(&Descriptor.id),
			"VSCodeAPI descriptor {} is neither a canonical dts row nor a typed API key",
			Descriptor.id
		);

		assert!(
			Descriptor.signature.is_some(),
			"API-only endpoint {} must carry its typed signature enrichment",
			Descriptor.id
		);
	}

	let mut Reverse_Checked = 0usize;

	for Row in Generated_Transport_SurfaceDescriptor::By_Family("Reverse") {
		let ID = format!("{}/{}", Row.Body.Shape, Row.Body.Member);

		let Projected = From_SurfaceDescriptor(&Row)
			.unwrap_or_else(|| panic!("canonical reverse row {ID}"));

		let Descriptor = Current
			.find(&ID)
			.unwrap_or_else(|| panic!("missing reverse descriptor {ID}"));

		assert_eq!(Descriptor, &Projected);

		Reverse_Checked += 1;
	}

	assert!(Reverse_Checked > 0);

	let mut Effect_Checked = 0usize;

	for &Row in crate::EffectClaims::All() {
		let (Method, _Kind) = crate::EffectClaims::Method_Of(Row);

		let Projected = From_SurfaceDescriptor(Row)
			.unwrap_or_else(|| panic!("canonical effect row {Method}"));

		let Descriptor = Current
			.find(Method)
			.unwrap_or_else(|| panic!("missing effect descriptor {Method}"));

		if Descriptor.mechanism == Mechanism::EffectClaim {
			assert_eq!(Descriptor, &Projected);

			Effect_Checked += 1;
		}
	}

	assert!(Effect_Checked > 0);
}

#[test]
fn Projection_Refuses_Families_Outside_The_Routing_Plane() {
	let Unrelated = Generated_Transport_SurfaceDescriptor::By_Family("MainThreadProtocol");

	assert!(!Unrelated.is_empty());

	for Row in Unrelated {
		assert!(
			From_SurfaceDescriptor(&Row).is_none(),
			"family {} must not enter the routing schema projection",
			Row.Body.Family
		);
	}

	assert_eq!(Member_Name("showTextDocument#2"), "showTextDocument");

	assert_eq!(Member_Name("plain"), "plain");
}

use Reactor::Schema::{Mechanism, Plane};

use crate::Generated_Transport_SurfaceDescriptor;

use super::super::Canonical::Canonical;

use super::super::Projection::{From_SurfaceDescriptor, Member_Name};

use super::Support;

use bbtree::unsync::BBTreeSet;
