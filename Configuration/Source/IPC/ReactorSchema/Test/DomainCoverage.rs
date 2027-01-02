//! # LibraryMountain::IPC::ReactorSchema::Test::DomainCoverage: every domain command descriptor is covered
//!
//! ## Contract
//!
//! - Every row of `CommandDescriptor::All::Domain::Fn()` resolves under its
//!   `wire` with plane `Wind`, mechanism `Descriptor`, split namespace/name, a
//!   synthesized signature, the descriptor's contract, capability and fallback,
//!   empty provider and source `CommandDescriptor::Domain`.
//! - The synthesized signature lists one parameter per declared `ArgSpec` in
//!   declaration order with the argument's name, declared kind label and
//!   optional flag, the `result_layout` as return text and its classified
//!   return kind; it round-trips through `Signature::Parse`.
//! - No wire appears twice; a wire already claimed by an earlier source keeps
//!   the earlier descriptor and adds nothing.
//! - Domain rows record no routing provenance, so the routing catalog stays
//!   inbound-only; every domain-owned descriptor is a live row with no extras.
//! - With `ReactorDomainCommands` disabled the source contributes zero
//!   descriptors and the `Descriptor` mechanism and capability counts match
//!   only the remaining sources.
//!
//! ## Limits
//!
//! - Declared metadata only; no domain handler is invoked. The synthesized
//!   signature does not encode `ArgSource` positions; wire validation remains
//!   with `CommandRuntime::Decode::Fn::Fn::<Slice::Domain>` and
//!   `ReactorCodecs::DescriptorCodec`.

#[cfg(feature = "ReactorDomainCommands")]
#[test]
fn Every_Live_Row_Is_Mapped() {
	let Current = Canonical::Current();

	let Provenance = Canonical::Provenance();

	let Rows = All::Fn();

	assert!(!Rows.is_empty());

	let Earlier = Support::Earlier_Than_Domain();

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	let mut New = 0usize;

	let mut Events = 0usize;

	for Command in Rows {
		assert!(
			Seen.insert(Command.wire.to_string()),
			"duplicate domain wire {}",
			Command.wire
		);

		let Descriptor = Current.find(Command.wire).unwrap_or_else(|| {
			panic!("missing domain descriptor {}", Command.wire)
		});

		if Earlier.contains(Command.wire) {
			// An earlier source owns the descriptor; the domain row adds
			// nothing and must not overwrite it.
			assert_ne!(Descriptor.source, "CommandDescriptor::Domain");

			continue;
		}

		New += 1;

		if Command.contract.kind == Kind::Event {
			Events += 1;
		}

		let (Namespace, Name) = Split_Wire(Command.wire);

		assert_eq!(Descriptor.id, Command.wire);

		assert_eq!(Descriptor.plane, Plane::Wind);

		assert_eq!(Descriptor.mechanism, Mechanism::Descriptor);

		assert_eq!(Descriptor.namespace, Namespace);

		assert_eq!(Descriptor.name, Name);

		let Signature = Descriptor.signature.as_ref().unwrap_or_else(|| {
			panic!("no synthesized signature for {}", Command.wire)
		});

		assert_eq!(Signature.params.len(), Command.args.len());

		for (Param, Argument) in
			Signature.params.iter().zip(Command.args.iter())
		{
			assert_eq!(Param.name, Argument.name);

			assert_eq!(Param.ty, Arg_Type(Argument.kind));

			assert_eq!(Param.optional, !Argument.required);

			assert!(!Param.rest);
		}

		assert_eq!(Signature.returns, Command.result_layout);

		assert_eq!(
			Signature.return_kind,
			ReturnKind::Classify(Command.result_layout)
		);

		assert!(Signature.raw.starts_with(&format!("{}(", Command.wire)));

		assert!(Signature.raw.ends_with(Command.result_layout));

		assert_eq!(Signature, &Signature::Parse(&Signature.raw));

		assert_eq!(Descriptor.contract, Command.contract);

		assert_eq!(Descriptor.capability, Some(Command.capability));

		assert_eq!(Descriptor.fallback, Some(Command.fallback));

		assert_eq!(Descriptor.provider, "");

		assert_eq!(Descriptor.source, "CommandDescriptor::Domain");

		assert_eq!(
			Provenance.get(Command.wire),
			None,
			"domain wire {} must not enter the routing catalog",
			Command.wire
		);
	}

	assert_eq!(Seen, Support::Domain_Wires());

	// No extras: every domain-owned descriptor is a live row not claimed by an
	// earlier source.
	let mut Owned = 0usize;

	for Descriptor in Current.iter() {
		if Descriptor.source == "CommandDescriptor::Domain" {
			assert!(
				Seen.contains(&Descriptor.id),
				"extra domain descriptor {}",
				Descriptor.id
			);

			assert!(
				!Earlier.contains(&Descriptor.id),
				"domain descriptor {} shadows an earlier source",
				Descriptor.id
			);

			Owned += 1;
		}
	}

	assert_eq!(Owned, New);

	assert_eq!(New, Support::New_Domain_Wires().len());

	// Mechanism and capability counts include the new domain rows and agree
	// with the independently derived expectations.
	assert_eq!(
		Current.by_mechanism(Mechanism::Descriptor).count(),
		Support::New_Descriptor_Wires().len()
	);

	assert_eq!(
		Current.summary().descriptors_with_capability,
		Support::Expected_Capability_Count()
	);

	assert_eq!(
		Events,
		Support::Expected_Events() - Support::Expected_API_Events()
	);
}

