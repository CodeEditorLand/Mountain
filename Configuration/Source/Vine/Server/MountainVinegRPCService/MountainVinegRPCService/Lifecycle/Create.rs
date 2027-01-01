//! # LibraryMountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Lifecycle::Create: build service
//!
//! ## Contract
//!
//! - `Create(<ApplicationHandle>, <RunTime>) -> Self`: builds the service and
//!   installs its reverse-RPC request handler on
//!   `Vine::Multiplexer::Multiplexer::MultiplexerMultiplexer::InstallRequestHandler`.
//!
//! ## Limits
//!
//! - The handler forwards inbound `Payload::Request` frames through
//!   `process_cocoon_request`; `Status` errors become `GenericResponse` errors.

impl MountainVinegRPCServiceMountainVinegRPCService {

	/// Creates a new service and installs its reverse-RPC request handler on
	/// the Vine multiplexer.
	pub fn Create(
		ApplicationHandle:AppHandle,

		RunTime:Arc<ApplicationRunTime>,
	) -> Self {
		dev_log!("grpc", "[MountainVinegRPCService] New instance created");

		let Service = Self {
			ActiveOperations:Arc::new(BBTreeMap::new()),

			ApplicationHandle,

			RunTime,
		};

		// Inject the reverse-RPC request handler into the Vine multiplexer:
		// inbound `Payload::Request` frames on the streaming channel dispatch
		// through the same path as the unary `process_cocoon_request`.
		let HandlerService = Service.clone();

		Vine::Multiplexer::Multiplexer::MultiplexerMultiplexer::InstallRequestHandler(
			Arc::new(move |RequestData:GenericRequest| {
				let Service = HandlerService.clone();

				Box::pin(async move {
					let RequestIdentifier = RequestData.request_identifier;

					match Service
						.process_cocoon_request(Request::new(RequestData))
						.await
					{
						Ok(gRPCResponse) => gRPCResponse.into_inner(),
						Err(Status) => {
							GenericResponse {
								error:Some(RPCError {
									code:Status.code() as i32,
									data:Vec::new(),
									message:Status.message().to_string(),
								}),
								request_identifier:RequestIdentifier,
								result:Vec::new(),
							}
						},
					}
				})
			}),
		);

		Service
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use tauri::AppHandle;

use tonic::{Request, Status};

use Vine::Generated::{
	GenericRequest,
	GenericResponse,
	RPCError,
	mountain_service_server::MountainService as _,
};

use super::super::MountainVinegRPCServiceMountainVinegRPCService;

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
