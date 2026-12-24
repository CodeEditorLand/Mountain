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

use std::sync::Arc;

use serde_json::Value;

use super::super::Struct;

use super::super::super::BroadcastToStreams;

use crate::Transport::RendererAdapter::{
	Contract::{GrpcEmitter, RendererTransport::Trait as RendererTransport},
	Operations::Install,
};

impl Struct {
	/// Installs the renderer transport in the emit port when the first stream
	/// attaches and wires its emitter to this service's connection table.
	pub(in super::super) fn Attach_Transport(&self) {
		let _Guard = self.TransportLock.lock();

		if self.Streams.fetch_add(1, std::sync::atomic::Ordering::AcqRel) != 0 {
			return;
		}

		let Connections = self.Connections.clone();

		let Emitter:GrpcEmitter::Type =
			Arc::new(move |Channel:&str, Payload:Value| {
				BroadcastToStreams::Fn(&Connections, Channel, Payload)
			});

		self.Transport.Attach(Emitter);

		let Installed:Arc<dyn RendererTransport> = self.Transport.clone();

		Install::Fn(Installed);

		crate::dev_log!(
			"grpc",
			"[RendererService] renderer stream attached; renderer transport \
			 installed"
		);
	}
}
