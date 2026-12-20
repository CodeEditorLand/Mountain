//! # Mountain::IPC::ChannelServer::Server: the R5 channel server state machine
//!
//! ## Contract
//!
//! - `Server::new()`: fresh connection state (no context yet).
//! - `Begin(Frame: &[u8]) -> Result<Begin, String>`: consumes one raw frame:
//!   - the first frame is the client `ctx`; it stores the context and returns
//!     `Begin::Reply(Encode_Initialize())`;
//!   - a `Promise` request returns `Begin::Call { Kind: Promise, .. }` and the
//!     caller answers with `Finish_Promise`;
//!   - an `EventListen` request returns `Begin::Call { Kind: EventListen, .. }`
//!     and the caller answers with `Finish_EventListen` (registering the
//!     listener or refusing an unknown channel);
//!   - `PromiseCancel`/`EventDispose` drop the matching promise/listener and
//!     return `Begin::None`;
//!   - client responses (`Initialize`, `PromiseSuccess`, `PromiseError`,
//!     `PromiseErrorObj`) update `Client_Ready` / `Client_Responses` and return
//!     `Begin::None`.
//! - `Finish_Promise(ID, Result) -> Vec<u8>`: encodes `PromiseSuccess` (201) or
//!   `PromiseError` (202, `Unknown channel` name for an unknown channel).
//! - `Finish_EventListen(ID, Channel, Event) -> Option<Vec<u8>>`: registers the
//!   listener for a known channel (returns `None`) or returns a `PromiseError`
//!   frame `{ name: "Unknown channel", message: "Channel name '<x>' is not
//!   registered" }`.
//! - `Publish(Channel, Event, Data) -> Vec<Vec<u8>>`: one `EventFire` (204)
//!   frame per matching listener.
//! - `Request_Client(Channel, Command, Arg) -> (ID, Vec<u8>)`: encodes a
//!   server-initiated `Promise` request to a renderer channel;
//!   `Take_Client_Response(ID) -> Option<Result<Value, String>>` reads the
//!   answer once it arrives.
//! - `Dispose()`: clears listeners, in-flight promises and pending client
//!   responses.
//! - `MUST` keep the protocol shapes byte-exact (`Protocol.rs`); no
//!   Wind-private framing.
//!
//! ## Limits
//!
//! - Does not run the vanilla 1s unknown-channel timeout: an unknown channel is
//!   refused immediately by `Finish_EventListen` / the caller's
//!   `Finish_Promise`.
//! - Server-initiated `EventListen` on renderer channels is not exposed; only
//!   `Request_Client` (Promise) is.
//! - Holds no `AppHandle`: callers execute handlers and emit the returned
//!   frames through `MountainChannelFrame`.

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use serde_json::Value;

use super::{
	Protocol::{self, Frame, RequestType, ResponseType},
	Registry,
	VQL,
};

/// Which request kind produced a `Begin::Call`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallKind {

	/// `RequestType::Promise` (`channel.call`).
	Promise,

	/// `RequestType::EventListen` (`channel.listen`).
	EventListen,
}

/// What `Begin` wants the caller to do next.
#[derive(Clone, Debug, PartialEq)]
pub enum Begin {

	/// Reply to the renderer with these exact frame bytes.
	Reply(Vec<u8>),

	/// Run the handler for `Channel`/`Command` and finish with the matching
	/// `Finish_*` call.
	Call {
		/// Request id from the client.
		ID:i64,

		/// Promise or EventListen.
		Kind:CallKind,

		/// Vanilla channel name.
		Channel:String,

		/// Command (Promise) or event name (EventListen).
		Command:String,

		/// Decoded JSON argument.
		Arg:Value,
	},

	/// Nothing to send back (cancel/dispose, client response).
	None,
}

/// One subscribed listener.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listener {

	/// Channel name.
	pub Channel:String,

	/// Event name.
	pub Event:String,
}

/// R5 channel server connection state.
#[derive(Clone, Debug, Default)]
pub struct Server {

	Context:Option<VQL::Value>,

	Initialized:bool,

	Client_Ready:bool,

	Listeners:BBTreeMap<i64, Listener>,

	Active_Promises:BBTreeSet<i64>,

	Next_Client_ID:i64,

	Client_Responses:BBTreeMap<i64, Result<Value, String>>,

	Ignored_Client_Events:usize,
}

impl Server {

	/// Creates a fresh connection state.
	pub fn new() -> Self { Self::default() }

	/// Stored client context, once the first frame arrived.
	pub fn Context(&self) -> Option<&VQL::Value> { self.Context.as_ref() }

	/// Whether the `Initialize` response has been sent.
	pub fn Initialized(&self) -> bool { self.Initialized }

	/// Whether the renderer's `ChannelServer` sent its `Initialize`.
	pub fn Client_Ready(&self) -> bool { self.Client_Ready }

	/// Number of active event listeners.
	pub fn Listener_Count(&self) -> usize { self.Listeners.len() }

