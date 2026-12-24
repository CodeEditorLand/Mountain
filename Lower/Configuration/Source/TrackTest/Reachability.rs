//! # TrackTest::Reachability: the shadowing and reachability proofs
//!
//! ## Contract
//!
//! - Declares `ALaterArmIsShadowedByAnEarlierClaim`,
//!   `ADecliningDomainNeverShadows` and
//!   `AnUnreadableEarlierClaimLeavesReachabilityUnresolved`.

pub mod ALaterArmIsShadowedByAnEarlierClaim;

pub mod ADecliningDomainNeverShadows;

pub mod AnUnreadableEarlierClaimLeavesReachabilityUnresolved;
