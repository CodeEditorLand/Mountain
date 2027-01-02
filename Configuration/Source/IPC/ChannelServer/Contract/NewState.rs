//! # LibraryMountain::IPC::ChannelServer::Contract::NewState: builds a fresh shared channel server state

/// Builds a fresh shared channel server state.
pub fn Fn() -> Shared { Arc::new(Mutex::new(State::new())) }

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tokio::sync::Mutex;

use crate::{
	IPC::ChannelServer::{
		Contract::Shared::ContractShared as Shared,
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
