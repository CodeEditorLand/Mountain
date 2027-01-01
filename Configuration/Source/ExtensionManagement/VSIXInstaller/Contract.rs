//! # LibraryMountain::ExtensionManagement::VSIXInstaller::Contract: installer contracts
//!
//! ## Contract
//!
//! - `InstallOutcome::ContractInstallOutcome`: everything an IPC handler needs
//!   after a successful install.
//! - `ManifestFacts::ContractManifestFacts`: publisher, name and version facts
//!   from a manifest.
//! - `InstallError::ContractInstallError`: distinct install failure shapes.
//! - `SignatureReport::ContractSignatureReport`: evidence from a verified VSIX
//!   signature and the signer's trust state; `SignatureReport::TrustEvaluation`
//!   records, per check beyond integrity, whether it was evaluated
//!   (`TrustCheck::Passed`) or why not (`TrustCheck::NotEvaluated(TrustGap)`),
//!   so a missing chain/revocation/timestamp check is an explicit typed gap,
//!   never a pass.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each type.

/// Everything an IPC handler needs after a successful install.
pub mod InstallOutcome;

/// Manifest facts needed before writing files.
pub mod ManifestFacts;

/// Distinct install error shapes.
pub mod InstallError;

/// Evidence from a verified VSIX signature and its signer trust state.
pub mod SignatureReport;
