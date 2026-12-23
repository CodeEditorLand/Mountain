//! # LibraryMountain::IPC::ChannelServer: R5 vanilla `ChannelServer` over `MountainChannelFrame`
//!
//! ## Contract
//!
//! - Wire contract (Wind `Source/Service/TauriChannelClient.ts`): the renderer
//!   invokes `MountainChannelFrame` with `{ frame: number[] }`; Mountain
//!   replies with `{ frame?: number[] }` and pushes server-initiated frames
//!   through the `MountainChannelFrame` Tauri event `{ frame: number[] }`.
//! - `MountainChannelFrame(App, Frame: Vec<u8>) -> Result<ChannelReply,
//!   String>`: feeds one raw frame into the managed `Server` state machine
//!   (`Server.rs`), executes the matching handler (`Registry.rs` /
//!   `StorageChannel.rs`) through a `TauriRendererTransport` and returns the
//!   reply frame (`Initialize`, `PromiseSuccess`, `PromiseError`) when the
//!   frame produces one.
//! - `Publish(Transport, Channel, Event, Data)`: emits one
//!   `MountainChannelFrame` event frame per subscribed listener through the
//!   transport's `Emit` sink.
//! - `Emit_Frame(Transport, Frame)`: the channel server's single push site; it
//!   never names `tauri::Emitter`.
//! - `New_State() -> Shared`: the managed `Arc<Mutex<Server>>` state; `Entry`
//!   manages it at boot when the route uses the channel server
//!   (`Route::Uses_Channel_Server`).
//! - `MUST` refuse unknown channels (`Unknown channel: <name>`), unknown
//!   storage commands (`Method not found: storage.<command>`) and unhandled
//!   Mountain methods (`Unhandled IPC command: ...`) as `PromiseError` frames -
//!   never a silent `null`.
//! - Child modules: `VQL` (frame codec), `Protocol` (frame shapes), `Server`
//!   (state machine), `Registry` (channel table), `StorageChannel` (vanilla
//!   `storage` channel).
//!
//! ## Limits
//!
//! - Executes handlers sequentially per frame; concurrent frames from the same
//!   renderer share one mutex-guarded state.
//! - Server-initiated `EventListen` on renderer channels is not exposed yet
//!   (`Request_Client` covers Promise calls).
//! - `Publish` fans out to every listener of `(Channel, Event)`; the storage
//!   scope filter in `onDidChangeStorage`'s listen arg is not applied.

pub mod Protocol;

pub mod Registry;

pub mod Server;

pub mod StorageChannel;

pub mod VQL;

use std::sync::Arc;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tokio::sync::Mutex;

use crate::{
	Transport::RendererAdapter::{RendererTransport, TauriRendererTransport},
	dev_log,
};
use self::Server::{Begin, CallKind, Server as State};

/// Tauri command name the renderer invokes (`invoke("MountainChannelFrame")`).
pub const Frame_Command:&str = "MountainChannelFrame";

/// Tauri event name for server-pushed frames.
pub const Frame_Event:&str = "MountainChannelFrame";

/// `{ frame: number[] }` payload for both the invoke request and the push
/// event.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChannelFrame {
	/// Raw VQL frame bytes.
	pub frame:Vec<u8>,
}

/// `{ frame?: number[] }` reply for one invoked frame.
#[derive(Clone, Debug, Serialize)]
pub struct ChannelReply {
	/// Reply frame bytes; omitted when the frame needs no immediate answer.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub frame:Option<Vec<u8>>,
}

/// Shared channel server state managed in Tauri app state.
pub type Shared = Arc<Mutex<State>>;

/// Builds a fresh shared channel server state.
pub fn New_State() -> Shared { Arc::new(Mutex::new(State::new())) }

/// Emits one server-pushed frame on the `MountainChannelFrame` event.
fn Emit_Frame(Transport:&dyn RendererTransport, Frame:Vec<u8>) {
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

/// Publishes one channel event to every subscribed listener.
pub async fn Publish(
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

/// Processes one framed IPC message from the renderer (R5 `TauriChannel`).
///
/// # Errors
///
/// Returns a string error for a malformed frame or missing channel-server
/// state; handler failures are returned as `PromiseError` frames.
#[tauri::command]
pub async fn MountainChannelFrame(
	App:AppHandle,

	frame:Vec<u8>,
) -> Result<ChannelReply, String> {
	let Shared = App
		.try_state::<Shared>()
		.ok_or_else(|| "Channel server not initialized".to_string())?
		.inner()
		.clone();

	let Transport = TauriRendererTransport::New(App.clone());

	let Outcome = {
		let mut Guard = Shared.lock().await;

		Guard.Begin(&frame)?
	};

	match Outcome {
		Begin::Reply(Bytes) => Ok(ChannelReply { frame:Some(Bytes) }),

		Begin::None => Ok(ChannelReply { frame:None }),

		Begin::Call { ID, Kind: CallKind::Promise, Channel, Command, Arg } => {
			let Outcome =
				Registry::Call(&Transport, &Channel, &Command, &Arg).await;

			let (Reply_Frame, Events) = {
				let mut Guard = Shared.lock().await;

				match Outcome {
					Ok(Reply) => {
						(
							Guard.Finish_Promise(ID, Ok(Reply.Value)),
							Reply.Events,
						)
					},

					Err(Cause) => {
						(Guard.Finish_Promise(ID, Err(Cause)), Vec::new())
					},
				}
			};

			for Published in Events {
				Publish(
					&Transport,
					&Published.Channel,
					&Published.Event,
					&Published.Data,
				)
				.await;
			}

			Ok(ChannelReply { frame:Some(Reply_Frame) })
		},

		Begin::Call {
			ID,

			Kind: CallKind::EventListen,

			Channel,

			Command,
			..
		} => {
			Ok(ChannelReply {
				frame:{
					let mut Guard = Shared.lock().await;

					Guard.Finish_EventListen(ID, &Channel, &Command)
				},
			})
		},
	}
}
