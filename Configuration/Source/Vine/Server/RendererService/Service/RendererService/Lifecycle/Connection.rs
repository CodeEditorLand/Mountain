//! # LibraryMountain::Vine::Server::RendererService::Service::RendererService::Lifecycle::Connection: connection lookup
//!
//! ## Contract
//!
//! - `Connection(&self, ChannelID) -> Option<Arc<RendererConnection::Struct>>`:
//!   returns the connection registered under `ChannelID`.
//!
//! ## Limits
//!
//! - Clones the `Arc`; returns `None` for an unknown or closed channel.

use std::sync::Arc;

use super::super::Struct;

use super::super::super::super::Contract::RendererConnection;

impl Struct {
	/// Returns the connection registered under `ChannelID`.
	pub(in super::super) fn Connection(
		&self,
		ChannelID:u64,
	) -> Option<Arc<RendererConnection::Struct>> {
		self.Connections.read().get(&ChannelID).cloned()
	}
}
