//! # LibraryMountain::IPC::ReactorSchema::Test::DescriptorCoverage: every compiled command descriptor is covered
//!
//! ## Contract
//!
//! - Every row of `CommandDescriptor::All::File::Fn()` resolves under its
//!   `wire` with plane `Wind`, mechanism `Descriptor`, split namespace/name,
//!   contract inferred from the wire verb, the descriptor's capability and
//!   fallback, handler target as provider and source `CommandDescriptor::File`.
//! - The synthesized signature lists one parameter per declared `ArgSpec` in
//!   declaration order with the argument's name, declared kind label and
//!   optional flag, the `result_layout` as return text and its classified
//!   return kind; it round-trips through `Signature::Parse`.
//!
//! ## Limits
//!
//! - Synthesized metadata only; no command handler is invoked.

use Reactor::Routing::Contract::Contract;
use Reactor::Schema::Mechanism::Mechanism;
use Reactor::Schema::Plane::Plane;
use Reactor::Schema::ReturnKind::ReturnKind;
use Reactor::Schema::Signature::Signature;

use crate::IPC::CommandDescriptor::All::File as All;
use super::{
	super::{
		Canonical::Canonical,
		Descriptors::{Arg_Type, Contract_Of, Split_Wire},
	},
	Support,
};

#[test]
fn Fn() {
	let Current = Canonical::Current();

	let Rows = All::Fn();

	assert!(!Rows.is_empty());

	let Earlier = Support::Earlier_Than_Descriptors();

	let mut Seen: BBTreeSet<String> = BBTreeSet::new();

	for Command in Rows {
		Seen.insert(Command.wire.to_string());

		let Descriptor = Current
			.find(Command.wire)
			.unwrap_or_else(|| panic!("missing descriptor {}", Command.wire));

		if Earlier.contains(Command.wire) {
			assert_ne!(Descriptor.mechanism, Mechanism::Descriptor);

			continue;
		}

		let (Namespace, Name) = Split_Wire(Command.wire);

		assert_eq!(Descriptor.id, Command.wire);

		assert_eq!(Descriptor.plane, Plane::Wind);

		assert_eq!(Descriptor.mechanism, Mechanism::Descriptor);

		assert_eq!(Descriptor.namespace, Namespace);

		assert_eq!(Descriptor.name, Name);

		assert_eq!(Descriptor.provider, Command.target);

		assert_eq!(Descriptor.source, "CommandDescriptor::File");

		assert_eq!(Descriptor.capability, Some(Command.capability));

		assert_eq!(Descriptor.fallback, Some(Command.fallback));

		// Contract is inferred from the wire verb.
		let Verb = Command.wire.rsplit(':').next().unwrap_or(Command.wire);

		let Read_Only = ["read", "stat", "exists", "realpath"]
			.iter()
			.any(|Prefix| Verb.starts_with(*Prefix));

		assert_eq!(
			Descriptor.contract,
			(if Read_Only {
				Contract::ReadOnlyRequest()
			} else {
				Contract::Request()
			})
		);

		assert_eq!(Descriptor.contract, Contract_Of(Command.wire));

		assert_eq!(Descriptor.contract.mutating, !Read_Only);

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

		assert_eq!(Signature.return_kind, ReturnKind::Value);

		assert!(Signature.raw.starts_with(&format!("{}(", Command.wire)));

		assert!(Signature.raw.ends_with(Command.result_layout));

		assert_eq!(Signature, &Signature::Parse(&Signature.raw));
	}

	assert_eq!(Seen, Support::Descriptor_Wires());

	// Domain command descriptors (`ReactorDomainCommands`) share the
	// `Descriptor` mechanism and carry capabilities; count them separately so
	// this test still pins the `ReactorCommands` contribution.
	let Expected_Descriptor_Total = Support::New_Descriptor_Wires().len();

	assert_eq!(
		Current.by_mechanism(Mechanism::Descriptor).count(),
		Expected_Descriptor_Total
	);

	assert!(
		Seen.iter().filter(|Wire| !Earlier.contains(*Wire)).count()
			<= Expected_Descriptor_Total
	);

	assert_eq!(
		Current.summary().descriptors_with_capability,
		Expected_Descriptor_Total
	);

	assert_eq!(
		Current.summary().descriptors_with_capability,
		Support::Expected_Capability_Count()
	);
}

use bbtree::unsync::BBTreeSet;