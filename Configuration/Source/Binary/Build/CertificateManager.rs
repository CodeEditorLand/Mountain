//! # Mountain::Binary::Build::CertificateManager: TLS certificate manager
//!
//! ## Contract
//!
//! - `InitializeCA()`: loads the CA certificate and key from the OS keyring, or
//!   generates and stores a self-signed ECDSA P-256 CA when absent.
//! - `GetServerCert(<Hostname>) -> Arc<ServerConfig>` and
//!   `BuildServerConfig(<Hostname>) -> Arc<ServerConfig>`: return a cached
//!   server config or generate one; renew when the cached certificate is within
//!   the renewal threshold.
//! - `RenewCertificate(<Hostname>)`: evicts the cached certificate and
//!   generates a new one.
//! - `ShouldRenew(<CertPem>) -> bool`: reports whether the certificate expires
//!   within `RenewalThresholdDays` or cannot be parsed.
//! - `GetCACertPEM() -> Option<Vec<u8>>`: returns the cached CA certificate in
//!   PEM format, or `None` before `InitializeCA`.
//! - `GetServerCertInfo(<Hostname>) -> Option<CertificateInfo>` and
//!   `GetAllCerts() -> HashMap<String, CertificateInfo>`: expose cached
//!   certificate metadata.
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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use anyhow::Result;
use chrono::{DateTime, Utc};
use rustls::ServerConfig;
use rustls_pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use keyring_core::{Entry, Error as KeyringError};
use x509_parser::extensions::ParsedExtension;

use crate::dev_log;

/// Certificate information for display and validation.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CertificateInfo {
	/// Certificate subject as rendered from the X.509 certificate
	pub subject:String,

	/// Certificate issuer as rendered from the X.509 certificate
	pub issuer:String,

	/// Validity start time as rendered from the X.509 certificate
	pub valid_from:String,

	/// Validity end time as rendered from the X.509 certificate
	pub valid_until:String,

	/// Whether this is a self-signed certificate
	pub is_self_signed:bool,

	/// Subject Alternative Names
	pub sans:Vec<String>,
}

/// Server certificate data including PEM formats and rustls configuration
#[derive(Clone)]
struct ServerCertData {
	/// Certificate in PEM format
	cert_pem:Vec<u8>,

	/// Private key in PEM format
	key_pem:Vec<u8>,

	/// rustls ServerConfig for serving TLS
	server_config:Arc<ServerConfig>,

	/// Certificate info
	info:CertificateInfo,

	/// Validity end time
	valid_until:DateTime<Utc>,
}

/// Main certificate manager for TLS infrastructure
///
/// Manages a root CA certificate and generates server certificates as needed.
/// The CA certificate is persisted in the OS keyring for security.
pub struct CertificateManager {
	/// Application identifier for keyring storage
	app_id:String,

	/// CA certificate PEM (cached from keyring)
	ca_cert:Option<Vec<u8>>,

	/// CA private key PEM (cached from keyring)
	ca_key:Option<Vec<u8>>,

	/// Cached server certificates (hostname -> cert data)
	server_certs:Arc<BBTreeMap<String, ServerCertData>>,
}

impl CertificateManager {
	/// Keyring service name for certificate storage
	const KeyringService:&'static str = "CodeEditorLand-TLS";

	/// Keyring entry name for CA certificate
	const KeyringCACertificate:&'static str = "ca_certificate";

	/// Keyring entry name for CA private key
	const KeyringCAKey:&'static str = "ca_private_key";

	/// Certificate validity period for CA (10 years)
	const CAValidityDays:i64 = 365 * 10;

	/// Certificate validity period for server certs (1 year)
	const ServerValidityDays:i64 = 365;

	/// Renewal threshold (renew if expiring within 30 days)
	pub const RenewalThresholdDays:i64 = 30;

