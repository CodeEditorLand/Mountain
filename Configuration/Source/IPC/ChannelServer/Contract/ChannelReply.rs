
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

use crate::IPC::ChannelServer::Contract::ChannelReply::Struct as ChannelReply;



/// `{ frame?: number[] }` reply for one invoked frame.
#[derive(Clone, Debug, Serialize)]
pub struct Struct {
	/// Reply frame bytes; omitted when the frame needs no immediate answer.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub frame:Option<Vec<u8>>,
}
