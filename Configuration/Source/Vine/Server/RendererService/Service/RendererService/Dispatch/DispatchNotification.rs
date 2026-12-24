//! # LibraryMountain::Vine::Server::RendererService::Service::RendererService::Dispatch::DispatchNotification: dispatch notification
//!
//! ## Contract
//!
//! - `Dispatch_Notification(&self, Notification)`: runs one notification
//!   through the shared renderer dispatch seam as a fire-and-forget request.
//!
//! ## Limits
//!
//! - Logs parse and dispatch failures; the caller gets no rejection.

use Vine::Generated::GenericNotification;

use super::super::Struct;

use super::super::super::super::Protocol::ParseParameters;

use crate::{
	Transport::RendererAdapter::{
		Contract::RendererTransport::Trait as RendererTransport,
		Operations::DispatchRendererMethod,
	},
	dev_log,
};

impl Struct {
	/// Runs one validated notification through the shared renderer dispatch
	/// seam as a fire-and-forget request.
	pub(in super::super::super::super) async fn Dispatch_Notification(
		&self,
		Notification:GenericNotification,
	) {
		let MethodName = Notification.method;

		let ParametersValue = match ParseParameters::Fn(&Notification.parameter) {
			Ok(Parsed) => Parsed,

			Err(Message) => {
				dev_log!(
					"grpc",
					"error: [RendererService] Failed to deserialize parameters \
					 for notification '{}': {}",
					MethodName,
					Message
				);

				return;
			},
		};

		let Transport:&dyn RendererTransport = self.Transport.as_ref();

		if let Err(ErrorString) = DispatchRendererMethod::Fn(
			Transport,
			MethodName.clone(),
			ParametersValue,
			None,
		)
		.await
		{
			dev_log!(
				"grpc",
				"warn: [RendererService] Notification '{}' failed: {}",
				MethodName,
				ErrorString
			);
		}
	}
}