	/// Create a new CertificateManager instance
	///
	/// # Arguments
	///
	/// * `app_id` - Application identifier for keyring storage
	///
	/// # Errors
	///
	/// Never returns `Err`; the `Result` matches the async constructor
	/// signature.
	///
	/// # Examples
	///
	/// ```rust,no_run
	/// # use Mountain::Binary::Build::CertificateManager::CertificateManager;
	/// # async fn example() -> anyhow::Result<()> {
	/// let cert_manager = CertificateManager::new("myapp").await?;
	/// # Ok(())
	/// # }
	/// ```
	pub async fn new(app_id:&str) -> Result<Self> {
		Ok(Self {
			app_id:app_id.to_string(),
			ca_cert:None,
			ca_key:None,
			server_certs:Arc::new(BBTreeMap::new()),
		})
	}

	/// Initialize or load the CA certificate
	///
	/// Attempts to load the CA certificate from the keyring.
	/// If not found, it generates a new self-signed CA and stores it.
	///
	/// # Errors
	///
	/// Returns an error when keyring access, CA generation or keyring storage
	/// fails.
	///
	/// # Examples
	///
	/// ```rust,no_run
	/// # use Mountain::Binary::Build::CertificateManager::CertificateManager;
	/// # async fn example() -> anyhow::Result<()> {
	/// let mut cert_manager = CertificateManager::new("myapp").await?;
	/// cert_manager.InitializeCA().await?;
	/// # Ok(())
	/// # }
	/// ```
	pub async fn InitializeCA(&mut self) -> Result<()> {
		match self.LoadCAFromKeyring()? {
			Some((cert, key)) => {
				dev_log!("security", "loading CA certificate from keyring");

				self.ca_cert = Some(cert.clone());

				self.ca_key = Some(key.clone());

				dev_log!("security", "CA certificate loaded successfully");
			},

			_ => {
				dev_log!(
					"security",
					"CA certificate not found in keyring, generating new CA"
				);

				let (cert, key) = self.GenerateCACert()?;

				// Store in keyring
				self.SaveCAToKeyring(&cert, &key)?;

				self.ca_cert = Some(cert.clone());

				self.ca_key = Some(key);

				dev_log!("security", "new CA certificate generated and stored");
			},
		}

		Ok(())
	}

	/// Generate a new self-signed CA certificate
	///
	/// Returns (certificate PEM, private key PEM) tuple.
	///
	/// The CA certificate:
	/// - Uses the rcgen default key algorithm (ECDSA P-256)
	/// - Has CA:TRUE basic constraint
	/// - Allows DigitalSignature, keyCertSign and CRLSign key usage
	/// - Is valid for 10 years
	fn GenerateCACert(&self) -> Result<(Vec<u8>, Vec<u8>)> {
		dev_log!("security", "generating new CA certificate");

		// Generate a basic key pair
		let key_pair = rcgen::KeyPair::generate()?;

		// Build certificate using rcgen API
		let mut params = rcgen::CertificateParams::default();

		params.is_ca = rcgen::IsCa::Ca(rcgen::BasicConstraints::Unconstrained);

		params.distinguished_name = rcgen::DistinguishedName::new();

		// Set validity period using current date
		let now = chrono::Utc::now();

		let not_before = rcgen::date_time_ymd(
			now.format("%Y").to_string().parse::<i32>().unwrap_or(2024),
			now.format("%m").to_string().parse::<u8>().unwrap_or(1),
			now.format("%d").to_string().parse::<u8>().unwrap_or(1),
		);

		params.not_before = not_before;

		let expiry = now + chrono::Duration::days(Self::CAValidityDays as i64);

		let not_after = rcgen::date_time_ymd(
			expiry.format("%Y").to_string().parse::<i32>().unwrap_or(2025),
			expiry.format("%m").to_string().parse::<u8>().unwrap_or(1),
			expiry.format("%d").to_string().parse::<u8>().unwrap_or(1),
		);

		params.not_after = not_after;

		params.key_usages = vec![
			rcgen::KeyUsagePurpose::DigitalSignature,
			rcgen::KeyUsagePurpose::KeyCertSign,
			rcgen::KeyUsagePurpose::CrlSign,
		];

		// Using CertificateParams directly with KeyPair (correct API for rcgen
		// 0.14.x)
		let cert = params.self_signed(&key_pair)?;

		// We want PEM format for the certificate manager
		let cert_pem = cert.pem();

		let key_pem = key_pair.serialize_pem();

		dev_log!("security", "CA certificate generated successfully");

		Ok((cert_pem.into_bytes(), key_pem.into_bytes()))
	}

