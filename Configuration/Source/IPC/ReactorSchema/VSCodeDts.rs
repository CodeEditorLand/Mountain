//! # LibraryMountain::IPC::ReactorSchema::VSCodeDts: descriptors from the typed d.ts surface
//!
//! ## Contract
//!
//! - Every typed `VSCodeDTSSurface` projection pair becomes a descriptor with
//!   id = `namespace.name`, plane `RendererExtHost`, mechanism `VSCodeAPI`, no
//!   signature, contract `Contract::Event()` when the name starts with `onDid`
//!   and the conservative unknown contract otherwise, empty provider, source
//!   `vscode.d.ts`, no capability or fallback.
//! - Pairs whose id is already registered (including rows from `VSCodeAPI`) are
//!   kept as the earlier descriptor; duplicate pairs keep the first.
//!
//! ## Limits
//!
//! - Members without an overload signature in `VSCodeAPI` stay signature-less
//!   here.

use std::collections::BTreeMap;

use Reactor::{
	Routing::Contract,
	Schema::{Descriptor, Mechanism, Plane},
};

use super::Merge::{Merge, Unknown_Contract};

/// Register every typed d.ts surface pair into `Into` (first id wins).
pub fn Collect(Into:&mut BTreeMap<String, Descriptor>) {

	for Entry in crate::Generated_Fact_VSCodeDts::Surface {
		let Contract = if Entry.Name.starts_with("onDid") {
			Contract::Event()
		} else {
			Unknown_Contract()
		};

		Merge(
			Into,

			Descriptor {
				id:format!("{}.{}", Entry.Namespace, Entry.Name),
				plane:Plane::RendererExtHost,
				mechanism:Mechanism::VSCodeAPI,
				namespace:Entry.Namespace.to_string(),
				name:Entry.Name.to_string(),
				signature:None,
				contract:Contract,
				capability:None,
				fallback:None,
				provider:String::new(),
				source:"vscode.d.ts".to_string(),
			},
		);
	}
}