#[cfg(feature = "ReactorDomainCommands")]
#[test]
fn Existing_IDs_Are_Not_Overwritten() {
	use Reactor::Routing::Contract::Contract;
	use Reactor::Schema::Descriptor::Descriptor;

	let Rows = All::Fn();

	let First = &Rows[0];

	let Sentinel = Descriptor {
		id: First.wire.to_string(),

		plane: Plane::Unknown,

		mechanism: Mechanism::Unknown,

		namespace: "Sentinel".to_string(),

		name: "Keep".to_string(),

		signature: None,

		contract: Contract::Notification(),

		capability: None,

		fallback: None,

		provider: "sentinel".to_string(),

		source: "sentinel".to_string(),
	};

	let mut Into: BBTreeMap<String, Descriptor> = BBTreeMap::new();

	Into.insert(First.wire.to_string(), Sentinel.clone());

	Collect(&mut Into);

	// The pre-existing descriptor wins; every other live row is inserted.
	assert_eq!(Into.get(First.wire), Some(&Sentinel));

	assert_eq!(Into.len(), Rows.len());
}

#[cfg(not(feature = "ReactorDomainCommands"))]
#[test]
fn Domain_Descriptors_Are_Absent_Without_Feature() {
	use Reactor::Schema::Mechanism::Mechanism;

	use super::{super::Canonical::Canonical, Support};

	let Current = Canonical::Current();

	assert!(
		Current.iter().all(|Descriptor| {
			Descriptor.source != "CommandDescriptor::Domain"
		}),
		"domain descriptors must be absent without ReactorDomainCommands"
	);

	assert!(Support::Domain_Wires().is_empty());

	assert_eq!(
		Current.by_mechanism(Mechanism::Descriptor).count(),
		Support::New_Descriptor_Wires().len()
	);

	assert_eq!(
		Current.summary().descriptors_with_capability,
		Support::Expected_Capability_Count()
	);

	assert_eq!(Current.summary().events, Support::Expected_Events());
}

#[cfg(feature = "ReactorDomainCommands")]
#[cfg(feature = "ReactorDomainCommands")]
use Reactor::Routing::Kind::Kind;
use Reactor::Schema::Mechanism::Mechanism;
use Reactor::Schema::Plane::Plane;
use Reactor::Schema::ReturnKind::ReturnKind;
use Reactor::Schema::Signature::Signature;
use bbtree::unsync::{BBTreeMap, BBTreeSet};

#[cfg(feature = "ReactorDomainCommands")]
use crate::IPC::CommandDescriptor::All::Domain as All;
#[cfg(feature = "ReactorDomainCommands")]
use super::{
	super::{
		Canonical::Canonical,
		DomainDescriptors::{Arg_Type, Collect, Split_Wire},
	},
	Support,
};
