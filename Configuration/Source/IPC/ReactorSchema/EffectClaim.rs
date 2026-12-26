//! # LibraryMountain::IPC::ReactorSchema::EffectClaim: descriptors from effect claims
//!
//! ## Contract
//!
//! - Every row of the generated `EffectClaims::Rows` table is registered under
//!   id = `Method`; an absent id becomes plane `Unknown`, mechanism
//!   `EffectClaim`, namespace = `Domain`, name = `Method`, no signature, the
//!   conservative unknown contract, empty provider and source
//!   `effectClaims.json`, with no capability or fallback.
//! - Ids already registered by an earlier source keep that descriptor
//!   unchanged; duplicate effect-claim methods keep the first row.
//!
//! ## Limits
//!
//! - The claim `Kind` and `Known` columns are routing evidence handled by
//!   `ReactorParity`; the schema plane only records surface identity here.

use std::collections::BTreeMap;

use Reactor::Schema::{Descriptor, Mechanism, Plane};

use super::Merge::{Merge, Unknown_Contract};

/// Register every generated effect claim row into `Into` (first id wins).
pub fn Collect(Into:&mut BTreeMap<String, Descriptor>) {
	for &(Domain, Method, _Kind) in crate::EffectClaims::Rows {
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
