//! # LibraryMountain::IPC::ReactorSchema::Reverse: descriptors from SurfaceDescriptor reverse rows
//!
//! ## Contract
//!
//! - Every `Reverse` family row of
//!   `crate::Generated_Transport_SurfaceDescriptor::By_Family("Reverse")` is
//!   registered under id = `<Shape>/<Member>`
//!   (`Reverse/<Key>/<Request|Notification>`), plane `ExtHostRPC`, mechanism
//!   `ExtHostRPC`, namespace = row `Request` (`Shape.Name`), name = the
//!   handler wire extracted from the row `TypeSignature`, no signature, no
//!   capability or fallback, provider = row `Handle` (the proxy ID) when
//!   present (otherwise empty) and source
//!   `Generated_Transport_SurfaceDescriptor`.
//! - The contract is `Contract::Request()` for rows whose id ends with
//!   `/Request`, `Contract::Notification()` for rows whose id ends with
//!   `/Notification`, and the conservative unknown contract otherwise.
//! - IDs already registered by an earlier source keep that descriptor unchanged
//!   (first id wins). Reverse rows record no routing provenance, so
//!   `ReactorParity::Catalog` (which projects only provenance-bearing
//!   descriptors) keeps its inbound surface set.
//!
//! ## Limits
//!
//! - These are Mountain -> ExtHost reverse routes: the manifest `Owner` is
//!   `ExtHostMain` and the manifest `Kind` is `ChannelCall` for `/Request` rows
//!   and `ChannelEvent` for `/Notification` rows. The schema contract is
//!   derived from the id suffix (`Request`/`Notification`), matching the
//!   generated `ReverseRoutes.ts` route kind rather than the transport kind.
//! - The descriptor carries the proxy reference (`Handle`/`Key`) and the
//!   reverse handler wire, not a payload signature or the proxy method name
//!   from `ReverseRoutes.ts`; signatures stay `None`.
//! - The descriptor row id includes the kind suffix because four keys exist as
//!   both a `Request` and a `Notification`; dropping the suffix would collide.
//! - The descriptor projection is always compiled, so this source needs no
//!   feature gate beyond `ReactorSchema` itself.

use Reactor::{
	Routing::Contract,
	Schema::{Descriptor, Mechanism, Plane},
};

use super::Merge::{Merge, Unknown_Contract};

/// Register every generated reverse SurfaceDescriptor row into `Into` (first id wins).
pub fn Collect(Into:&mut BBTreeMap<String, Descriptor>) {
	for Row in
		crate::Generated_Transport_SurfaceDescriptor::By_Family("Reverse")
	{
		let ID = format!("{}/{}", Row.Body.Shape, Row.Body.Member);

		let Contract = Contract_Of(&ID);

		let Provider = match Row.Body.Handle.as_str() {
			"None" | "" => String::new(),

			Value => Value.to_string(),
		};

		Merge(
			Into,
			Descriptor {
				id:ID.clone(),
				plane:Plane::ExtHostRPC,
				mechanism:Mechanism::ExtHostRPC,
				namespace:Row.Body.Request.clone(),
				name:Wire_Of(&Row),
				signature:None,
				contract:Contract,
				capability:None,
				fallback:None,
				provider:Provider,
				source:"Generated_Transport_SurfaceDescriptor".to_string(),
			},
		);
	}
}

/// The handler wire encoded in a descriptor row's type signature.
pub(crate) fn Wire_Of(Row:&Common::Notice::SurfaceDescriptor) -> String {
	let Prefix = format!("{}.{}(", Row.Body.Shape, Row.Body.Member);

	if let Some(Rest) = Row.Body.TypeSignature.strip_prefix(&Prefix) {
		if let Some((Wire, _)) = Rest.split_once(')') {
			return Wire.to_string();
		}
	}

	String::new()
}

/// Contract of one reverse transport row, derived from its manifest id suffix.
pub fn Contract_Of(ID:&str) -> Contract {
	if ID.ends_with("/Request") {
		Contract::Request()
	} else if ID.ends_with("/Notification") {
		Contract::Notification()
	} else {
		Unknown_Contract()
	}
}

use bbtree::unsync::BBTreeMap;
