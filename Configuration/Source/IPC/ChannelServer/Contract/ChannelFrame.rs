//! # LibraryMountain::IPC::ChannelServer::Contract::ChannelFrame: `{ frame: number[] }` payload for the legacy single-frame invoke request and for every server-pushed event

/// `{ frame: number[] }` payload for the legacy single-frame invoke request and
/// for every server-pushed event. A coalesced batch invoke uses
/// `{ batch: string }` (`Contract::FrameBatch`) instead of `frame`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContractChannelFrame {
	/// Raw VQL frame bytes.
	pub frame: Vec<u8>,
}

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tokio::sync::Mutex;

use crate::{
	IPC::ChannelServer::{
		Contract::ChannelFrame::ContractChannelFrame as ChannelFrame,
		Server::{
			Begin::ServerBegin as Begin,
			CallKind::ServerCallKind as CallKind,
			Server::ServerServer as State,
		},
	},
	Transport::RendererAdapter::{
		Contract::RendererTransport::ContractRendererTransport as RendererTransport,
		Transport::TauriRendererTransport::TransportTauriRendererTransport as TauriRendererTransport,
	},
	dev_log,
};
