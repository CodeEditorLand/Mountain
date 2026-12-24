//! # LibraryMountain::Vine::Server::RendererService::Service::RendererService::Lifecycle::DetachTransport: restore Tauri transport
//!
//! ## Contract
//!
//! - `Detach_Transport(&self)`: detaches the emitter and restores the Tauri
//!   transport when the last stream closes.
//!
//! ## Limits
//!
//! - Subsequent detaches only decrement the stream counter.

use std::sync::Arc;

use super::super::Struct;

use crate::Transport::RendererAdapter::{
	Contract::RendererTransport::Trait as RendererTransport,
	Operations::Install,
	Transport::TauriRendererTransport,
};

impl Struct {
	/// Detaches the emitter and restores the Tauri transport when the last
	/// stream closes.
	pub(in super::super) fn Detach_Transport(&self) {
		let _Guard = self.TransportLock.lock();

		if self.Streams.fetch_sub(1, std::sync::atomic::Ordering::AcqRel) != 1 {
			return;
		}

		self.Transport.Detach();

		let Tauri:Arc<dyn RendererTransport> = Arc::new(
			TauriRendererTransport::Struct::New(self.ApplicationHandle.clone()),
		);

		Install::Fn(Tauri);

		crate::dev_log!(
			"grpc",
			"[RendererService] last renderer stream closed; Tauri transport \
			 restored"
		);
	}
}
