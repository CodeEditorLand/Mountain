//! # LibraryMountain::IPC::ReactorSchema::Test::VscodeDtsCoverage: every dts surface pair is covered
//!
//! ## Contract
//!
//! - Every `[namespace, name]` pair of `vscode-dts.json` resolves to a
//!   `VscodeApi` descriptor on plane `RendererExtHost` with the pair's
//!   namespace and name.
//! - Pairs also present in `vscode-api.json` keep the API descriptor (with its
//!   parsed signature); dts-only pairs have no signature and carry `Event` for
//!   `onDid*` names and the conservative unknown contract otherwise.
//! - The summary event count agrees with the API events plus dts-only `onDid*`
//!   events.
//!
//! ## Limits
//!
//! - Duplicate pairs collapse to one descriptor; metadata only.

use std::collections::BTreeSet;

use Reactor::{
	Routing::Contract,
	Schema::{Mechanism, Plane},
};

use super::{
	super::{Canonical::Canonical, Merge::Unknown_Contract},
	Support,
};

#[test]
fn Fn() {

	let Current = Canonical::Current();

	let Pairs = Support::Dts_Pairs();

	assert!(!Pairs.is_empty());

	let Api = Support::Api_Keys();

	let mut Unique:BTreeSet<String> = BTreeSet::new();

	for (Namespace, Name) in &Pairs {
		let Id = format!("{Namespace}.{Name}");

		Unique.insert(Id.clone());

		let Descriptor = Current
			.find(&Id)
			.unwrap_or_else(|| panic!("missing vscode-dts pair {Id}"));

		assert_eq!(Descriptor.plane, Plane::RendererExtHost);

		assert_eq!(Descriptor.mechanism, Mechanism::VscodeApi);

		assert_eq!(Descriptor.namespace, *Namespace);

		assert_eq!(Descriptor.name, *Name);

		assert_eq!(Descriptor.source, "vscode.d.ts");

		assert!(Descriptor.capability.is_none());

		assert!(Descriptor.fallback.is_none());

		if Api.contains(&Id) {
			// The vscode-api row was registered first and keeps its signature.
			assert!(Descriptor.signature.is_some());
		} else {
			assert!(Descriptor.signature.is_none());

			let Expected = if Name.starts_with("onDid") {
				Contract::Event()
			} else {
				Unknown_Contract()
			};

			assert_eq!(Descriptor.contract, Expected);

			assert_eq!(Descriptor.provider, "");
		}
	}

	let Dts_Only = Support::Dts_Only_Ids();

	assert_eq!(
		Dts_Only,

		Unique.iter().filter(|Id| !Api.contains(*Id)).cloned().collect()
	);

	// One VscodeApi descriptor per unique API key or dts pair id.
	let Expected_Vscode = Api.union(&Unique).count();

	assert_eq!(
		Current.by_mechanism(Mechanism::VscodeApi).count(),

		Expected_Vscode
	);

	// Dts-only rows are exactly the signature-less VscodeApi descriptors.
	assert_eq!(
		Current
			.by_mechanism(Mechanism::VscodeApi)
			.filter(|Descriptor| Descriptor.signature.is_none())
			.count(),

		Dts_Only.len()
	);

	assert_eq!(Current.summary().events, Support::Expected_Events());
}
