//! # LibraryMountain::IPC::ChannelServer::Contract::FrameCommand: tauri command name the renderer invokes (`invoke("MountainChannelFrame")`)

/// Tauri command name the renderer invokes (`invoke("MountainChannelFrame")`).
pub const Const: &str =
	Common::Generated::TransportPolicy::TAURI_CHANNEL_FRAME_COMMAND;

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tokio::sync::Mutex;

use crate::{
	IPC::ChannelServer::{
		Dispatch::Command::MountainChannelFrame,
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
