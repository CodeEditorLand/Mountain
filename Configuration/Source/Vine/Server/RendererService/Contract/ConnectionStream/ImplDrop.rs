//! # LibraryMountain::Vine::Server::RendererService::Contract::ConnectionStream::ImplDrop: close on drop
//!
//! ## Contract
//!
//! - `Drop::drop`: closes the owning connection via
//!   `RendererService::ServiceRendererService::Close_Connection`.
//!
//! ## Limits
//!
//! - Runs synchronously on drop; closing is idempotent.

impl Drop for ContractConnectionStream {

	fn drop(&mut self) { self.Service.Close_Connection(self.ChannelID); }
}

use super::ContractConnectionStream;
