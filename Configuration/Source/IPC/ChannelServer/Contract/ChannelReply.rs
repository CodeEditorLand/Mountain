//! # LibraryMountain::IPC::ChannelServer::Contract::ChannelReply: `{ frame?: number[], batch?: string }` reply for one invoked frame or one compact batch invoke

/// `{ frame?: number[], batch?: string }` reply for one invoked frame or one
/// compact batch invoke.
#[derive(Clone, Debug, Serialize)]
pub struct ContractChannelReply {
	/// Reply frame bytes; omitted when the frame needs no immediate answer.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub frame: Option<Vec<u8>>,

	/// Base64 length-prefixed reply frames for a batched invoke, in
	/// request-frame arrival order (frames that produced no reply are absent);
	/// omitted for single-frame replies.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub batch: Option<String>,
}

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tokio::sync::Mutex;

use crate::{
	IPC::ChannelServer::{
		Contract::ChannelReply::ContractChannelReply as ChannelReply,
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
