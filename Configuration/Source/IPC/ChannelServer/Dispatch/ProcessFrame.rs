//! # LibraryMountain::IPC::ChannelServer::Dispatch::ProcessFrame: one frame through the channel server
//!
//! ## Contract
//!
//! - `Fn(Shared, Transport, Frame) -> Result<Option<Vec<u8>>, String>`: feeds
//!   one raw VQL frame into the managed `Server` state machine, awaits the
//!   matching handler for a `Promise` request (publishing the handler's events
//!   in order before returning), registers or refuses an `EventListen`, and
//!   returns the reply frame when the frame produces one.
//! - `MUST` keep the single-frame and batch paths on one implementation: the
//!   Tauri command calls this function once per frame in both cases.
//!
//! ## Limits
//!
//! - Holds the shared server mutex only around `Begin`/`Finish_*`; the handler
//!   runs without the lock so a later cancel/response frame can update the
//!   state while the handler awaits.

/// Processes one raw frame and returns its reply frame when it produces one.
///
/// # Errors
///
/// Returns a string error for a malformed frame; handler failures are encoded
/// as `PromiseError` reply frames instead of errors.
pub async fn Fn(
	Shared: &Shared,

	Transport: &dyn RendererTransport,

	Frame: &[u8],
) -> Result<Option<Vec<u8>>, String> {
	let Outcome = {
		let mut Guard = Shared.lock().await;

		Guard.Begin(Frame)?
	};

	match Outcome {
		Begin::Reply(Bytes) => Ok(Some(Bytes)),

		Begin::None => Ok(None),

		Begin::Call { ID, Kind: CallKind::Promise, Channel, Command, Arg } => {
			let Outcome =
				Registry::Call::Fn(Transport, &Channel, &Command, &Arg).await;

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
					Transport,
					&Published.Channel,
					&Published.Event,
					&Published.Data,
				)
				.await;
			}

			Ok(Some(Reply_Frame))
		},

		Begin::Call {
			ID,

			Kind: CallKind::EventListen,

			Channel,

			Command,
			..
		} => {
			let mut Guard = Shared.lock().await;

			Ok(Guard.Finish_EventListen(ID, &Channel, &Command))
		},
	}
}

use crate::{
	IPC::ChannelServer::{
		Contract::Shared::ContractShared as Shared,
		Dispatch::Publish::Fn as Publish,
		Registry,
		Server::{
			Begin::ServerBegin as Begin,
			CallKind::ServerCallKind as CallKind,
		},
	},
	Transport::RendererAdapter::Contract::RendererTransport::ContractRendererTransport as RendererTransport,
};
