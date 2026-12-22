//! # LibraryMountain::Vine::Server::Initialize: start the gRPC servers
//!
//! ## Contract
//!
//! - `Initialize(<ApplicationHandle>, <MountainAddressString>,
//!   <CocoonAddressString>) -> Result<(), VineError>`: validates both socket
//!   addresses, retrieves `Arc<ApplicationRunTime>` from Tauri state, builds
//!   `MountainVinegRPCService` and `CocoonServiceImpl`, and spawns a detached
//!   tonic task serving both on `<MountainAddressString>` with a 4 MB message
//!   limit.
//! - `MUST` validate both addresses before spawning: non-empty, at most 256
//!   characters, parseable; a port below 1024 only logs a warning.
//! - `MUST NOT` bind `<CocoonAddressString>`: it is validated and logged as the
//!   remote Cocoon endpoint only.
//! - Refuses an empty, overlong or unparseable address with `VineError`
//!   (`InvalidMessageFormat` / `AddressParseError`) and a missing runtime with
//!   `VineError::InternalLockError` (mechanism: `Result` + `match`).
//!
//! ## Limits
//!
//! - Does not await server startup or report a later bind failure: the detached
//!   task logs errors independently.
//! - Does not check that Cocoon is reachable on the validated Cocoon address.
use std::{net::SocketAddr, sync::Arc};

use tauri::{AppHandle, Manager};

use tonic::{service::interceptor::InterceptedService, transport::Server};

use Vine::{
	Error::VineError,
	Generated::{
		cocoon_service_server::CocoonServiceServer,
		mountain_service_server::MountainServiceServer,
	},
};

use super::MountainVinegRPCService::MountainVinegRPCService;

use crate::{
	RPC::CocoonService::CocoonServiceImpl,
	RunTime::ApplicationRunTime::ApplicationRunTime,
	dev_log,
};

/// Server configuration constants
mod ServerConfig {
	use std::time::Duration;

	/// Default port for MountainService server
	pub const DefaultMountainPort:u16 = 50051;

	/// Default port for CocoonService server
	pub const DefaultCocoonPort:u16 = 50052;

	/// Maximum concurrent connections per server
	pub const MaxConnections:usize = 100;

	/// Connection timeout duration
	pub const ConnectionTimeout:Duration = Duration::from_secs(30);

	/// Default message size limit, kept in lockstep with the Vine client's
	/// [`Vine::Client::Shared::Message::Const`] (4MB)
	pub const MaxMessageSize:usize = Vine::Client::Shared::Message::Const;
}

/// Validates a socket address string and parses it into a `SocketAddr`.
///
/// # Errors
///
/// Returns `VineError::InvalidMessageFormat` when the address is empty or
/// longer than 256 characters, and `VineError::AddressParseError` when it
/// cannot be parsed.
fn ValidateSocketAddress(
	AddressString:&str,

	ServerName:&str,
) -> Result<SocketAddr, VineError> {

	if AddressString.is_empty() {
		return Err(VineError::InvalidMessageFormat(format!(
			"{} address cannot be empty",

			ServerName
		)));
	}

	if AddressString.len() > 256 {
		return Err(VineError::InvalidMessageFormat(format!(
			"{} address exceeds maximum length (256 characters)",

			ServerName
		)));
	}

	match AddressString.parse::<SocketAddr>() {
		Ok(addr) => {
			// Loopback-only bind assertion.
			if !addr.ip().is_loopback() {
				return Err(VineError::InvalidMessageFormat(format!(
					"{} may only bind a loopback address, got {}",

					ServerName, addr
				)));
			}

			// Validate port is within valid range
			if addr.port() < 1024 {
				dev_log!(
					"grpc",

					"warn: [VineServer] {} using privileged port {}, this may \
					 require elevated privileges",
					ServerName,

					addr.port()
				);
			}

			Ok(addr)
		},

		Err(e) => Err(VineError::AddressParseError(e)),
	}
}

