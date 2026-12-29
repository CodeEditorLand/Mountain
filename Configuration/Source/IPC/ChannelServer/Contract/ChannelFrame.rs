/// `{ frame: number[] }` payload for the legacy single-frame invoke request and
/// for every server-pushed event. A coalesced batch invoke uses
/// `{ batch: string }` (`Contract::FrameBatch`) instead of `frame`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Struct {
	/// Raw VQL frame bytes.
	pub frame:Vec<u8>,
}

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tokio::sync::Mutex;

use crate::{
	IPC::ChannelServer::{
		Contract::ChannelFrame::Struct as ChannelFrame,
		Server::{
			Begin::Enum as Begin,
			CallKind::Enum as CallKind,
			Server::Struct as State,
		},
	},
	Transport::RendererAdapter::{
		Contract::RendererTransport::Trait as RendererTransport,
		Transport::TauriRendererTransport::Struct as TauriRendererTransport,
	},
	dev_log,
};
