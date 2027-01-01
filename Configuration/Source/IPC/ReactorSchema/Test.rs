//! # LibraryMountain::IPC::ReactorSchema::Test: canonical schema plane tests
//!
//! Leaves: `CanonicalShape`, `ProjectionConsistency`, `VSCodeAPICoverage`,
//! `VSCodeDtsCoverage`, `EffectClaimsCoverage`, `RPCCoverage`
//! (`Surface_Generated`), `DescriptorCoverage` (`ReactorCommands`),
//! `DomainCoverage` (`ReactorDomainCommands`), `ReverseCoverage` and the
//! `Support` helpers.
//!
//! ## Contract
//!
//! - Every test iterates the live embedded facts or generated tables; no method
//!   is hand-listed.
//!
//! ## Limits
//!
//! - Tests assert declared metadata only; they do not execute handlers or prove
//!   behavioural parity.

mod CanonicalShape;

mod EffectClaimsCoverage;

mod ProjectionConsistency;

mod DomainCoverage;

mod ReverseCoverage;

mod Support;

mod VSCodeAPICoverage;

mod VSCodeDtsCoverage;

#[cfg(feature = "Surface_Generated")]
mod RPCCoverage;

#[cfg(feature = "ReactorCommands")]
mod DescriptorCoverage;
