
/// `ResponseType::Initialize` frame `[200]` + `undefined`.
pub fn Fn() -> Vec<u8> {
	VQL::Codec::WriteFrame::Fn(
		&VQL::Convert::Header::Fn(vec![VQL::Convert::Int::Fn(ResponseType::Initialize::Const)]),
		&Value::Undefined,
	)
}

use crate::IPC::ChannelServer::VQL::Model::Value::Enum as Value;
use crate::IPC::ChannelServer::VQL;
use crate::IPC::ChannelServer::Protocol::Shape::ResponseType;
