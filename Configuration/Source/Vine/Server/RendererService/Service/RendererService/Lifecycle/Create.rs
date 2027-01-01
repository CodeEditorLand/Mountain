//! # LibraryMountain::Vine::Server::RendererService::Service::RendererService::Lifecycle::Create: build service
//!
//! ## Contract
//!
//! - `Create(<AppHandle>) -> Self`: builds the service with the unary
//!   connection registered and a fresh
//!   `gRPCRendererTransport::TransportgRPCRendererTransport`.
//!
//! ## Limits
//!
//! - Registers only connection `0`; stream connections are added on
//!   `open_stream` / `watch`.

impl ServiceRendererService {
	/// Builds the service with the unary connection registered.
	pub fn Create(ApplicationHandle: AppHandle) -> Self {
		let Transport = Arc::new(
			gRPCRendererTransport::TransportgRPCRendererTransport::New(
				ApplicationHandle.clone(),
			),
		);

		let Unary = Arc::new(RendererConnection::ContractRendererConnection {
			ChannelID: 0,

			ActiveOperations: Arc::new(BBTreeMap::new()),

			Outbound: None,

			WatchFilter: None,
		});

		let mut Connections = BBTreeMap::new();

		Connections.insert(0, Unary);

		Self {
			ApplicationHandle,

			Transport,

			Connections: Arc::new(RwLock::new(Connections)),

			NextChannelID: Arc::new(AtomicU64::new(1)),

			Streams: Arc::new(AtomicUsize::new(0)),

			TransportLock: Arc::new(Mutex::new(())),
		}
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, AtomicUsize},
};

use bbtree::BBTreeMap;
use parking_lot::{Mutex, RwLock};
use tauri::AppHandle;

use super::super::{
	super::super::Contract::RendererConnection,
	ServiceRendererService,
};
use crate::Transport::RendererAdapter::Transport::gRPCRendererTransport;
