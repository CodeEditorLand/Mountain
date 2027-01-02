//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::DomainFastPath::Every_Descriptor_Row_Is_Classified_And_Follows_Only_Its_Own_Tier_Gate: every descriptor row is classified and applies only its own family tier gate

#[test]
pub fn Fn() {
	let Descriptors = crate::IPC::CommandDescriptor::All::Domain::Fn();

	assert!(!Descriptors.is_empty(), "the descriptor table must not be empty");

	for Descriptor in Descriptors {
		let DescriptorWire = Descriptor.wire;

		let Family = FamilyTierOf::Fn(DescriptorWire).unwrap_or_else(|| {
			panic!(
				"{DescriptorWire} has a descriptor row but no domain family classification"
			)
		});

		if Family == FamilyTier::Enum::Tasks {
			assert!(
				!Applies::Fn(DescriptorWire, Native::Const),
				"{DescriptorWire} is owned by the stock Tasks service and is never intercepted natively"
			);

			continue;
		}

		assert!(
			Applies::Fn(DescriptorWire, Native::Const),
			"{DescriptorWire} ({Family:?}) is descriptor-backed and native on the Mountain baseline"
		);

		assert!(
			Applies::Fn(DescriptorWire, EveryOtherFamilyToNode::Fn(Family)),
			"{DescriptorWire} ({Family:?}) ignores every tier except its own"
		);

		assert_eq!(
			Applies::Fn(DescriptorWire, OnlyFamilyToNode::Fn(Family)),
			Family == FamilyTier::Enum::Ungated,
			"{DescriptorWire} ({Family:?}) only stays interceptable when its own tier is native"
		);
	}
}

use super::super::{
	super::DomainFastPath::{Applies, FamilyTier, FamilyTierOf},
	Support::{EveryOtherFamilyToNode, Native, OnlyFamilyToNode},
};
