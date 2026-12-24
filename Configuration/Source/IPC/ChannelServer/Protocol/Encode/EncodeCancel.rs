use crate::IPC::ChannelServer::VQL::Model::Value::Enum as Value;
use crate::IPC::ChannelServer::VQL;
use crate::IPC::ChannelServer::Protocol::Shape::ResponseType;


/// Client-bound cancel/dispose frame `[Type, ID]` + `undefined`.
pub fn Fn(Type:i64, ID:i64) -> Vec<u8> {
	VQL::Codec::WriteFrame::Fn(
		&VQL::Convert::Header::Fn(vec![VQL::Convert::Int::Fn(Type), VQL::Convert::Int::Fn(ID)]),
		&Value::Undefined,
	)
}