	/// Get or generate a server certificate for a specific hostname
	///
	/// # Arguments
	///
	/// * `hostname` - The hostname (e.g., "code.editor.land")
	///
	/// # Returns
	///
	/// A rustls ServerConfig ready for HTTPS serving
	///
	/// # Errors
	///
	/// Returns an error when server certificate generation or parsing fails.
	///
	/// # Examples
	///
	/// ```rust,no_run
	/// # use Mountain::Binary::Build::CertificateManager::CertificateManager;
	/// # async fn example() -> anyhow::Result<()> {
	/// let mut cert_manager = CertificateManager::new("myapp").await?;
	/// cert_manager.InitializeCA().await?;
	/// let server_config = cert_manager.GetServerCert("code.editor.land").await?;
	/// # Ok(())
	/// # }
	/// ```
	pub async fn GetServerCert(
		&self,

		hostname:&str,
	) -> Result<Arc<ServerConfig>> {
		// Check cache first
		{
			let Cached = self.server_certs.read(hostname, |_, cert_data| {
				(cert_data.cert_pem.clone(), cert_data.server_config.clone())
			});

			match Cached {
				Some((CertPem, ServerConfig)) => {
					// Check if certificate is still valid
					if !self.ShouldRenew(&CertPem) {
						dev_log!(
							"security",
							"using cached server certificate for {}",
							hostname
						);

						return Ok(ServerConfig);
					}
				},

				None => {},
			}
		}

		// Generate or renew certificate
		dev_log!("security", "generating server certificate for {}", hostname);

		let cert_data = self.GenerateServerCert(hostname)?;

		// Cache the certificate
		{
			let _ = self
				.server_certs
				.insert(hostname.to_string(), cert_data.clone());
		}

		Ok(cert_data.server_config)
	}

