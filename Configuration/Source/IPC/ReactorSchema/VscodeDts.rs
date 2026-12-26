//! # LibraryMountain::IPC::ReactorSchema::VscodeDts: descriptors from `vscode-dts.json`
//!
//! ## Contract
//!
//! - Every `[namespace, name]` pair in the embedded `vscode-dts.json` `surface`
//!   array becomes a descriptor with id = `namespace.name`, plane
//!   `RendererExtHost`, mechanism `VscodeApi`, no signature, contract
//!   `Contract::Event()` when the name starts with `onDid` and the conservative
//!   unknown contract otherwise, empty provider, source `vscode.d.ts`, no
//!   capability or fallback.
//! - Pairs whose id is already registered (including rows from
//!   `vscode-api.json`) are kept as the earlier descriptor; duplicate pairs
//!   keep the first.
//!
//! ## Limits
//!
//! - Malformed embedded JSON, a missing `surface` array or a non-pair entry
//!   yields no descriptor for that entry rather than panicking.
//! - Members without an overload signature in `vscode-api.json` stay
//!   signature-less here.

use std::collections::BTreeMap;

use Reactor::{
	Routing::Contract,
	Schema::{Descriptor, Mechanism, Plane},
};

use super::{
	Facts,
	Merge::{Merge, Unknown_Contract},
};

/// Register every `vscode-dts.json` surface pair into `Into` (first id wins).
pub fn Collect(Into:&mut BTreeMap<String, Descriptor>) {

	let Ok(Document) =
		serde_json::from_str::<serde_json::Value>(Facts::VSCODE_DTS)

	else {
		return;
	};

	let Some(Surface) =
		Document.get("surface").and_then(serde_json::Value::as_array)

	else {
		return;
	};

	for Pair in Surface {
		let Some(Pair) = Pair.as_array() else {
			continue;
		};

		let Namespace = Pair.first().and_then(serde_json::Value::as_str);

		let Name = Pair.get(1).and_then(serde_json::Value::as_str);

		let (Some(Namespace), Some(Name)) = (Namespace, Name) else {
			continue;
		};

		let Contract = if Name.starts_with("onDid") {
			Contract::Event()
		} else {
			Unknown_Contract()
		};

		Merge(
			Into,

			Descriptor {
				id:format!("{Namespace}.{Name}"),
				plane:Plane::RendererExtHost,
				mechanism:Mechanism::VscodeApi,
				namespace:Namespace.to_string(),
				name:Name.to_string(),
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
