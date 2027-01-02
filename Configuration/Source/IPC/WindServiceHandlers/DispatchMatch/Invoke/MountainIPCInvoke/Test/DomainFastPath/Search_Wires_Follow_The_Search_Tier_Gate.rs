//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::DomainFastPath::Search_Wires_Follow_The_Search_Tier_Gate: search wires follow the search tier gate and ignore every other tier

#[test]
pub fn Fn() {
	for SearchWire in [
		Wire::Search::Clear_Cache::Const,
		Wire::Search::On_Did_Change_Result::Const,
	] {
		assert!(Applies::Fn(SearchWire, Native::Const));

		assert!(Applies::Fn(
			SearchWire,
			Tier::Struct {
				StorageToNode: true,
				TerminalToNode: true,
				OutputToNode: true,
				DebugToNode: true,
				GitToNode: true,
				..Native::Const
			}
		));

		assert!(!Applies::Fn(
			SearchWire,
			Tier::Struct { SearchToNode: true, ..Native::Const }
		));
	}
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::{
	super::DomainFastPath::{Applies, Tier},
	Support::Native,
};