	/// Generate a self-signed server certificate for `hostname`
	///
	/// The CA is not used to sign this certificate. The certificate includes:
	/// - Specified hostname as Common Name
	/// - Subject Alternative Names: DNS hostname, `localhost`, `127.0.0.1`
	/// - Valid for 1 year with automatic renewal
	/// - Server and client authentication EKUs
	fn GenerateServerCert(&self, hostname:&str) -> Result<ServerCertData> {
		// Build server certificate
		let mut params = rcgen::CertificateParams::default();

		params.distinguished_name.push(rcgen::DnType::CommonName, hostname);

		// Set validity period using current date
		let now = chrono::Utc::now();

		let not_before = rcgen::date_time_ymd(
			now.format("%Y").to_string().parse::<i32>().unwrap_or(2024),
			now.format("%m").to_string().parse::<u8>().unwrap_or(1),
			now.format("%d").to_string().parse::<u8>().unwrap_or(1),
		);

		params.not_before = not_before;

		let expiry = now + chrono::Duration::days(365);

		let not_after = rcgen::date_time_ymd(
			expiry.format("%Y").to_string().parse::<i32>().unwrap_or(2025),
			expiry.format("%m").to_string().parse::<u8>().unwrap_or(1),
			expiry.format("%d").to_string().parse::<u8>().unwrap_or(1),
		);

		params.not_after = not_after;

		// Add Subject Alternative Names for the hostname and localhost
		let HostName = rcgen::string::Ia5String::try_from(hostname.to_string())
			.or_else(|_| {
				rcgen::string::Ia5String::try_from("localhost".to_string())
			})?;

		params.subject_alt_names = vec![
			rcgen::SanType::DnsName(HostName),
			rcgen::SanType::DnsName(rcgen::string::Ia5String::try_from(
				"localhost".to_string(),
			)?),
			rcgen::SanType::IpAddress(std::net::IpAddr::V4(
				std::net::Ipv4Addr::LOCALHOST,
			)),
		];

		params.key_usages = vec![
			rcgen::KeyUsagePurpose::DigitalSignature,
			rcgen::KeyUsagePurpose::KeyEncipherment,
		];

		params.extended_key_usages = vec![
			rcgen::ExtendedKeyUsagePurpose::ServerAuth,
			rcgen::ExtendedKeyUsagePurpose::ClientAuth,
		];

		// Generate a self-signed certificate using the rcgen crate. The rcgen
		// API may change between versions — update the usage when upgrading.
		let key_pair = rcgen::KeyPair::generate()?;

		// Generate self-signed certificate using the params and key pair
		let cert = params.self_signed(&key_pair)?;

		// Get DER bytes for rustls using the rcgen `der()` and
		// `serialized_der()` methods.
		let server_cert_der = cert.der();

		let server_key_der = key_pair.serialized_der();

		// Store DER bytes for rustls; PEM is built separately for storage
		// and display.
		let cert_der:Vec<u8> = server_cert_der.to_vec();

		let key_der:Vec<u8> = server_key_der.to_vec();

		// Clone for cert info extraction
		let cert_der_for_info = cert_der.clone();

		// Create rustls configuration with owned data
		let cert_chain:Vec<CertificateDer<'static>> =
			vec![CertificateDer::from(cert_der)];

		// Parse private key - owned data
		let private_key_der =
			PrivatePkcs8KeyDer::try_from(key_der).map_err(|e| {
				anyhow::anyhow!("Failed to parse private key: {}", e)
			})?;

		let private_key = PrivateKeyDer::Pkcs8(private_key_der);

		// Generate PEM format for storage/display (rcgen provides .pem() and
		// .serialize_pem())
		let cert_pem:Vec<u8> = cert.pem().into_bytes();

		let key_pem:Vec<u8> = key_pair.serialize_pem().into_bytes();

		let mut server_config = ServerConfig::builder_with_provider(Arc::new(
			rustls::crypto::aws_lc_rs::default_provider(),
		))
		.with_safe_default_protocol_versions()
		.map_err(|e| {
			anyhow::anyhow!("Failed to select TLS protocol versions: {}", e)
		})?
		.with_no_client_auth()
		.with_single_cert(cert_chain, private_key)
		.map_err(|e| anyhow::anyhow!("Failed to create ServerConfig: {}", e))?;

		// Configure ALPN protocols for HTTP/2 and HTTP/1.1
		server_config.alpn_protocols =
			vec![b"h2".to_vec(), b"http/1.1".to_vec()];

		// Calculate certificate info - use cloned DER bytes
		let info = self.ExtractCertInfo(&cert_der_for_info, hostname, true)?;

		let valid_until =
			Utc::now() + chrono::Duration::days(Self::ServerValidityDays);

		dev_log!(
			"security",
			"server certificate generated for {} (valid until {})",
			hostname,
			valid_until
		);

		Ok(ServerCertData {
			cert_pem,
			info,
			key_pem,
			server_config:Arc::new(server_config),
			valid_until,
		})
	}

	/// Load CA certificate and key from keyring
	///
	/// Returns Some((cert_pem, key_pem)) if found, None otherwise.
	fn LoadCAFromKeyring(&self) -> Result<Option<(Vec<u8>, Vec<u8>)>> {
		let keyring_entry_cert = Entry::new(
			Self::KeyringService,
			&format!("{}:{}", self.app_id, Self::KeyringCACertificate),
		)
		.map_err(|e| {
			anyhow::anyhow!("Failed to create keyring entry: {}", e)
		})?;

		let keyring_entry_key = Entry::new(
			Self::KeyringService,
			&format!("{}:{}", self.app_id, Self::KeyringCAKey),
		)
		.map_err(|e| {
			anyhow::anyhow!("Failed to create keyring entry: {}", e)
		})?;

		let cert = match keyring_entry_cert.get_password() {
			Ok(s) => s.into_bytes(),

			Err(KeyringError::NoEntry) => return Ok(None),

			Err(e) => return Err(e.into()),
		};

		let key = keyring_entry_key
			.get_password()
			.map_err(|e| {
				anyhow::anyhow!("Failed to load CA key from keyring: {}", e)
			})?
			.into_bytes();

		dev_log!("security", "CA certificate loaded from keyring");

		Ok(Some((cert, key)))
	}

