
/// Decodes one raw frame.
///
/// When `Expect_Context` is true the frame is the connection's first message
/// (the client `ctx`, serialized directly without a header array).
///
/// # Errors
///
/// Returns a string error naming the malformed part or unknown frame type.
pub fn Fn(Bytes:&[u8], Expect_Context:bool) -> Result<Frame, String> {
	if Expect_Context {
		let mut Pos = 0usize;

		return Ok(Frame::Context(VQL::Codec::Deserialize::Fn(Bytes, &mut Pos)?));
	}

	let (Header, Body) = VQL::Codec::ReadFrame::Fn(Bytes)?;

	let Type = Header_Int(&Header, 0)?;

	match Type {
		RequestType::Promise::Const | RequestType::EventListen::Const => {
			Ok(Frame::Request {
				Type,

				ID:Header_Int(&Header, 1)?,

				Channel:Header_String(&Header, 2)?,

				Name:Header_String(&Header, 3)?,

				Arg:Body,
			})
		},

		RequestType::PromiseCancel::Const | RequestType::EventDispose::Const => {
			Ok(Frame::Cancel { Type, ID:Header_Int(&Header, 1)? })
		},

		ResponseType::Initialize::Const => {
			Ok(Frame::Response { Type, ID:0, Data:Value::Undefined })
		},

		ResponseType::PromiseSuccess::Const
		| ResponseType::PromiseError::Const
		| ResponseType::PromiseErrorObj::Const
		| ResponseType::EventFire::Const => {
			Ok(Frame::Response { Type, ID:Header_Int(&Header, 1)?, Data:Body })
		},

		Other => Err(format!("protocol: unknown frame type {Other}")),
	}
}

use crate::IPC::ChannelServer::VQL::Model::Value::Enum as Value;
use crate::IPC::ChannelServer::VQL;
use crate::IPC::ChannelServer::Protocol::Shape::Frame::Enum as Frame;
use crate::IPC::ChannelServer::Protocol::Shape::{RequestType, ResponseType};
use crate::IPC::ChannelServer::Protocol::Codec::HeaderInt::Fn as Header_Int;
use crate::IPC::ChannelServer::Protocol::Codec::HeaderString::Fn as Header_String;
