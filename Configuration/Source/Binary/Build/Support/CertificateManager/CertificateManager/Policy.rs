//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Policy: validity policy
//!
//! ## Contract
//!
//! - `CAValidityDays::Const`: CA validity period (10 years).
//! - `ServerValidityDays::Const`: server certificate validity period (1 year).
//! - `RenewalThresholdDays::Const`: renewal threshold (30 days).
//!
//! ## Limits
//!
//! - Fixed constants; not configurable at runtime.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// CA validity period in days.
pub mod CAValidityDays;

/// Server certificate validity period in days.
pub mod ServerValidityDays;

/// Renewal threshold in days.
pub mod RenewalThresholdDays;