	/// Save CA certificate and key to keyring
	fn SaveCAToKeyring(&self, cert:&[u8], key:&[u8]) -> Result<()> {
		let keyring_entry_cert = Entry::new(
			Self::KeyringService,
			&format!("{}:{}", self.app_id, Self::KeyringCACertificate),
		)
		.map_err(|e| {
			anyhow::anyhow!("Failed to create keyring entry: {}", e)
		})?;

		let keyring_entry_key = Entry::new(
			Self::KeyringService,
			&format!("{}:{}", self.app_id, Self::KeyringCAKey),
		)
		.map_err(|e| {
			anyhow::anyhow!("Failed to create keyring entry: {}", e)
		})?;

		// Store as PEM strings
		let cert_str = String::from_utf8(cert.to_vec())
			.map_err(|e| anyhow::anyhow!("Invalid CA cert UTF-8: {}", e))?;

		let key_str = String::from_utf8(key.to_vec())
			.map_err(|e| anyhow::anyhow!("Invalid CA key UTF-8: {}", e))?;

		keyring_entry_cert.set_password(&cert_str).map_err(|e| {
			anyhow::anyhow!("Failed to save CA cert to keyring: {}", e)
		})?;

		keyring_entry_key.set_password(&key_str).map_err(|e| {
			anyhow::anyhow!("Failed to save CA key to keyring: {}", e)
		})?;

		dev_log!("security", "CA certificate saved to keyring");

		Ok(())
	}

	/// Check if a certificate should be renewed
	///
	/// Returns true if the certificate is expiring within
	/// `RenewalThresholdDays`, or if its validity cannot be parsed.
	pub fn ShouldRenew(&self, cert_pem:&[u8]) -> bool {
		match self.CheckCertValidity(cert_pem) {
			Ok(result) => result.ShouldRenew,

			Err(_) => {
				// If we can't parse validity, err on the side of renewal
				dev_log!(
					"security",
					"warn: could not parse certificate validity, forcing \
					 renewal"
				);

				true
			},
		}
	}

	/// Force renewal of a server certificate
	///
	/// # Arguments
	///
	/// * `hostname` - The hostname whose certificate should be renewed
	///
	/// # Errors
	///
	/// Returns an error when server certificate generation fails.
	///
	/// # Examples
	///
	/// ```rust,no_run
	/// # use Mountain::Binary::Build::CertificateManager::CertificateManager;
	/// # async fn example() -> anyhow::Result<()> {
	/// let mut cert_manager = CertificateManager::new("myapp").await?;
	/// cert_manager.InitializeCA().await?;
	/// cert_manager.RenewCertificate("code.editor.land").await?;
	/// # Ok(())
	/// # }
	/// ```
	pub async fn RenewCertificate(&mut self, hostname:&str) -> Result<()> {
		dev_log!("security", "forcing renewal of certificate for {}", hostname);

		// Remove from cache
		self.server_certs.remove(hostname);

		// Generate new certificate
		let cert_data = self.GenerateServerCert(hostname)?;

		// Cache the new certificate
		let _ = self.server_certs.insert(hostname.to_string(), cert_data);

		dev_log!("security", "certificate renewed for {}", hostname);

		Ok(())
	}

