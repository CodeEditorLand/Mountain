

/// Emits one server-pushed frame on the `MountainChannelFrame` event.
pub(in crate::IPC::ChannelServer) fn Fn(Transport:&dyn RendererTransport, Frame:Vec<u8>) {
	if let Err(Error) = Transport
		.Emit(Frame_Event, serde_json::json!(ChannelFrame { frame:Frame }))
	{
		dev_log!(
			"channel",
			"warn: [ChannelServer] Failed to emit {}: {}",
			Frame_Event,
			Error
		);
	}
}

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

use crate::IPC::ChannelServer::Contract::FrameEvent::Const as Frame_Event;

use crate::IPC::ChannelServer::Contract::ChannelFrame::Struct as ChannelFrame;

use crate::IPC::ChannelServer::Dispatch::Command::MountainChannelFrame as MountainChannelFrame;
