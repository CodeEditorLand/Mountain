//! # LibraryMountain::IPC::ChannelServer::Dispatch::EmitFrame: emits one server-pushed frame on the `MountainChannelFrame` event

/// Emits one server-pushed frame on the `MountainChannelFrame` event.
pub(in crate::IPC::ChannelServer) fn Fn(
	Transport: &dyn RendererTransport,

	Frame: Vec<u8>,
) {
	M!(Transport
	.Emit(Frame_Event, serde_json::json!(ChannelFrame { frame:Frame })) |> Best_Effort(|Error| Hosted::Diagnostic_Log!(
		Hosted::Diagnostic::Code::MountainChannelFrameEmitFailed,

		"[ChannelServer] Failed to emit {}: {}",

		Frame_Event,

		Error;

		"error" => Error,

		"event" => Frame_Event
	)));
}

use crate::{
	IPC::ChannelServer::Contract::{
		ChannelFrame::ContractChannelFrame as ChannelFrame,
		FrameEvent::Const as Frame_Event,
	},
	Transport::RendererAdapter::Contract::RendererTransport::ContractRendererTransport as RendererTransport,
};
