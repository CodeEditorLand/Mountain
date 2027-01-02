//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::DomainFastPath: ReactorDomainCommands fast-path admission
//!
//! ## Contract
//!
//! - Declares the domain fast-path leaves: `FamilyTier` (the tier gate each
//!   domain family follows), `Tier` (the resolved `FamilyRoutesToNode` flags),
//!   `FamilyTierOf` (wire to family classification), `FamilyStaysNative` (tier
//!   gate decision for a family) and `Applies` (descriptor-backed admission
//!   check for one wire).
//!
//! ## Limits
//!
//! - Classification and admission only; dispatch runs in `Fn::Fn` and the
//!   `CommandRuntime` descriptor proactor.

pub mod FamilyTier;

pub mod Tier;

pub mod FamilyTierOf;

pub mod FamilyStaysNative;

pub mod Applies;