	/// Build a ServerConfig for a specific hostname
	///
	/// This is a convenience wrapper around GetServerCert().
	///
	/// # Arguments
	///
	/// * `hostname` - The hostname (e.g., "code.editor.land")
	///
	/// # Errors
	///
	/// Propagates errors from `GetServerCert`.
	///
	/// # Examples
	///
	/// ```rust,no_run
	/// # use Mountain::Binary::Build::CertificateManager::CertificateManager;
	/// # async fn example() -> anyhow::Result<()> {
	/// let mut cert_manager = CertificateManager::new("myapp").await?;
	/// cert_manager.InitializeCA().await?;
	/// let server_config =
	/// 	cert_manager.BuildServerConfig("code.editor.land").await?;
	/// # Ok(())
	/// # }
	/// ```
	pub async fn BuildServerConfig(
		&self,

		hostname:&str,
	) -> Result<Arc<ServerConfig>> {
		self.GetServerCert(hostname).await
	}

	/// Get the CA certificate in PEM format
	///
	/// This can be used to install the CA in the system trust store
	/// or configure the webview to trust it.
	///
	/// # Returns
	///
	/// CA certificate PEM, or None if CA is not initialized
	///
	/// # Examples
	///
	/// ```rust,no_run
	/// # use Mountain::Binary::Build::CertificateManager::CertificateManager;
	/// # async fn example() -> anyhow::Result<()> {
	/// let mut cert_manager = CertificateManager::new("myapp").await?;
	/// cert_manager.InitializeCA().await?;
	/// let ca_cert = cert_manager.GetCACertPEM().unwrap();
	/// println!("CA Certificate:\n{}", String::from_utf8_lossy(&ca_cert));
	/// # Ok(())
	/// # }
	/// ```
	pub fn GetCACertPEM(&self) -> Option<Vec<u8>> { self.ca_cert.clone() }

	/// Get information about a server certificate
	///
	/// # Arguments
	///
	/// * `hostname` - The hostname (e.g., "code.editor.land")
	///
	/// # Returns
	///
	/// CertificateInfo if the certificate exists
	///
	/// # Examples
	///
	/// ```rust,no_run
	/// # use Mountain::Binary::Build::CertificateManager::CertificateManager;
	/// # async fn example() -> anyhow::Result<()> {
	/// let mut cert_manager = CertificateManager::new("myapp").await?;
	/// cert_manager.InitializeCA().await?;
	/// cert_manager.GetServerCert("code.editor.land").await?;
	/// let info = cert_manager.GetServerCertInfo("code.editor.land").unwrap();
	/// println!("Certificate valid until: {}", info.valid_until);
	/// # Ok(())
	/// # }
	/// ```
	pub fn GetServerCertInfo(&self, hostname:&str) -> Option<CertificateInfo> {
		self.server_certs.read(hostname, |_, d| d.info.clone())
	}

	/// Get all cached server certificates
	///
	/// # Returns
	///
	/// A HashMap mapping hostnames to certificate info
	///
	/// # Examples
	///
	/// ```rust,no_run
	/// # use Mountain::Binary::Build::CertificateManager::CertificateManager;
	/// # async fn example() -> anyhow::Result<()> {
	/// let mut cert_manager = CertificateManager::new("myapp").await?;
	/// cert_manager.InitializeCA().await?;
	/// cert_manager.GetServerCert("code.editor.land").await?;
	/// cert_manager.GetServerCert("api.editor.land").await?;
	/// let all_certs = cert_manager.GetAllCerts();
	/// for (hostname, info) in all_certs {
	/// 	println!("{}: valid until {}", hostname, info.valid_until);
	/// }
	/// # Ok(())
	/// # }
	/// ```
	pub fn GetAllCerts(&self) -> HashMap<String, CertificateInfo> {
		self.server_certs
			.range_cloned::<String, _>(..)
			.map(|(K, V)| (K, V.info))
			.collect()
	}

	/// Convert DER certificate to PEM format
	fn CertDERToPEM(der:&[u8]) -> Result<Vec<u8>> {
		let pem = pem::Pem::new("CERTIFICATE".to_string(), der.to_vec());

		let pem_str = pem::encode(&pem);

		Ok(pem_str.into_bytes())
	}

	/// Convert DER private key to PEM format
	fn PrivateKeyDERToPEM(der:&[u8]) -> Result<Vec<u8>> {
		let pem = pem::Pem::new("PRIVATE KEY".to_string(), der.to_vec());

		let pem_str = pem::encode(&pem);

		Ok(pem_str.into_bytes())
	}