/// Initializes and starts the gRPC servers on detached tasks.
///
/// Validates both addresses, retrieves `ApplicationRunTime` from Tauri state,
/// builds `MountainVinegRPCService` and `CocoonServiceImpl`, and serves both
/// on the Mountain address. The Cocoon address is validated and logged only;
/// Cocoon's own server is started by Cocoon.
///
/// # Errors
///
/// Returns a `VineError` when either address is empty, longer than 256
/// characters or unparseable, or when `ApplicationRunTime` is not in Tauri
/// state.
pub fn Initialize(
	ApplicationHandle:AppHandle,

	MountainAddressString:String,

	CocoonAddressString:String,
) -> Result<(), VineError> {

	dev_log!("grpc", "[VineServer] Initializing Vine gRPC servers...");

	dev_log!("grpc", "initializing Vine gRPC servers");

	// Validate and parse socket addresses
	let MountainAddress =
		ValidateSocketAddress(&MountainAddressString, "MountainService")?;

	let CocoonAddress =
		ValidateSocketAddress(&CocoonAddressString, "CocoonService")?;

	dev_log!(
		"grpc",

		"[VineServer] MountainService will bind to: {}",

		MountainAddress
	);

	dev_log!(
		"grpc",

		"[VineServer] Cocoon expected on: {} (started by Cocoon process)",

		CocoonAddress
	);

	dev_log!(
		"grpc",

		"Mountain={} Cocoon(remote)={}",

		MountainAddress,

		CocoonAddress
	);

	// Retrieve ApplicationRunTime from Tauri managed state
	let RunTime = ApplicationHandle
		.try_state::<Arc<ApplicationRunTime>>()
		.ok_or_else(|| {
			let msg = "[VineServer] CRITICAL: ApplicationRunTime not found in \
			           Tauri state. Server cannot start.";

			dev_log!("grpc", "error: {}", msg);

			VineError::InternalLockError(msg.to_string())
		})?
		.inner()
		.clone();

	dev_log!("grpc", "[VineServer] ApplicationRunTime retrieved successfully");

	// Create MountainService implementation (handles calls from Cocoon to
	// Mountain)
	let MountainService = MountainVinegRPCService::Create(
		ApplicationHandle.clone(),

		RunTime.clone(),
	);

	// Create CocoonService implementation (handles calls from Mountain to
	// Cocoon)
	let cocoon_service_impl =
		CocoonServiceImpl::new(RunTime.Environment.clone());

	dev_log!("grpc", "[VineServer] Service implementations created");

	// Per-session shared-secret authentication, route policy and optional TLS.
	// The token is generated once per session (or read from VINE_AUTH_TOKEN)
	// and never logged; the route policy refuses non-loopback binds on
	// loopback-only routes and requires TLS on remote routes.
	let _SessionToken = Vine::Security::SessionToken();

	let RoutePolicy = Vine::Route::Policy_From_Env();

	Vine::Route::Assert_Bind(MountainAddress, "MountainService", &RoutePolicy)?;

	let Interceptor =
		Vine::Server::Security::SessionInterceptor::FromPolicy(&RoutePolicy);

	let mut Builder = match Vine::Security::ServerTLSFromEnv()? {
		Some(TLS) => {
			Server::builder().tls_config(TLS).map_err(|Error| {
				VineError::RPCError(format!(
					"Failed to configure Vine TLS: {}",

					Error
				))
			})?
		},

		None => Server::builder(),
	};

	dev_log!(
		"grpc",

		"[VineServer] Session authentication enabled; TLS={}",

		Vine::Security::TLSEnabled()
	);

	// Spawn Mountain server to run in the background
	let MountainServerName = MountainAddress.to_string();

	tokio::spawn(async move {
		dev_log!(
			"grpc",

			"[VineServer] Starting MountainService gRPC server on {}",

			MountainServerName
		);

		match Builder
			.add_service(InterceptedService::new(
				MountainServiceServer::new(MountainService)
					.max_decoding_message_size(ServerConfig::MaxMessageSize)
					.max_encoding_message_size(ServerConfig::MaxMessageSize),

				Interceptor.clone(),
			))
			.add_service(InterceptedService::new(
				CocoonServiceServer::new(cocoon_service_impl)
					.max_decoding_message_size(ServerConfig::MaxMessageSize)
					.max_encoding_message_size(ServerConfig::MaxMessageSize),

				Interceptor,
			))
			.serve(MountainAddress)
			.await
		{
			Ok(_) => {
				dev_log!(
					"grpc",

					"[VineServer] MountainService server shut down gracefully"
				);
			},
			Err(e) => {
				dev_log!(
					"grpc",

					"error: [VineServer] MountainService gRPC server error: {}",

					e
				);
			},
		}
	});

	// NOTE: CocoonServiceServer (CocoonServiceImpl: RunCancellable + generic
	// envelope Provider handlers) is mounted on the SAME tonic router as
	// MountainServiceServer, so both services share the Mountain port.
	// Port 50052 is still reserved for Cocoon's own gRPC server (started by
	// Cocoon's Effect-TS bootstrap, Stage 5); Mountain connects to it as a
	// CLIENT via Vine::Client::ConnectToSideCar and never binds 50052.
	dev_log!(
		"grpc",

		"[VineServer] MountainService gRPC server initialized on {}",

		MountainAddress
	);

	Ok(())
}
