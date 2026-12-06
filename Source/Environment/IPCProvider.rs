//! # IPCProvider (Environment)
//!
//! Implements [`IPC::Provider::Trait`](CommonLibrary::IPC::Provider::Trait) for
//! `MountainEnvironment`. Serves as the IPC bridge between Mountain and
//! extension sidecar processes (Cocoon), delegating all transport to the
//! Vine gRPC client with JSON-RPC 2.0 over the wire.
//!
//! ## Communication patterns
//!
//! - **Request/response** (`SendRequestToSideCar`) - synchronous RPC with
//!   caller-specified timeout; used for config resolution, URI lookup, and
//!   content retrieval.
//! - **Notification** (`SendNotificationToSideCar`) - fire-and-forget; used for
//!   document changes, diagnostics, and UI events. Returns `Result<(),
//!   Error::Common::Enum>` indicating send success only.
//!
//! ## VS Code reference
//!
//! - `vs/workbench/services/extensions/common/extensionHostProtocol.ts`
//! - `vs/base/parts/ipc/common/ipc.net.ts`
//! - `vs/workbench/services/extensions/common/rpcProtocol.ts`
//!
//! ## Planned Work
//!
//! - Message queuing for offline scenarios
//! - Bidirectional request handling (sidecar → main)
//! - Streaming support
//! - Request cancellation
//! - Priority queue and batch operations
//! - Request deduplication
//! - Connection health checking
//! - Unix domain socket support
//! - Latency/success-rate telemetry

use CommonLibrary::{
	Error::Common,
	IPC,
	IPC::Provider::Trait as _,
};
use async_trait::async_trait;
use serde_json::Value;
use ::Vine::Client;

use super::MountainEnvironment::MountainEnvironment;

// TODO: message queuing for offline scenarios, bidirectional request handling
// (sidecar → main), streaming support, request cancellation, priority queue,
// batch operations, request deduplication, connection health checking,
// Unix domain socket support, latency/success-rate telemetry.
#[async_trait]
impl IPC::Provider::Trait for MountainEnvironment {
	/// Sends a fire-and-forget notification to a specified sidecar.
	async fn SendNotificationToSideCar(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,
	) -> Result<(), Common::Enum> {
		Client::SendNotification::Fn(SideCarIdentifier, Method, Parameters)
			.await
			.map_err(|Error| {
				Common::Enum::IPCError { Description:Error.to_string() }
			})
	}

	/// Sends a request to a specified sidecar and awaits a response.
	async fn SendRequestToSideCar(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,

		TimeoutMilliseconds:u64,
	) -> Result<Value, Common::Enum> {
		Client::SendRequest::Fn(
			&SideCarIdentifier,
			Method,
			Parameters,
			TimeoutMilliseconds,
		)
		.await
		.map_err(|Error| {
			Common::Enum::IPCError { Description:Error.to_string() }
		})
	}
}
