#[test]
pub fn Fn() {
	for StorageWire in [
		Wire::IPC::Storage::Close::Const,
		Wire::IPC::Storage::Log_Storage::Const,
		Wire::IPC::Storage::On_Did_Change_Items::Const,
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

use super::super::super::DomainFastPath::{
	Applies,
	Tier,
};

use super::super::Support::Native;