//! # LibraryMountain::IPC::ChannelServer::Dispatch::Command: one decoded `MountainChannelFrame` invoke request

/// One decoded `MountainChannelFrame` invoke request.
pub enum Request {
	/// Legacy single-frame `{ frame: number[] }` wire.
	Single(Vec<u8>),

	/// Compact batch `{ batch: string }` wire.
	Batch(String),
}

/// Selects exactly one of `frame` and `batch`.
///
/// # Errors
///
/// Returns a string error when both or neither are supplied.
pub fn Resolve(
	Frame: Option<Vec<u8>>,

	Batch: Option<String>,
) -> Result<Request, String> {
	match (Frame, Batch) {
		(Some(Frame), None) => Ok(Request::Single(Frame)),

		(None, Some(Batch)) => Ok(Request::Batch(Batch)),

		_ => {
			Err("MountainChannelFrame expects exactly one of frame or batch"
				.to_string())
		},
	}
}

/// Processes one framed IPC message, or one compact batch of frames, from the
/// renderer (R5 `TauriChannel`).
///
/// `frame` is the legacy single-frame `{ frame: number[] }` wire and `batch`
/// is the compact `{ batch: string }` wire (base64 of length-prefixed
/// concatenated frames); exactly one must be supplied. A batch runs its frames
/// in arrival order with the same per-frame await semantics as a single frame
/// and replies with every produced reply frame in order (`ChannelReply::batch`,
/// omitted when the request was a single frame).
///
/// # Errors
///
/// Returns a string error for a malformed frame/batch, both or neither of
/// `frame` and `batch`, or missing channel-server state; handler failures are
/// returned as `PromiseError` frames.
#[tauri::command]
pub async fn MountainChannelFrame(
	App: AppHandle,

	frame: Option<Vec<u8>>,

	batch: Option<String>,
) -> Result<ChannelReply, String> {
	let Shared = App
		.try_state::<Shared>()
		.ok_or_else(|| "Channel server not initialized".to_string())?
		.inner()
		.clone();

	let Transport = TauriRendererTransport::New(App.clone());

	match Resolve(frame, batch)? {
		Request::Single(Frame) => {
			let Reply = ProcessFrame::Fn(&Shared, &Transport, &Frame).await?;

			Ok(ChannelReply { frame: Reply, batch: None })
		},

		Request::Batch(Encoded) => {
			let Replies =
				ProcessBatch::Fn(&Shared, &Transport, &Encoded).await?;

			let Encoded_Replies = FrameBatch::Encode(&Replies)?;

			Ok(ChannelReply { frame: None, batch: Some(Encoded_Replies) })
		},
	}
}

use tauri::{AppHandle, Manager};

use crate::{
	IPC::ChannelServer::{
		Contract::{
			ChannelReply::ContractChannelReply as ChannelReply,
			FrameBatch,
			Shared::ContractShared as Shared,
		},
		Dispatch::{ProcessBatch, ProcessFrame},
	},
	Transport::RendererAdapter::Transport::TauriRendererTransport::TransportTauriRendererTransport as TauriRendererTransport,
};
