//! # LibraryMountain::Vine::Server::Initialize: start the gRPC servers
//!
//! ## Contract
//!
//! - `Fn(<ApplicationHandle>, <MountainAddressString>, <CocoonAddressString>)
//!   -> Result<(), VineError>`: validates both socket addresses, retrieves
//!   `Arc<ApplicationRunTime>` from Tauri state, builds
//!   `MountainVinegRPCService`, `CocoonServiceImpl` and `RendererService`, and
//!   serves them on `<MountainAddressString>` with HTTP/1.1 accepted and the
//!   `gRPCWebLayer` CORS/gRPC-Web adapter installed, through
//!   `Vine::Server::SpawnBindTask::Fn` (route-aware
//!   `Route::Guard::Assert_Bind::Fn`, then `ConnectionLimit::Limit::Fn` with
//!   `Vine::Server::Constants::MaxConnections::Const` and
//!   `ConnectionTimeout::Const`) with a 4 MB message limit.
//! - `MUST` validate both addresses before binding: non-empty, at most 256
//!   characters, parseable, loopback; port `0` is accepted as ephemeral and a
//!   port below 1024 only logs a warning.
//! - `MUST` keep the session-token interceptor and the 4 MB message-size cap on
//!   every mounted service.
//! - `MUST` accept binary gRPC-Web (`ConnectWeb`) on the same authenticated
//!   router: `Server::accept_http1(true)` plus `gRPCWebLayer` rewrite the
//!   request to gRPC, add CORS/preflight headers and append the gRPC-Web
//!   trailer frame; `application/grpc-web-text` is refused with 415.
//! - `RendererService` is mounted on the same authenticated router; it is the
//!   generic `Vine.RendererService` surface (`Call`/`Notify`/`Cancel`/
//!   `OpenStream`/`Watch`) that the `VineGRPC`/`VineGRPCWeb` routes call
//!   through Wind's `gRPCChannelClient`.
//! - `MUST NOT` bind `<CocoonAddressString>`: it is validated and logged as the
//!   remote Cocoon endpoint only.
//! - Refuses an empty, overlong or unparseable address with `VineError`
//!   (`InvalidMessageFormat` / `AddressParseError`), a route-refused address or
//!   bind failure with the `SpawnBindTask::Bind::Fn` error, and a missing
//!   runtime with `VineError::InternalLockError` (mechanism: `Result` +
//!   `match`).
//!
//! ## Limits
//!
//! - Does not await server shutdown: the spawned serve task logs transport
//!   errors independently. A bind failure is returned before any task is
//!   spawned.
//! - Does not check that Cocoon is reachable on the validated Cocoon address.

