//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Server: server certificates
//!
//! ## Contract
//!
//! - `GetServerCert::Fn(<Hostname>) -> Result<Arc<ServerConfig>>`: returns a
//!   cached server config or generates, caches and returns one; renews when the
//!   cached certificate is within the renewal threshold.
//! - `GenerateServerCert::Fn(<Hostname>) -> Result<ServerCertData>`: generates
//!   a self-signed certificate with DNS SANs for the hostname and `localhost`
//!   plus `127.0.0.1`.
//! - `ShouldRenew::Fn(<CertPEM>) -> bool`: true when the certificate expires
//!   within `RenewalThresholdDays` or cannot be parsed.
//! - `RenewCertificate::Fn(<Hostname>)`: evicts the cached certificate and
//!   generates a new one.
//! - `BuildServerConfig::Fn(<Hostname>) -> Result<Arc<ServerConfig>>`:
//!   convenience wrapper around `GetServerCert`.
//! - `GetCACertPEM::Fn() -> Option<Vec<u8>>`: cached CA certificate PEM.
//! - `GetServerCertInfo::Fn(<Hostname>) -> Option<CertificateInfo>` and
//!   `GetAllCerts::Fn() -> BBTreeMap<String, CertificateInfo>`: cached
//!   metadata.
//!
//! ## Limits
//!
//! - The CA is not used to sign server certificates.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Get or generate a server certificate.
pub mod GetServerCert;

/// Generate a self-signed server certificate.
pub mod GenerateServerCert;

/// Decide whether a certificate should be renewed.
pub mod ShouldRenew;

/// Force renewal of a server certificate.
pub mod RenewCertificate;

/// Build a `ServerConfig` for a hostname.
pub mod BuildServerConfig;

/// Get the cached CA certificate PEM.
pub mod GetCACertPEM;

/// Get metadata for one cached server certificate.
pub mod GetServerCertInfo;

/// Get metadata for all cached server certificates.
pub mod GetAllCerts;
