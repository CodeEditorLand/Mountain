//! # LibraryMountain::Vine::Server::RendererService::Service::RendererService: service state
//!
//! ## Contract
//!
//! - `ServiceRendererService`: generic renderer gRPC service mounted on
//!   Mountain's Vine server; holds the host handle, shared
//!   `gRPCRendererTransport::TransportgRPCRendererTransport`, per-channel
//!   connection registry, stream counter and attach/detach lock.
//!
//! ## Limits
//!
//! - Connection `0` is always the unary connection; no second connection
//!   registry exists.

pub mod Dispatch;

pub mod Impl;

pub mod Lifecycle;

pub mod Operations;

/// Generic renderer gRPC service mounted on Mountain's Vine server.
#[derive(Clone)]
pub struct ServiceRendererService {
	/// Host handle used for the shared dispatch path and Tauri fallback.
	ApplicationHandle: AppHandle,

	/// Shared gRPC renderer transport: dispatch handle and attachable emitter.
	Transport: Arc<gRPCRendererTransport::TransportgRPCRendererTransport>,

	/// Per-connection state keyed by `ChannelID`; `0` is always the unary
	/// connection.
	Connections: Arc<
		RwLock<
			BBTreeMap<u64, Arc<RendererConnection::ContractRendererConnection>>,
		>,
	>,

	/// Next stream channel id; `0` is reserved for the unary connection.
	NextChannelID: Arc<AtomicU64>,

	/// Number of attached streams (`open_stream` plus `watch`) that hold the
	/// renderer transport installed in the emit port.
	Streams: Arc<AtomicUsize>,

	/// Serializes attach/detach so the emit port never ends with the Tauri
	/// transport while a stream is still attached.
	TransportLock: Arc<Mutex<()>>,
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, AtomicUsize},
};

use parking_lot::{Mutex, RwLock};
use tauri::AppHandle;
use bbtree::unsync::BBTreeMap;

use super::super::Contract::RendererConnection;
use crate::Transport::RendererAdapter::Transport::gRPCRendererTransport;