/// Initializes and starts the gRPC servers on detached tasks.
///
/// Validates both addresses, retrieves `ApplicationRunTime` from Tauri state,
/// builds `MountainVinegRPCService`, `CocoonServiceImpl` and `RendererService`,
/// and serves them on the Mountain address through
/// `Vine::Server::SpawnBindTask::Fn`, which applies the route bind assertion
/// and the `ConnectionLimit::Limit::Fn` connection ceiling. The Cocoon address
/// is
/// validated and logged only; Cocoon's own server is started by Cocoon.
///
/// # Errors
///
/// Returns a `VineError` when either address is empty, longer than 256
/// characters, unparseable or non-loopback, when the Mountain address is
/// refused by the route policy or fails to bind, or when
/// `ApplicationRunTime` is not in Tauri state.
pub fn Fn(
	ApplicationHandle:AppHandle,

	MountainAddressString:String,

	CocoonAddressString:String,
) -> Result<(), VineError> {

	dev_log!("grpc", "[VineServer] Initializing Vine gRPC servers...");

	dev_log!("grpc", "initializing Vine gRPC servers");

	// Validate and parse socket addresses
	let MountainAddress = Vine::Server::ValidateSocketAddress::Fn(
		&MountainAddressString,

		"MountainService",
	)?;

	let CocoonAddress = Vine::Server::ValidateSocketAddress::Fn(
		&CocoonAddressString,

		"CocoonService",
	)?;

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

	// Create the generic renderer gRPC surface (renderer -> Mountain). The
	// VineGRPC/VineGRPCWeb routes select the renderer gRPC client; it shares
	// the Mountain router, interceptor and message caps with the other two
	// services.
	let renderer_service_impl =
		RendererService::Create(ApplicationHandle.clone());

	dev_log!("grpc", "[VineServer] Service implementations created");

	// Per-session shared-secret authentication, route policy and optional TLS.
	// The token is generated once per session (or read from VINE_AUTH_TOKEN)
	// and never logged; the route policy refuses non-loopback binds on
	// loopback-only routes and requires TLS on remote routes.
	let _SessionToken = Vine::Security::Token::SessionToken::Fn();

	let RoutePolicy = Vine::Route::PolicyResolve::Policy_From_Env::Fn();

	Vine::Route::Guard::Assert_Bind::Fn(
		MountainAddress,

		"MountainService",

		&RoutePolicy,
	)?;

	let Interceptor =
		Vine::Server::Security::SessionInterceptor::Struct::FromPolicy(
			&RoutePolicy,
		);

	let mut Builder = match Vine::Security::TLS::ServerTLSFromEnv::Fn()? {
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

	// Browser/Tauri `ConnectWeb` uses HTTP/1.1 + gRPC-Web framing. Tonic's
	// server accepts HTTP/1.1 with this flag; `gRPCWebLayer` rewrites the
	// gRPC-Web request to gRPC, adds CORS headers and emits the gRPC-Web
	// trailer frame. Native HTTP/2 clients are unchanged.
	let mut Builder = Builder.accept_http1(true);

	dev_log!(
		"grpc",

		"[VineServer] Session authentication enabled; TLS={}",

		Vine::Security::TLS::TLSEnabled::Fn()
	);

	// Add all three services to the router, then let Vine's shared bind helper
	// assert the address against the route policy, wrap the listener with
	// `ConnectionLimit::Limit::Fn` (`Constants::MaxConnections::Const` /
	// `ConnectionTimeout`) and spawn the serve task.
	let Router = Builder
		.add_service(
			gRPCWebLayer.layer(InterceptedService::new(
				MountainServiceServer::new(MountainService)
					.max_decoding_message_size(
						Vine::Server::Constants::MaxMessageSize::Const,
					)
					.max_encoding_message_size(
						Vine::Server::Constants::MaxMessageSize::Const,
					),

				Interceptor.clone(),
			)),
		)
		.add_service(
			gRPCWebLayer.layer(InterceptedService::new(
				CocoonServiceServer::new(cocoon_service_impl)
					.max_decoding_message_size(
						Vine::Server::Constants::MaxMessageSize::Const,
					)
					.max_encoding_message_size(
						Vine::Server::Constants::MaxMessageSize::Const,
					),

				Interceptor.clone(),
			)),
		)
		.add_service(
			gRPCWebLayer.layer(InterceptedService::new(
				RendererServiceServer::new(renderer_service_impl)
					.max_decoding_message_size(
						Vine::Server::Constants::MaxMessageSize::Const,
					)
					.max_encoding_message_size(
						Vine::Server::Constants::MaxMessageSize::Const,
					),

				Interceptor,
			)),
		);

	let _ServerHandle = Vine::Server::SpawnBindTask::Fn(
		"MountainService".to_string(),

		MountainAddress,

		Router,
	)?;

	// NOTE: CocoonServiceServer (CocoonServiceImpl: the four generic RPCs -
	// process_mountain_request, send_mountain_notification, cancel_operation
	// and open_channel_from_mountain) and RendererServiceServer (the five
	// generic renderer RPCs - call, notify, cancel, open_stream and watch) are
	// mounted on the SAME tonic router as MountainServiceServer, so all three
	// services share the Mountain port and the session interceptor.
	// Port 50052 is still reserved for Cocoon's own gRPC server (started by
	// Cocoon's Effect-TS bootstrap, Stage 5); Mountain connects to it as a
	// CLIENT via Vine::Client::Connection::ConnectToSideCar::Fn and never
	// binds 50052.
	dev_log!(
		"grpc",

		"[VineServer] MountainService gRPC server initialized on {}",

		MountainAddress
	);

	Ok(())
}

use std::sync::Arc;

use tauri::{AppHandle, Manager};

use tonic::{service::interceptor::InterceptedService, transport::Server};

use tower::Layer as _;

use Vine::{
	Error::VineError::Enum as VineError,
	Generated::{
		cocoon_service_server::CocoonServiceServer,
		mountain_service_server::MountainServiceServer,
		renderer_service_server::RendererServiceServer,
	},
};

use super::{
	MountainVinegRPCService::MountainVinegRPCService::Struct as MountainVinegRPCService,
	RendererService::Service::RendererService::Struct as RendererService,
	gRPCWeb::Service::gRPCWebLayer::Struct as gRPCWebLayer,
};

use crate::{
	RPC::Cocoon::CocoonService::Struct as CocoonServiceImpl,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
