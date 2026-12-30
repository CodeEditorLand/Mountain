//! # LibraryMountain::Binary::Build::Support::CertificateManager: TLS certificate manager
//!
//! ## Contract
//!
//! - `CertificateManager::Lifecycle::InitializeCA::Fn()`: loads the CA
//!   certificate and key from the OS keyring, or generates and stores a
//!   self-signed ECDSA P-256 CA when absent.
//! - `CertificateManager::Server::GetServerCert::Fn(<Hostname>) ->
//!   Arc<ServerConfig>` and
//!   `CertificateManager::Server::BuildServerConfig::Fn(<Hostname>) ->
//!   Arc<ServerConfig>`: return a cached server config or generate one; renew
//!   when the cached certificate is within the renewal threshold.
//! - `CertificateManager::Server::RenewCertificate::Fn(<Hostname>)`: evicts the
//!   cached certificate and generates a new one.
//! - `CertificateManager::Server::ShouldRenew::Fn(<CertPEM>) -> bool`: reports
//!   whether the certificate expires within `RenewalThresholdDays` or cannot be
//!   parsed.
//! - `CertificateManager::Server::GetCACertPEM::Fn() -> Option<Vec<u8>>`:
//!   returns the cached CA certificate in PEM format, or `None` before
//!   `InitializeCA`.
//! - `CertificateManager::Server::GetServerCertInfo::Fn(<Hostname>) ->
//!   Option<CertificateInfo>` and
//!   `CertificateManager::Server::GetAllCerts::Fn() -> BBTreeMap<String,
//!   CertificateInfo>`: expose cached certificate metadata.
//! - `MUST NOT` log or expose private keys.
//! - Refuses keyring, key-generation and parsing failures as `anyhow::Error`
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Server certificates are self-signed (`params.self_signed`), not signed by
//!   the stored CA; the CA is generated and persisted but not used to sign.
//! - The server certificate cache is in memory only; it does not persist across
//!   restarts.
//! - Generated server certificates carry DNS SANs for the hostname and
//!   `localhost` plus `127.0.0.1`; they do not add `::1`.
//! - `GetCACertPEM` returns `None` until `InitializeCA` has run.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Certificate metadata for display and validation.
pub mod CertificateInfo;

/// Server certificate data with PEM, rustls config and metadata.
pub mod ServerCertData;

/// Certificate validity check result.
pub mod CertValidityResult;

/// The certificate manager and its lifecycle, server, encoding, validity,
/// keyring and policy leaves.
pub mod CertificateManager;