	/// Convert PEM to DER
	fn PEMToDER(pem:&[u8], label:&str) -> Result<Vec<u8>> {
		let pem_str = String::from_utf8(pem.to_vec())
			.map_err(|e| anyhow::anyhow!("Invalid PEM UTF-8: {}", e))?;

		let pem = pem::parse(&pem_str)
			.map_err(|e| anyhow::anyhow!("Failed to parse PEM: {}", e))?;

		if pem.tag() != label {
			return Err(anyhow::anyhow!(
				"Expected PEM label '{}', found '{}'",
				label,
				pem.tag()
			));
		}

		Ok(pem.contents().to_vec())
	}

	/// Extract certificate information from DER data; `is_ca` is stored as
	/// `CertificateInfo::is_self_signed`.
	fn ExtractCertInfo(
		&self,

		cert_der:&[u8],

		hostname:&str,

		is_ca:bool,
	) -> Result<CertificateInfo> {
		// Parse the X.509 certificate to extract information
		let cert = x509_parser::parse_x509_certificate(cert_der)
			.map_err(|e| anyhow::anyhow!("Failed to parse certificate: {}", e))?
			.1;

		let subject = cert.subject().to_string();

		let issuer = cert.issuer().to_string();

		let valid_from = cert.validity().not_before.to_string();

		let valid_until = cert.validity().not_after.to_string();

		// Extract Subject Alternative Names
		let mut sans = vec![
			hostname.to_string(),
			"127.0.0.1".to_string(),
			"::1".to_string(),
		];

		let san_extension =
			cert.extensions()
				.iter()
				.find(|e| {
					e.oid == x509_parser::oid_registry::OID_X509_EXT_SUBJECT_ALT_NAME
				});

		match san_extension {
			Some(ext) => {
				let Parsed = ext.parsed_extension();

				match Parsed {
					ParsedExtension::SubjectAlternativeName(sans_list) => {
						sans = SanNames(&sans_list.general_names);
					},

					_ => {},
				}
			},

			None => {},
		}

		Ok(CertificateInfo {
			is_self_signed:is_ca,
			issuer,
			sans,
			subject,
			valid_from,
			valid_until,
		})
	}

	/// Check certificate validity and renewal status
	fn CheckCertValidity(&self, cert_pem:&[u8]) -> Result<CertValidityResult> {
		let cert_der = Self::PEMToDER(cert_pem, "CERTIFICATE")?;

		let cert = x509_parser::parse_x509_certificate(&cert_der)
			.map_err(|e| anyhow::anyhow!("Failed to parse certificate: {}", e))?
			.1;

		let not_after_chrono = Self::ParseNotAfter(&cert.validity().not_after)?;

		let now = chrono::Utc::now();

		let is_valid = now <= not_after_chrono;

		let days_until_expiry = (not_after_chrono - now).num_days();

		let ShouldRenew = days_until_expiry <= Self::RenewalThresholdDays;

		Ok(CertValidityResult {
			ShouldRenew,
			days_until_expiry,
			is_valid,
			not_after:not_after_chrono,
		})
	}

	/// Parse X.509 not_after time to chrono DateTime
	fn ParseNotAfter(
		not_after:&x509_parser::time::ASN1Time,
	) -> Result<DateTime<Utc>> {
		// Convert from string representation using x509_parser ASN1Time
		let timestamp =
			Self::NotAsUnixTimestamp(not_after).ok_or_else(|| {
				anyhow::anyhow!("Failed to convert not_after to timestamp")
			})?;

		DateTime::from_timestamp(timestamp, 0)
			.ok_or_else(|| anyhow::anyhow!("Invalid timestamp"))
			.map(|dt| dt.to_utc())
	}

