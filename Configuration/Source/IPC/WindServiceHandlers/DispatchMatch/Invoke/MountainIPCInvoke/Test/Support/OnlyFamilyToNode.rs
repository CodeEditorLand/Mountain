//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::Support::OnlyFamilyToNode: tier routing with only `Family`'s own gate routed to Node

/// Tier routing with only `Family`'s own gate routed to Node.
pub fn Fn(Family: DomainFamilyTier) -> DomainFastPathTier {
	DomainFastPathTier {
		StorageToNode: Family == DomainFamilyTier::Storage,

		SearchToNode: Family == DomainFamilyTier::Search,

		TerminalToNode: Family == DomainFamilyTier::Terminal,

		OutputToNode: Family == DomainFamilyTier::Output,

		DebugToNode: Family == DomainFamilyTier::Debug,

		GitToNode: Family == DomainFamilyTier::Git,
	}
}

use super::super::super::DomainFastPath::{
	FamilyTier::Enum as DomainFamilyTier,
	Tier::Struct as DomainFastPathTier,
};
