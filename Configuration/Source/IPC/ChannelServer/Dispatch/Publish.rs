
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

use crate::IPC::ChannelServer::Contract::Shared::Type as Shared;

use crate::IPC::ChannelServer::Dispatch::EmitFrame::Fn as Emit_Frame;

use crate::IPC::ChannelServer::Dispatch::Publish::Fn as Publish;


/// Publishes one channel event to every subscribed listener.
pub async fn Fn(
	Transport:&dyn RendererTransport,

	Channel:&str,

	Event:&str,

	Data:&serde_json::Value,
) {
	let Some(ApplicationHandle) = Transport.Application_Handle() else {
		return;
	};

	let Some(Shared) = ApplicationHandle.try_state::<Shared>() else {
		return;
	};

	let Shared = Shared.inner().clone();

	let Frames = Shared.lock().await.Publish(Channel, Event, Data);

	for Frame in Frames {
		Emit_Frame(Transport, Frame);
	}
}
