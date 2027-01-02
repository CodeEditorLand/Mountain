//! # LibraryMountain::IPC::ReactorSchema::EffectClaim: descriptors projected from canonical EffectClaims rows
//!
//! ## Contract
//!
//! - Every row of the canonical `EffectClaims::All()` projection (itself
//!   projected from the canonical generated `SurfaceDescriptor` rows of kind
//!   `Effect`) is projected through the single
//!   `super::Projection::From_SurfaceDescriptor` owner: id = `Method`, plane
//!   `Unknown`, mechanism `EffectClaim`, namespace = `Domain`, name = `Method`,
//!   no signature, the conservative unknown contract, empty provider and source
//!   `effectClaims.json`, with no capability or fallback.
//! - IDs already registered by an earlier source keep that descriptor
//!   unchanged; duplicate effect-claim methods keep the first row.
//! - Every row records `Sources::EffectClaim` provenance under its method, with
//!   owner = the row `Domain`, even when an earlier source owns the descriptor;
//!   the first row wins the owner.
//!
//! ## Limits
//!
//! - The claim `Kind` and `Known` columns are routing evidence handled by
//!   `ReactorParity`; the schema plane only records surface identity here.

/// Register every canonical effect claim row into `Into` (first id wins) and
/// record its routing provenance.
pub fn Collect(
	Into: &mut BBTreeMap<String, Descriptor>,

	Provenance: &mut ProvenanceMap,
) {
	for &Row in crate::EffectClaims::All() {
		let Domain = crate::EffectClaims::Domain_Of(Row);

		let (Method, _Kind) = crate::EffectClaims::Method_Of(Row);

		Provenance.record(
			Method,
			Sources::EffectClaim,
			Domain,
			None,
			None,
			None,
		);

		if let Some(Descriptor) = From_SurfaceDescriptor(Row) {
			Merge(Into, Descriptor);
		}
	}
}

use Reactor::Schema::Descriptor::Descriptor;
use bbtree::unsync::BBTreeMap;

use super::{
	Merge::Merge,
	Projection::From_SurfaceDescriptor,
	Provenance::{Provenance as ProvenanceMap, Sources},
};
