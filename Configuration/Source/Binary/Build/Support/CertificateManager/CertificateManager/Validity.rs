//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Validity: X.509 parsing
//!
//! ## Contract
//!
//! - `ExtractCertInfo::Fn(<Der>, <Hostname>, <IsCa>) ->
//!   Result<CertificateInfo>`: parses subject, issuer, validity and SANs;
//!   `IsCa` is stored as `is_self_signed`.
//! - `CheckCertValidity::Fn(<Pem>) -> Result<CertValidityResult>`: parses
//!   `not_after` and computes validity and renewal status.
//! - `ParseNotAfter::Fn(<Asn1Time>) -> Result<DateTime<Utc>>`: converts X.509
//!   `not_after` to chrono.
//! - `NotAsUnixTimestamp::Fn(<Asn1Time>) -> Option<i64>`: converts X.509 time
//!   to a Unix timestamp.
//! - `SanNames::Fn(<GeneralNames>) -> Vec<String>` and
//!   `AddressText::Fn(<Octets>) -> String`: render SAN entries as text.
//!
//! ## Limits
//!
//! - Other SAN variants are dropped; unparseable times force renewal upstream.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Extract certificate metadata from DER bytes.
pub mod ExtractCertInfo;

/// Check certificate validity and renewal status.
pub mod CheckCertValidity;

/// Parse X.509 `not_after` to chrono.
pub mod ParseNotAfter;

/// Convert an X.509 time to a Unix timestamp.
pub mod NotAsUnixTimestamp;

/// Render DNS and IP subject alternative names.
pub mod SanNames;

/// Render one IP address SAN as text.
pub mod AddressText;
