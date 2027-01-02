//! # LibraryMountain::IPC::ChannelServer::Server::ServerServer::Server::Framing::Begin: consumes one raw frame and returns the next action

impl ServerServer {
	/// Consumes one raw frame and returns the next action.
	///
	/// # Errors
	///
	/// Returns a protocol error for a malformed frame, an unknown frame type or
	/// an unexpected context frame.
	pub fn Begin(&mut self, Frame: &[u8]) -> Result<BeginAction, String> {
		let Decoded =
			Protocol::Codec::Decode::Fn(Frame, self.Context.is_none())?;

		match Decoded {
			Frame::Context(Context) => {
				self.Context = Some(Context);

				self.Initialized = true;

				Ok(BeginAction::Reply(Protocol::Encode::EncodeInitialize::Fn()))
			},

			Frame::Request { Type, ID, Channel, Name, Arg } => {
				let Kind = match Type {
					RequestType::Promise::Const => {
						self.Active_Promises.insert(ID);

						CallKind::Promise
					},

					_ => CallKind::EventListen,
				};

				Ok(BeginAction::Call {
					ID,

					Kind,

					Channel,

					Command: Name,

					Arg: VQL::Convert::ToJSON::Fn(&Arg),
				})
			},

			Frame::Cancel { Type, ID } => {
				if Type == RequestType::PromiseCancel::Const {
					self.Active_Promises.remove(&ID);
				} else {
					self.Listeners.remove(&ID);
				}

				Ok(BeginAction::None)
			},

			Frame::Response { Type, ID, Data } => {
				match Type {
					ResponseType::Initialize::Const => {
						self.Client_Ready = true;
					},

					ResponseType::PromiseSuccess::Const => {
						self.Client_Responses
							.insert(ID, Ok(VQL::Convert::ToJSON::Fn(&Data)));
					},

					ResponseType::PromiseError::Const => {
						let Error = VQL::Convert::ToJSON::Fn(&Data);

						self.Client_Responses.insert(
							ID,
							Err(Error
								.get("message")
								.and_then(Value::as_str)
								.map(str::to_string)
								.unwrap_or_else(|| Error.to_string())),
						);
					},

					ResponseType::PromiseErrorObj::Const => {
						self.Client_Responses.insert(
							ID,
							Err(VQL::Convert::ToJSON::Fn(&Data).to_string()),
						);
					},

					ResponseType::EventFire::Const => {
						self.Ignored_Client_Events += 1;
					},

					_ => {},
				}

				Ok(BeginAction::None)
			},
		}
	}
}

use super::*;
use crate::IPC::ChannelServer::Server::Begin::ServerBegin as BeginAction;
