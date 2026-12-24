//! # LibraryMountain::Vine::Server::RendererService::Service::RendererService::Lifecycle::CloseConnection: close one stream
//!
//! ## Contract
//!
//! - `Close_Connection(&self, ChannelID)`: removes one stream connection,
//!   cancels its in-flight operations and releases the renderer transport when
//!   no stream remains. Idempotent: the read pump and the outbound stream guard
//!   both call it.
//!
//! ## Limits
//!
//! - Connection `0` is never removed; closing an unknown channel is a no-op.

use super::super::Struct;

impl Struct {
	/// Removes one stream connection, cancels its in-flight operations and
	/// releases the renderer transport when no stream remains. Idempotent:
	/// the read pump and the outbound stream guard both call it.
	pub(in super::super::super::super) fn Close_Connection(&self, ChannelID:u64) {
		if ChannelID == 0 {
			return;
		}

		let Removed = self.Connections.write().remove(&ChannelID);

		let Some(Connection) = Removed else {
			return;
		};

		let _ =
			Connection.ActiveOperations.scan::<u64, ()>(.., |_Key, Token| {
				Token.cancel();

				std::ops::ControlFlow::Continue(())
			});

		self.Detach_Transport();

		crate::dev_log!("grpc", "[RendererService] channel_id={} closed", ChannelID);
	}
}
