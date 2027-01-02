//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::DomainFastPath::Storage_Wires_Follow_The_Storage_Tier_Gate: storage wires follow the storage tier gate and ignore every other tier

#[test]
pub fn Fn() {
	for StorageWire in [
		Wire::Storage::Close::Const,
		Wire::Storage::Log_Storage::Const,
		Wire::Storage::On_Did_Change_Items::Const,
	] {
		assert!(
			Applies::Fn(StorageWire, Native::Const),
			"{StorageWire} is interceptable when TierStorage is native"
		);

		assert!(
			Applies::Fn(
				StorageWire,
				Tier::Struct {
					SearchToNode: true,
					TerminalToNode: true,
					OutputToNode: true,
					DebugToNode: true,
					GitToNode: true,
					..Native::Const
				}
			),
			"{StorageWire} ignores every tier but TierStorage"
		);

		assert!(
			!Applies::Fn(
				StorageWire,
				Tier::Struct { StorageToNode: true, ..Native::Const }
			),
			"{StorageWire} must reach Cocoon when TierStorage routes to Node"
		);
	}
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::{
	super::DomainFastPath::{Applies, Tier},
	Support::Native,
};
