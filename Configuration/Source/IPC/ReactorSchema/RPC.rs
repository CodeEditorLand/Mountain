//! # LibraryMountain::IPC::ReactorSchema::RPC: descriptors from Generated RPC tables
//!
//! ## Contract
//!
//! - Every row of `Generated::RPC::METHODS`, `DISPATCH`, `HANDLERS` and `GAPS`
//!   is registered under id = `Surface` with mechanism `ExtHostRPC`, plane from
//!   the row side (`ExtHost` -> `ExtHostRPC`, `MainThread` -> `RendererMain`,
//!   otherwise `Unknown`), namespace = `Shape`, no signature and the
//!   conservative unknown contract.
//! - `METHODS` rows carry name = `Method`, provider = row `Side`, source
//!   `Generated::RPC::METHODS`.
//! - `DISPATCH` rows carry name = `Method`, provider `MainThread`, source
//!   `Generated::RPC::DISPATCH`; their plane comes from the `MainThread*`
//!   shape.
//! - `HANDLERS` rows carry name = `Shape`, provider = row `Provider`, source
//!   `Generated::RPC::HANDLERS`.
//! - `GAPS` rows carry name = `Shape`, empty provider, source
//!   `Generated::RPC::GAPS`; their plane comes from the shape prefix.
//! - IDs already registered by an earlier table or source keep that descriptor
//!   unchanged.
//! - Every row records its table provenance (`Sources::RPCMethod`,
//!   `RPCDispatch`, `RPCHandler` or `RPCGap`) under its surface, with owner =
//!   `Shape` and side = the row side, even when an earlier source owns the
//!   descriptor; repeated rows union flags and keep the first side.
//!
//! ## Limits
//!
//! - Table order is `METHODS`, `DISPATCH`, `HANDLERS`, `GAPS`; a surface that
//!   appears in several tables keeps the first table's descriptor.
//! - The side of a `DISPATCH` or `GAPS` row is inferred from its shape prefix
//!   because those generated row structs carry no `Side` field.

/// Register every generated RPC row into `Into` (first id wins) and record
/// its routing provenance.
pub fn Collect(
	Into: &mut BBTreeMap<String, Descriptor>,

	Provenance: &mut ProvenanceMap,
) {
	use crate::Generated::RPC;

	for Method in RPC::METHODS {
		Provenance.record(
			Method.Surface,
			Sources::RPCMethod,
			Method.Shape,
			Some(Method.Side),
			None,
			None,
		);

		Merge(
			Into,
			Descriptor {
				id: Method.Surface.to_string(),
				plane: Side_Plane(Method.Side),
				mechanism: Mechanism::ExtHostRPC,
				namespace: Method.Shape.to_string(),
				name: Method.Method.to_string(),
				signature: None,
				contract: Unknown_Contract(),
				capability: None,
				fallback: None,
				provider: Method.Side.to_string(),
				source: "Generated::RPC::METHODS".to_string(),
			},
		);
	}

	for Dispatch in RPC::DISPATCH {
		Provenance.record(
			Dispatch.Surface,
			Sources::RPCDispatch,
			Dispatch.Shape,
			Some(Shape_Side(Dispatch.Shape)),
			None,
			None,
		);

		Merge(
			Into,
			Descriptor {
				id: Dispatch.Surface.to_string(),
				plane: Side_Plane(Shape_Side(Dispatch.Shape)),
				mechanism: Mechanism::ExtHostRPC,
				namespace: Dispatch.Shape.to_string(),
				name: Dispatch.Method.to_string(),
				signature: None,
				contract: Unknown_Contract(),
				capability: None,
				fallback: None,
				provider: "MainThread".to_string(),
				source: "Generated::RPC::DISPATCH".to_string(),
			},
		);
	}

	for Handler in RPC::HANDLERS {
		Provenance.record(
			Handler.Surface,
			Sources::RPCHandler,
			Handler.Shape,
			Some(Handler.Side),
			None,
			None,
		);

		Merge(
			Into,
			Descriptor {
				id: Handler.Surface.to_string(),
				plane: Side_Plane(Handler.Side),
				mechanism: Mechanism::ExtHostRPC,
				namespace: Handler.Shape.to_string(),
				name: Handler.Shape.to_string(),
				signature: None,
				contract: Unknown_Contract(),
				capability: None,
				fallback: None,
				provider: Handler.Provider.to_string(),
				source: "Generated::RPC::HANDLERS".to_string(),
			},
		);
	}

	for Gap in RPC::GAPS {
		Provenance.record(
			Gap.Surface,
			Sources::RPCGap,
			Gap.Shape,
			Some(Shape_Side(Gap.Shape)),
			None,
			None,
		);

		Merge(
			Into,
			Descriptor {
				id: Gap.Surface.to_string(),
				plane: Side_Plane(Shape_Side(Gap.Shape)),
				mechanism: Mechanism::ExtHostRPC,
				namespace: Gap.Shape.to_string(),
				name: Gap.Shape.to_string(),
				signature: None,
				contract: Unknown_Contract(),
				capability: None,
				fallback: None,
				provider: String::new(),
				source: "Generated::RPC::GAPS".to_string(),
			},
		);
	}
}

/// Map a generated row `Side` label to its schema plane.
pub fn Side_Plane(Side: &str) -> Plane {
	match Side {
		"ExtHost" => Plane::ExtHostRPC,

		"MainThread" => Plane::RendererMain,

		_ => Plane::Unknown,
	}
}

/// Derive the side label from a shape name prefix.
pub fn Shape_Side(Shape: &str) -> &'static str {
	if Shape.starts_with("MainThread") {
		"MainThread"
	} else if Shape.starts_with("ExtHost") {
		"ExtHost"
	} else {
		""
	}
}

use Reactor::Schema::Descriptor::Descriptor;
use Reactor::Schema::Mechanism::Mechanism;
use Reactor::Schema::Plane::Plane;
use bbtree::unsync::BBTreeMap;

use super::{
	Merge::{Merge, Unknown_Contract},
	Provenance::{Provenance as ProvenanceMap, Sources},
};
