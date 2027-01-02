//! # LibraryMountain::IPC::ReactorSchema::Test::VSCodeDtsCoverage: every dts surface pair is covered
//!
//! ## Contract
//!
//! - Every `[namespace, name]` pair of the typed d.ts surface resolves to a
//!   `VSCodeAPI` descriptor on plane `RendererExtHost` with the pair's
//!   namespace and name.
//! - Pairs also present in the typed API rows keep the API descriptor (with its
//!   parsed signature); dts-only pairs have no signature and carry `Event` for
//!   `onDid*` names and the conservative unknown contract otherwise.
//! - The summary event count agrees with the API events plus dts-only `onDid*`
//!   events.
//!
//! ## Limits
//!
//! - Duplicate pairs collapse to one descriptor; metadata only.

#[test]
fn Fn() {
	let Current = Canonical::Current();

	let Pairs = Support::Dts_Pairs();

	assert!(!Pairs.is_empty());

	let API = Support::API_Keys();

	let mut Unique: BBTreeSet<String> = BBTreeSet::new();

	for (Namespace, Name) in &Pairs {
		let ID = format!("{Namespace}.{Name}");

		Unique.insert(ID.clone());

		let Descriptor = Current
			.find(&ID)
			.unwrap_or_else(|| panic!("missing vscode-dts pair {ID}"));

		assert_eq!(Descriptor.plane, Plane::RendererExtHost);

		assert_eq!(Descriptor.mechanism, Mechanism::VSCodeAPI);

		assert_eq!(Descriptor.namespace, *Namespace);

		assert_eq!(Descriptor.name, *Name);

		assert_eq!(Descriptor.source, "vscode.d.ts");

		assert!(Descriptor.capability.is_none());

		assert!(Descriptor.fallback.is_none());

		if API.contains(&ID) {
			// The vscode-api row was registered first and keeps its signature.
			assert!(Descriptor.signature.is_some());
		} else {
			assert!(Descriptor.signature.is_none());

			assert_eq!(
				Descriptor.contract,
				(if Name.starts_with("onDid") {
					Contract::Event()
				} else {
					Unknown_Contract()
				})
			);

			assert_eq!(Descriptor.provider, "");
		}
	}

	let Dts_Only = Support::Dts_Only_IDs();

	assert_eq!(
		Dts_Only,
		Unique.iter().filter(|ID| !API.contains(*ID)).cloned().collect()
	);

	// One VSCodeAPI descriptor per unique API key or dts pair id.
	let Expected_VSCode = API.union(&Unique).count();

	assert_eq!(
		Current.by_mechanism(Mechanism::VSCodeAPI).count(),
		Expected_VSCode
	);

	// Dts-only rows are exactly the signature-less VSCodeAPI descriptors.
	assert_eq!(
		Current
			.by_mechanism(Mechanism::VSCodeAPI)
			.filter(|Descriptor| Descriptor.signature.is_none())
			.count(),
		Dts_Only.len()
	);

	assert_eq!(Current.summary().events, Support::Expected_Events());
}

use Reactor::Routing::Contract::Contract;
use Reactor::Schema::Mechanism::Mechanism;
use Reactor::Schema::Plane::Plane;
use bbtree::unsync::BBTreeSet;

use super::{
	super::{Canonical::Canonical, Merge::Unknown_Contract},
	Support,
};
