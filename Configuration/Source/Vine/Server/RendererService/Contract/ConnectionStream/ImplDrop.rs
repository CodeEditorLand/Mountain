//! # LibraryMountain::Vine::Server::RendererService::Contract::ConnectionStream::ImplDrop: close on drop
//!
//! ## Contract
//!
//! - `Drop::drop`: closes the owning connection via
//!   `RendererService::Struct::Close_Connection`.
//!
//! ## Limits
//!
//! - Runs synchronously on drop; closing is idempotent.

use super::Struct;

impl Drop for Struct {
	fn drop(&mut self) { self.Service.Close_Connection(self.ChannelID); }
}
