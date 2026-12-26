//! # LibraryMountain::IPC::ReactorSchema::Rpc: descriptors from Water RPC tables
//!
//! ## Contract
//!
//! - Every row of `Generated::RPC::METHODS`, `DISPATCH`, `HANDLERS` and `GAPS`
//!   is registered under id = `Surface` with mechanism `ExtHostRpc`, plane from
//!   the row side (`ExtHost` -> `ExtHostRpc`, `MainThread` -> `RendererMain`,
//!   otherwise `Unknown`), namespace = `Shape`, no signature and the
//!   conservative unknown contract.
//! - `METHODS` rows carry name = `Method`, provider = row `Side`, source
//!   `Water::RPC::METHODS`.
//! - `DISPATCH` rows carry name = `Method`, provider `MainThread`, source
//!   `Water::RPC::DISPATCH`; their plane comes from the `MainThread*` shape.
//! - `HANDLERS` rows carry name = `Shape`, provider = row `Provider`, source
//!   `Water::RPC::HANDLERS`.
//! - `GAPS` rows carry name = `Shape`, empty provider, source
//!   `Water::RPC::GAPS`; their plane comes from the shape prefix.
//! - Ids already registered by an earlier table or source keep that descriptor
//!   unchanged.
//!
//! ## Limits
//!
//! - Table order is `METHODS`, `DISPATCH`, `HANDLERS`, `GAPS`; a surface that
//!   appears in several tables keeps the first table's descriptor.
//! - The side of a `DISPATCH` or `GAPS` row is inferred from its shape prefix
//!   because those generated row structs carry no `Side` field.

use std::collections::BTreeMap;

use Reactor::Schema::{Descriptor, Mechanism, Plane};

use super::Merge::{Merge, Unknown_Contract};

/// Register every generated RPC row into `Into` (first id wins).
pub fn Collect(Into:&mut BTreeMap<String, Descriptor>) {
	use crate::Generated::RPC;

	for Method in RPC::METHODS {
		Merge(
			Into,
			Descriptor {
				id:Method.Surface.to_string(),
				plane:Side_Plane(Method.Side),
				mechanism:Mechanism::ExtHostRpc,
				namespace:Method.Shape.to_string(),
				name:Method.Method.to_string(),
				signature:None,
				contract:Unknown_Contract(),
				capability:None,
				fallback:None,
				provider:Method.Side.to_string(),
				source:"Water::RPC::METHODS".to_string(),
			},
		);
	}

	for Dispatch in RPC::DISPATCH {
		Merge(
			Into,
			Descriptor {
				id:Dispatch.Surface.to_string(),
				plane:Side_Plane(Shape_Side(Dispatch.Shape)),
				mechanism:Mechanism::ExtHostRpc,
				namespace:Dispatch.Shape.to_string(),
				name:Dispatch.Method.to_string(),
				signature:None,
				contract:Unknown_Contract(),
				capability:None,
				fallback:None,
				provider:"MainThread".to_string(),
				source:"Water::RPC::DISPATCH".to_string(),
			},
		);
	}

	for Handler in RPC::HANDLERS {
		Merge(
			Into,
			Descriptor {
				id:Handler.Surface.to_string(),
				plane:Side_Plane(Handler.Side),
				mechanism:Mechanism::ExtHostRpc,
				namespace:Handler.Shape.to_string(),
				name:Handler.Shape.to_string(),
				signature:None,
				contract:Unknown_Contract(),
				capability:None,
				fallback:None,
				provider:Handler.Provider.to_string(),
				source:"Water::RPC::HANDLERS".to_string(),
			},
		);
	}

	for Gap in RPC::GAPS {
		Merge(
			Into,
			Descriptor {
				id:Gap.Surface.to_string(),
				plane:Side_Plane(Shape_Side(Gap.Shape)),
				mechanism:Mechanism::ExtHostRpc,
				namespace:Gap.Shape.to_string(),
				name:Gap.Shape.to_string(),
				signature:None,
				contract:Unknown_Contract(),
				capability:None,
				fallback:None,
				provider:String::new(),
				source:"Water::RPC::GAPS".to_string(),
			},
		);
	}
}

/// Map a generated row `Side` label to its schema plane.
pub fn Side_Plane(Side:&str) -> Plane {
	match Side {
		"ExtHost" => Plane::ExtHostRpc,

		"MainThread" => Plane::RendererMain,

		_ => Plane::Unknown,
	}
}

/// Derive the side label from a shape name prefix.
pub fn Shape_Side(Shape:&str) -> &'static str {
	if Shape.starts_with("MainThread") {
		"MainThread"
	} else if Shape.starts_with("ExtHost") {
		"ExtHost"
	} else {
		""
	}
}
