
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

use crate::IPC::ChannelServer::Contract::Shared::Type as Shared;

use crate::IPC::ChannelServer::Dispatch::Publish::Fn as Publish;

use crate::IPC::ChannelServer::Registry;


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
				Registry::Call::Fn(&Transport, &Channel, &Command, &Arg).await;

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