	/// Number of in-flight `Promise` requests.
	pub fn Active_Promise_Count(&self) -> usize { self.Active_Promises.len() }

	/// Number of client `EventFire` frames received (not subscribed yet).
	pub fn Ignored_Client_Events(&self) -> usize { self.Ignored_Client_Events }

	/// Clears listeners, in-flight promises and pending client responses.
	pub fn Dispose(&mut self) {
		self.Listeners.clear();

		self.Active_Promises.clear();

		self.Client_Responses.clear();
	}

	/// Consumes one raw frame and returns the next action.
	///
	/// # Errors
	///
	/// Returns a protocol error for a malformed frame, an unknown frame type or
	/// an unexpected context frame.
	pub fn Begin(&mut self, Frame:&[u8]) -> Result<Begin, String> {
		let Expect_Context = self.Context.is_none();

		let Decoded = Protocol::Decode(Frame, Expect_Context)?;

		match Decoded {
			Frame::Context(Context) => {
				self.Context = Some(Context);

				self.Initialized = true;

				Ok(Begin::Reply(Protocol::Encode_Initialize()))
			},

			Frame::Request { Type, ID, Channel, Name, Arg } => {
				let Kind = match Type {
					RequestType::Promise => {
						self.Active_Promises.insert(ID);

						CallKind::Promise
					},

					_ => CallKind::EventListen,
				};

				Ok(Begin::Call {
					ID,

					Kind,

					Channel,

					Command:Name,

					Arg:VQL::To_JSON(&Arg),
				})
			},

			Frame::Cancel { Type, ID } => {
				if Type == RequestType::PromiseCancel {
					self.Active_Promises.remove(&ID);
				} else {
					self.Listeners.remove(&ID);
				}

				Ok(Begin::None)
			},

			Frame::Response { Type, ID, Data } => {
				match Type {
					ResponseType::Initialize => {
						self.Client_Ready = true;
					},

					ResponseType::PromiseSuccess => {
						self.Client_Responses
							.insert(ID, Ok(VQL::To_JSON(&Data)));
					},

					ResponseType::PromiseError => {
						let Error = VQL::To_JSON(&Data);

						let Message = Error
							.get("message")
							.and_then(Value::as_str)
							.map(str::to_string)
							.unwrap_or_else(|| Error.to_string());

						self.Client_Responses.insert(ID, Err(Message));
					},

					ResponseType::PromiseErrorObj => {
						self.Client_Responses
							.insert(ID, Err(VQL::To_JSON(&Data).to_string()));
					},

					ResponseType::EventFire => {
						self.Ignored_Client_Events += 1;
					},

					_ => {},
				}

				Ok(Begin::None)
			},
		}
	}

	/// Encodes the reply frame for a finished `Promise` request.
	pub fn Finish_Promise(
		&mut self,

		ID:i64,

		Result:Result<Value, String>,
	) -> Vec<u8> {
		self.Active_Promises.remove(&ID);

		match Result {
			Ok(Value) => Protocol::Encode_Promise_Success(ID, &Value),

			Err(Message) => {
				let Name = match Message.starts_with("Unknown channel") {
					true => "Unknown channel",

					false => "Error",
				};

				Protocol::Encode_Promise_Error(ID, Name, &Message)
			},
		}
	}

	/// Registers an `EventListen` listener or refuses an unknown channel.
	pub fn Finish_EventListen(
		&mut self,

		ID:i64,

		Channel:&str,

		Event:&str,
	) -> Option<Vec<u8>> {
		if !Registry::Has_Channel(Channel) {
			return Some(Protocol::Encode_Promise_Error(
				ID,

				"Unknown channel",

				&format!("Channel name '{}' is not registered", Channel),
			));
		}

		self.Listeners.insert(
			ID,

			Listener { Channel:Channel.to_string(), Event:Event.to_string() },
		);

		None
	}

	/// Builds one `EventFire` frame per listener subscribed to `Channel.Event`.
	pub fn Publish(
		&mut self,

		Channel:&str,

		Event:&str,

		Data:&Value,
	) -> Vec<Vec<u8>> {
		self.Listeners
			.iter()
			.filter(|(_, Listener)| {
				Listener.Channel == Channel && Listener.Event == Event
			})
			.map(|(ID, _)| Protocol::Encode_Event_Fire(*ID, Data))
			.collect()
	}

	/// Encodes a server-initiated `Promise` request to a renderer channel.
	pub fn Request_Client(
		&mut self,

		Channel:&str,

		Command:&str,

		Arg:&Value,
	) -> (i64, Vec<u8>) {
		let ID = self.Next_Client_ID;

		self.Next_Client_ID += 1;

		(
			ID,

			Protocol::Encode_Request(
				RequestType::Promise,

				ID,

				Channel,

				Command,

				Arg,
			),
		)
	}

	/// Takes the answer to a server-initiated request, once it arrived.
	pub fn Take_Client_Response(
		&mut self,

		ID:i64,
	) -> Option<Result<Value, String>> {
		self.Client_Responses.remove(&ID)
	}
}
