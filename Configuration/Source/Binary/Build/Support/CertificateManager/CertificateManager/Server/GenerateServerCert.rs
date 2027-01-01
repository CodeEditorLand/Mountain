//! # LibraryMountain::Binary::Build::Support::CertificateManager::CertificateManager::Server::GenerateServerCert: generate a server cert
//!
//! ## Contract
//!
//! - `GenerateServerCert(<Hostname>) -> Result<ServerCertData>`: generates a
//!   self-signed certificate with the hostname as Common Name, DNS SANs for the
//!   hostname and `localhost`, IP SAN `127.0.0.1`, server/client-auth EKUs, a
//!   rustls `ServerConfig` with `h2`/`http/1.1` ALPN and extracted metadata.
//!
//! ## Limits
//!
//! - The CA is not used to sign this certificate; key generation, parsing and
//!   config-build failures propagate as `anyhow::Error`.

impl CertificateManagerCertificateManager {

	/// Generate a self-signed server certificate for `hostname`
	///
	/// The CA is not used to sign this certificate. The certificate includes:
	/// - Specified hostname as Common Name
	/// - Subject Alternative Names: DNS hostname, `localhost`, `127.0.0.1`
	/// - Valid for 1 year with automatic renewal
	/// - Server and client authentication EKUs
	pub(super) fn GenerateServerCert(
		&self,

		hostname:&str,
	) -> Result<ServerCertData> {
		// Build server certificate
		let mut params = rcgen::CertificateParams::default();

		params.distinguished_name.push(rcgen::DnType::CommonName, hostname);

		// Set validity period using current date
		let now = chrono::Utc::now();

		params.not_before = rcgen::date_time_ymd(
			now.format("%Y").to_string().parse::<i32>().unwrap_or(2024),

			now.format("%m").to_string().parse::<u8>().unwrap_or(1),

			now.format("%d").to_string().parse::<u8>().unwrap_or(1),
		);

		let expiry = now + chrono::Duration::days(365);

		params.not_after = rcgen::date_time_ymd(
			expiry.format("%Y").to_string().parse::<i32>().unwrap_or(2025),

			expiry.format("%m").to_string().parse::<u8>().unwrap_or(1),

			expiry.format("%d").to_string().parse::<u8>().unwrap_or(1),
		);

		// Add Subject Alternative Names for the hostname and localhost

		params.subject_alt_names = vec![
			rcgen::SanType::DnsName(
				rcgen::string::Ia5String::try_from(hostname.to_string())
					.or_else(|_| {
						rcgen::string::Ia5String::try_from(
							"localhost".to_string(),
						)
					})?,
			),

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

		// Clone for cert info extraction
		let cert_der_for_info = cert_der.clone();

		// Create rustls configuration with owned data
		let cert_chain:Vec<CertificateDer<'static>> =
			vec![CertificateDer::from(cert_der)];

		// Parse private key - owned data

		let private_key = PrivateKeyDer::Pkcs8(
			PrivatePkcs8KeyDer::try_from({
				let Eliminated:Vec<u8> = server_key_der.to_vec();

				Eliminated
			})
			.map_err(|e| {
				anyhow::anyhow!("Failed to parse private key: {}", e)
			})?,
		);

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

		let valid_until = chrono::Utc::now()

			+ chrono::Duration::days(Self::ServerValidityDays);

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
}

use std::sync::Arc;

use anyhow::Result;

use rustls::ServerConfig;

use rustls_pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};

use super::super::CertificateManagerCertificateManager;

use crate::{
	Binary::Build::Support::CertificateManager::ServerCertData::CertificateManagerServerCertData as ServerCertData,
	dev_log,
};
