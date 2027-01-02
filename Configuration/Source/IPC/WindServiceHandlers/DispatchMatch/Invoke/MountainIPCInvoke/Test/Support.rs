//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::Support: domain fast-path test fixtures
//!
//! ## Contract
//!
//! - Declares the fixture leaves: `Native` (the all-Mountain baseline tier
//!   flags), `TierForMask` (tier flags selected by a family bit mask),
//!   `OnlyFamilyToNode` (only the family gate routed to Node) and
//!   `EveryOtherFamilyToNode` (every gate except the family gate routed to
//!   Node).
//!
//! ## Limits
//!
//! - Pure tier-flag fixtures over `DomainFastPath::Tier::Struct`; no routing
//!   state or descriptor lookup is read.

pub mod Native;

pub mod TierForMask;

pub mod OnlyFamilyToNode;

pub mod EveryOtherFamilyToNode;
