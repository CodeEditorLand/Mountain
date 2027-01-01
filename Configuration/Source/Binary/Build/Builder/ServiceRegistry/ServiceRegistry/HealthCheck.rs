//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::HealthCheck: HTTP health probe
//!
//! ## Contract
//!
//! - `HealthCheck(<Name>) -> Result<bool, Box<dyn Error + Send + Sync>>`: sends
//!   a plain HTTP `GET` to `127.0.0.1:<port>` at the service's
//!   `HealthCheckPath` (default `/health`) and returns `Ok(true)` only when the
//!   response contains `HTTP/1.1 200` or `HTTP/1.0 200`; an unknown name
//!   returns `Err`, and connection/write/read failures return `Ok(false)`.
//!
//! ## Limits
//!
//! - Plain HTTP only; no TLS or timeout beyond the Tokio defaults.

impl ServiceRegistryServiceRegistry {

	/// Performs an HTTP health check against a registered service.
	///
	/// Sends a plain HTTP `GET` to `127.0.0.1:<port>` at the service's
	/// `HealthCheckPath` (default `/health`) and returns `Ok(true)` only when
	/// the response contains `HTTP/1.1 200` or `HTTP/1.0 200`.
	///
	/// # Errors
	///
	/// Returns `Err` when `name` is not registered. Connection, write and read
	/// failures return `Ok(false)`.
	pub async fn HealthCheck(
		&self,

		name:&str,
	) -> Result<bool, Box<dyn std::error::Error + Send + Sync>> {
		let service = self
			.lookup(name)
			.ok_or_else(|| format!("Service {} not found", name))?;

		let health_path =
			service.HealthCheckPath.as_deref().unwrap_or("/health");

		let addr = format!("127.0.0.1:{}", service.port);

		dev_log!(
			"lifecycle",

			"[ServiceRegistry] Performing health check for {} at {}:{}",

			name,

			addr,

			health_path
		);

		// Try to connect to the service
		match TcpStream::connect(&addr).await {
			Ok(mut stream) => {
				// Send simple HTTP GET request
				let request = format!(
					"GET {} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\n\r\n",

					health_path, service.port
				);

				match stream.write_all(request.as_bytes()).await {
					Ok(_) => {
						// Try to read response
						let mut buffer = [0u8; 1024];

						match stream.read(&mut buffer).await {
							Ok(n) => {
								let response =
									String::from_utf8_lossy(&buffer[..n]);

								let is_healthy = response
									.contains("HTTP/1.1 200")

									|| response.contains("HTTP/1.0 200");

								if is_healthy {
									dev_log!(
										"lifecycle",

										"[ServiceRegistry] Service {} is \
										 healthy",
										name
									);
								} else {
									dev_log!(
										"lifecycle",

										"warn: [ServiceRegistry] Service {} \
										 health check failed: not 200",
										name
									);
								}

								Ok(is_healthy)
							},

							Err(e) => {
								dev_log!(
									"lifecycle",

									"warn: [ServiceRegistry] Service {} \
									 health check failed to read: {}",
									name,

									e
								);

								Ok(false)
							},
						}
					},

					Err(e) => {
						dev_log!(
							"lifecycle",

							"warn: [ServiceRegistry] Service {} health check \
							 failed to write: {}",
							name,

							e
						);

						Ok(false)
					},
				}
			},

			Err(e) => {
				dev_log!(
					"lifecycle",

					"warn: [ServiceRegistry] Service {} health check failed \
					 to connect: {}",
					name,

					e
				);

				Ok(false)
			},
		}
	}
}

use tokio::{
	io::{AsyncReadExt, AsyncWriteExt},
	net::TcpStream,
};

use super::ServiceRegistryServiceRegistry;

use crate::dev_log;
