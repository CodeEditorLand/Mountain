/// Tauri command name the renderer invokes (`invoke("MountainChannelFrame")`).
pub const Const:&str =
	Common::Generated::TransportPolicy::TAURI_CHANNEL_FRAME_COMMAND;

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use tauri::{AppHandle, Manager};

use tokio::sync::Mutex;

use crate::{
	IPC::ChannelServer::{
		Dispatch::Command::MountainChannelFrame,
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
