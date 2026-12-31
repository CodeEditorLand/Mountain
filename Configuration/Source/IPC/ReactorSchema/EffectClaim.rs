//! # LibraryMountain::IPC::ReactorSchema::EffectClaim: descriptors from effect claims
//!
//! ## Contract
//!
//! - Every row of the projected `EffectClaims::All()` rows is registered under
//!   id = `Method`; an absent id becomes plane `Unknown`, mechanism
//!   `EffectClaim`, namespace = `Domain`, name = `Method`, no signature, the
//!   conservative unknown contract, empty provider and source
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


use Reactor::Schema::{Descriptor, Mechanism, Plane};

use super::{
	Merge::{Merge, Unknown_Contract},
	Provenance::{Provenance as ProvenanceMap, Sources},
};

/// Register every generated effect claim row into `Into` (first id wins) and
/// record its routing provenance.
pub fn Collect(
	Into:&mut BBTreeMap<String, Descriptor>,

	Provenance:&mut ProvenanceMap,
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

		Merge(
			Into,
			Descriptor {
				id:Method.to_string(),
				plane:Plane::Unknown,
				mechanism:Mechanism::EffectClaim,
				namespace:Domain.to_string(),
				name:Method.to_string(),
				signature:None,
				contract:Unknown_Contract(),
				capability:None,
				fallback:None,
				provider:String::new(),
				source:"effectClaims.json".to_string(),
			},
		);
	}
}

use bbtree::unsync::BBTreeMap;
