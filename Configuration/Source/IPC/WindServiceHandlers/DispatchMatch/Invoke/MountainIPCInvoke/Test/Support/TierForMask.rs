//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::Support::TierForMask: tier routing with exactly the gated families selected by `Mask` routed to Node (bit 0 storage, bit 1 search, bit 2 terminal, bit 3 output

/// Tier routing with exactly the gated families selected by `Mask`
/// routed to Node (bit 0 storage, bit 1 search, bit 2 terminal,
/// bit 3 output, bit 4 debug, bit 5 git).
pub fn Fn(Mask: u8) -> DomainFastPathTier {
	DomainFastPathTier {
		StorageToNode: Mask & 1 != 0,

		SearchToNode: Mask & 2 != 0,

		TerminalToNode: Mask & 4 != 0,

		OutputToNode: Mask & 8 != 0,

		DebugToNode: Mask & 16 != 0,

		GitToNode: Mask & 32 != 0,
	}
}

use super::super::super::DomainFastPath::Tier::Struct as DomainFastPathTier;
