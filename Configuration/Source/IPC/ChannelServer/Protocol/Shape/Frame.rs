//! # LibraryMountain::IPC::ChannelServer::Protocol::Shape::Frame: one decoded frame from a `MountainChannelFrame` payload

/// One decoded frame from a `MountainChannelFrame` payload.
#[derive(Clone, Debug, PartialEq)]
pub enum ShapeFrame {
	/// First frame of a connection: the serialized client `ctx`.
	Context(Value),

	/// A `Promise` or `EventListen` request.
	Request {
		/// `RequestType::Promise` or `RequestType::EventListen`.
		Type: i64,

		/// Request id assigned by the client.
		ID: i64,

		/// Channel name (e.g. `"storage"`).
		Channel: String,

		/// Command (for `Promise`) or event name (for `EventListen`).
		Name: String,

		/// Request body.
		Arg: Value,
	},

	/// A `PromiseCancel` or `EventDispose` frame.
	Cancel {
		/// `RequestType::PromiseCancel` or `RequestType::EventDispose`.
		Type: i64,

		/// Request id being cancelled/disposed.
		ID: i64,
	},

	/// A response from the client (to a server-initiated request, or the
	/// client `ChannelServer`'s `Initialize`).
	Response {
		/// `ResponseType::*`.
		Type: i64,

		/// Request id the response answers (`0` for `Initialize`).
		ID: i64,

		/// Response body.
		Data: Value,
	},
}

use crate::IPC::ChannelServer::VQL::Model::Value::ModelValueEnum as Value;
