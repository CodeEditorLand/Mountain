//! # LibraryMountain::Vine::Server::RendererService::Service::RendererService::Lifecycle::AttachTransport: install renderer transport
//!
//! ## Contract
//!
//! - `Attach_Transport(&self)`: installs the renderer transport in the emit
//!   port when the first stream attaches and wires its emitter to this
//!   service's connection table.
//!
//! ## Limits
//!
//! - Subsequent attaches only bump the stream counter.

impl ServiceRendererService {
	/// Installs the renderer transport in the emit port when the first stream
	/// attaches and wires its emitter to this service's connection table.
	pub(in super::super) fn Attach_Transport(&self) {
		let _Guard = self.TransportLock.lock();

		if self.Streams.fetch_add(1, std::sync::atomic::Ordering::AcqRel) != 0 {
			return;
		}

		let Connections = self.Connections.clone();

		self.Transport.Attach({
			let Eliminated: gRPCEmitter::ContractgRPCEmitter =
				Arc::new(move |Channel: &str, Payload: Value| {
					BroadcastToStreams::Fn(&Connections, Channel, Payload)
				});

			Eliminated
		});

		Install::Fn({
			let Eliminated: Arc<dyn RendererTransport> = self.Transport.clone();

			Eliminated
		});

		crate::dev_log!(
			"grpc",
			"[RendererService] renderer stream attached; renderer transport \
			 installed"
		);
	}
}

use std::sync::Arc;

use serde_json::Value;

use super::super::{super::BroadcastToStreams, ServiceRendererService};
use crate::Transport::RendererAdapter::{
	Contract::{
		RendererTransport::ContractRendererTransport as RendererTransport,
		gRPCEmitter,
	},
	Operations::Install,
};
