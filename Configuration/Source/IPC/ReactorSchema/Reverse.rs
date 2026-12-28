//! # LibraryMountain::IPC::ReactorSchema::Reverse: descriptors from generated reverse transport rows
//!
//! ## Contract
//!
//! - Every row of `crate::Generated_Transport::Entries()` whose `ID` starts
//!   with `Reverse/` is registered under id = the manifest row `ID`
//!   (`Reverse/<Key>/<Request|Notification>`), plane `ExtHostRPC`, mechanism
//!   `ExtHostRPC`, namespace = the row `Shape.Name`, name = the row
//!   `Handler.Wire`, no signature, no capability or fallback, provider = the
//!   row `Proxy.ID` when present (otherwise empty) and source
//!   `Generated_Transport::Manifest`.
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
//! - The manifest carries the proxy reference (`Proxy.ID`/`Proxy.Interface`)
//!   and the reverse handler wire, not a payload signature or the proxy method
//!   name from `ReverseRoutes.ts`; signatures stay `None`.
//! - The manifest row id includes the kind suffix because four keys exist as
//!   both a `Request` and a `Notification`; dropping the suffix would collide.
//! - The manifest is always compiled, so this source needs no feature gate
//!   beyond `ReactorSchema` itself.

use std::collections::BTreeMap;

use Reactor::{
	Routing::Contract,
	Schema::{Descriptor, Mechanism, Plane},
};

use super::Merge::{Merge, Unknown_Contract};

/// Register every generated reverse transport row into `Into` (first id wins).
pub fn Collect(Into:&mut BTreeMap<String, Descriptor>) {

	for Entry in crate::Generated_Transport::Entries() {
		if !Entry.ID.starts_with("Reverse/") {
			continue;
		}

		let Contract = Contract_Of(&Entry.ID);

		let Provider = Entry
			.Proxy
			.as_ref()
			.map(|Proxy| Proxy.ID.clone())
			.unwrap_or_default();

		Merge(
			Into,

			Descriptor {
				id:Entry.ID.clone(),
				plane:Plane::ExtHostRPC,
				mechanism:Mechanism::ExtHostRPC,
				namespace:Entry.Shape.Name.clone(),
				name:Entry.Handler.Wire.clone(),
				signature:None,
				contract:Contract,
				capability:None,
				fallback:None,
				provider:Provider,
				source:"Generated_Transport::Manifest".to_string(),
			},
		);
	}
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
