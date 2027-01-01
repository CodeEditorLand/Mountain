//! # LibraryMountain::Vine::Server::RendererService::Service::RendererService::Lifecycle::Connection: connection lookup
//!
//! ## Contract
//!
//! - `Connection(&self, ChannelID) ->
//!   Option<Arc<RendererConnection::ContractRendererConnection>>`: returns the
//!   connection registered under `ChannelID`.
//!
//! ## Limits
//!
//! - Clones the `Arc`; returns `None` for an unknown or closed channel.

impl ServiceRendererService {
	/// Returns the connection registered under `ChannelID`.
	pub(in super::super) fn Connection(
		&self,

		ChannelID: u64,
	) -> Option<Arc<RendererConnection::ContractRendererConnection>> {
		self.Connections.read().get(&ChannelID).cloned()
	}
}

use std::sync::Arc;

use super::super::{
	super::super::Contract::RendererConnection,
	ServiceRendererService,
};
