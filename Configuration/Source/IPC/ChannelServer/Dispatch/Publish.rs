//! # LibraryMountain::IPC::ChannelServer::Dispatch::Publish: publishes one channel event to every subscribed listener

/// Publishes one channel event to every subscribed listener.
pub async fn Fn(
	Transport: &dyn RendererTransport,

	Channel: &str,

	Event: &str,

	Data: &serde_json::Value,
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

use tauri::Manager;

use crate::{
	IPC::ChannelServer::{
		Contract::Shared::ContractShared as Shared,
		Dispatch::EmitFrame::Fn as Emit_Frame,
	},
	Transport::RendererAdapter::Contract::RendererTransport::ContractRendererTransport as RendererTransport,
};
