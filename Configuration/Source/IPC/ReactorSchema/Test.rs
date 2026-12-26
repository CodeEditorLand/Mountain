//! # LibraryMountain::IPC::ReactorSchema::Test: canonical schema plane tests
//!
//! Leaves: `CanonicalShape`, `VscodeApiCoverage`, `VscodeDtsCoverage`,
//! `EffectClaimsCoverage`, `RpcCoverage` (`Water_Generated`),
//! `DescriptorCoverage` (`ReactorCommands`), `DomainCoverage`
//! (`ReactorDomainCommands`), `ReverseCoverage` and the `Support` helpers.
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

mod DomainCoverage;

mod ReverseCoverage;

mod Support;

mod VscodeApiCoverage;

mod VscodeDtsCoverage;

#[cfg(feature = "Water_Generated")]
mod RpcCoverage;

#[cfg(feature = "ReactorCommands")]
mod DescriptorCoverage;