	/// Helper function to convert ASN1Time to Unix timestamp
	fn NotAsUnixTimestamp(
		not_after:&x509_parser::time::ASN1Time,
	) -> Option<i64> {
		// Try to use the to_unix() method if available
		// This is a compatibility layer for different x509_parser versions
		let time_str = not_after.to_string();

		// Parse manually for now as fallback
		// Format is typically YYYYMMDDHHMMSSZ or similar
		let dt =
			chrono::NaiveDateTime::parse_from_str(&time_str, "%Y%m%d%H%M%SZ")
				.or_else(|_| {
					chrono::NaiveDateTime::parse_from_str(
						&time_str,
						"%Y%m%d%H%M%S",
					)
				})
				.or_else(|_| {
					chrono::NaiveDateTime::parse_from_str(
						&format!("{}000000", time_str),
						"%Y%m%d%H%M%S",
					)
				})
				.ok()?;

		Some(dt.and_utc().timestamp())
	}
}

/// Certificate validity check result
#[derive(Debug, Clone)]
struct CertValidityResult {
	/// Whether the certificate is currently valid
	is_valid:bool,

	/// Days until expiry (negative if expired)
	days_until_expiry:i64,

	/// Whether renewal is recommended
	ShouldRenew:bool,

	/// Certificate expiry time
	not_after:DateTime<Utc>,
}

/// Proves PEM encoding and decoding round-trip certificate and private-key
/// bytes.
#[cfg(test)]
mod Test {
	use super::*;

	/// Proves `CertDERToPEM` wraps DER in a CERTIFICATE PEM block and
	/// `PEMToDER` recovers the original bytes.
	#[test]
	fn test_pem_encoding() {
		let test_data = b"test certificate data";

		let pem = CertificateManager::CertDERToPEM(test_data).unwrap();

		assert!(
			String::from_utf8_lossy(&pem)
				.contains("-----BEGIN CERTIFICATE-----")
		);

		assert!(
			String::from_utf8_lossy(&pem).contains("-----END CERTIFICATE-----")
		);

		let recovered =
			CertificateManager::PEMToDER(&pem, "CERTIFICATE").unwrap();

		assert_eq!(recovered, test_data);
	}

	/// Proves `PrivateKeyDERToPEM` wraps DER in a PRIVATE KEY PEM block and
	/// `PEMToDER` recovers the original bytes.
	#[test]
	fn test_private_key_pem_encoding() {
		let test_data = b"test private key data";

		let pem = CertificateManager::PrivateKeyDERToPEM(test_data).unwrap();

		assert!(
			String::from_utf8_lossy(&pem)
				.contains("-----BEGIN PRIVATE KEY-----")
		);

		assert!(
			String::from_utf8_lossy(&pem).contains("-----END PRIVATE KEY-----")
		);

		let recovered =
			CertificateManager::PEMToDER(&pem, "PRIVATE KEY").unwrap();

		assert_eq!(recovered, test_data);
	}
}

/// The text form of the DNS and IP subject alternative names a certificate
/// carries; other SAN variants are dropped.
///
/// The certificate's SAN extension is optional and its entries are a closed
/// union of address families; both facts are decided here rather than in the
/// method that reads the certificate, so the extraction site stays one call.
fn SanNames(Names:&[x509_parser::extensions::GeneralName<'_>]) -> Vec<String> {
	Names
		.iter()
		.filter_map(|Each| {
			match Each {
				x509_parser::extensions::GeneralName::DNSName(Dns) => {
					Some(Dns.to_string())
				},

				x509_parser::extensions::GeneralName::IPAddress(Address) => {
					Some(AddressText(Address.as_ref()))
				},

				_ => None,
			}
		})
		.collect()
}

/// Render one address SAN as text: a dotted quad for 4 octets, colon-separated
/// leading octets for 16, or `?` otherwise.
fn AddressText(Octets:&[u8]) -> String {
	match Octets.len() {
		4 => format!("{}.{}.{}.{}", Octets[0], Octets[1], Octets[2], Octets[3]),

		16 => {
			format!(
				"::{}:{}:{}:{}:{}",
				Octets[0], Octets[1], Octets[2], Octets[3], Octets[4]
			)
		},

		_ => "?".to_string(),
	}
}
