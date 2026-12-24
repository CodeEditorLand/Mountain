
use std::sync::Arc;


use serde::{Deserialize, Serialize};

use tauri::{AppHandle, Manager};

use tokio::sync::Mutex;


use crate::{
	Transport::RendererAdapter::{
		Contract::RendererTransport::Trait as RendererTransport,
		Transport::TauriRendererTransport::Struct as TauriRendererTransport,
	},
	dev_log,
};

use crate::IPC::ChannelServer::Server::{
	Begin::Enum as Begin,
	CallKind::Enum as CallKind,
	Server::Struct as State,
};

use crate::IPC::ChannelServer::Contract::ChannelFrame::Struct as ChannelFrame;



/// `{ frame: number[] }` payload for both the invoke request and the push
/// event.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Struct {
	/// Raw VQL frame bytes.
	pub frame:Vec<u8>,
}
