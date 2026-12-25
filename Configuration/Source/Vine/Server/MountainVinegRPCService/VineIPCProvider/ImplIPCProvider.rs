//! # LibraryMountain::Vine::Server::MountainVinegRPCService::VineIPCProvider::ImplIPCProvider: IPC provider trait
//!
//! ## Contract
//!
//! - Implements `Vine::Host::IPCProvider::Trait`: `SendRequest` forwards
//!   through `Vine::Client::Dispatch::SendRequest::Fn`; `SendNotification`
//!   spawns `Vine::Client::Dispatch::SendNotification::Fn`.
//!
//! ## Limits
//!
//! - `SendRequest` maps errors to `Vine::Error::VineError::Enum::RPCError`.

impl Vine::Host::IPCProvider::Trait for Struct {
	fn SendRequest(
		&self,

		Channel:&str,

		Payload:serde_json::Value,
	) -> futures::future::BoxFuture<
		'_,
		Vine::Error::Result::Type<serde_json::Value>,
	> {
		let Channel = Channel.to_string();

		Box::pin(async move {
			crate::Vine::Client::Dispatch::SendRequest::Fn(
				&Channel,
				Channel.clone(),
				Payload,
				10_000,
			)
			.await
			.map_err(|E| {
				Vine::Error::VineError::Enum::RPCError(format!("{:?}", E))
			})
		})
	}

	fn SendNotification(
		&self,

		Channel:&str,

		Method:&str,

		Payload:serde_json::Value,
	) {
		let Channel = Channel.to_string();

		let Method = Method.to_string();

		tauri::async_runtime::spawn(async move {
			let _ = crate::Vine::Client::Dispatch::SendNotification::Fn(
				Channel, Method, Payload,
			)
			.await;
		});
	}
}

use super::Struct;
